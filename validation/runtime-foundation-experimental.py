#!/usr/bin/env python3
"""Independent synthetic R5 CLI conformance gate, stdlib only (Linux/Windows).

Usage: python validation/runtime-foundation-experimental.py PATH_TO_RUAT
Requires an actual executable built with runtime-foundation-experimental.
Does not build anything, generate product fixtures, or use external files/network.
Checks each frozen input through the actual literal-only CLI before GEMM. The
fixture bits are immutable; independently checks the actual output against exact
rational dot products and their OrdinaryF64V1 absolute error bound.
"""
import argparse
from fractions import Fraction
import hashlib
import json
import math
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

FIXTURE = Path(__file__).resolve().parent / "f3-ordinary" / "ordinary.tsv"
FIXTURE_SHA = "78209557d12bbd8a2268b1d02548f4730de2532a60fb92287db8eb1c3b318486"
HEX_WORD = re.compile(r"[0-9a-f]{16}\Z")
U = Fraction(1, 2**53)
ETA = Fraction(1, 2**1075)
SCOPE = "dense-runtime-experimental"
PROFILE = "ordinary-f64-v1"


class GateFailure(Exception):
    pass


def check(condition, detail):
    if not condition:
        raise GateFailure(detail)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def words(text):
    result = text.split(",")
    check(all(HEX_WORD.fullmatch(x) for x in result), "bad fixture words")
    return result


def decode(word):
    return struct.unpack(">d", bytes.fromhex(word))[0]


def encode(value):
    return struct.pack(">d", value).hex()


def raw_le(bits):
    return b"".join(bytes.fromhex(word)[::-1] for word in bits)


def decimal(word):
    value = decode(word)
    check(math.isfinite(value), "fixture input is nonfinite")
    out = repr(value)  # shortest round-trip Python binary64 decimal, incl -0.0
    check(encode(float(out)) == word, "host literal did not round trip")
    return out


def literal(bits, rows, cols):
    check(len(bits) == rows * cols and rows > 0 and cols > 0, "fixture shape")
    # Input TSV is column-major; syntax rows are emitted deliberately.
    return "[" + ";".join(
        " ".join(decimal(bits[j * rows + i]) for j in range(cols))
        for i in range(rows)
    ) + "]"


def unique_object(pairs):
    obj = {}
    for key, value in pairs:
        check(key not in obj, f"duplicate JSON key: {key}")
        obj[key] = value
    return obj


def no_constants(value):
    raise GateFailure(f"nonstandard JSON constant: {value}")


def invoke(binary, path, script, result, label):
    source = script.encode("ascii", "strict")
    path.write_bytes(source)
    p = subprocess.run(
        [str(binary), "runtime-experimental", "--profile", PROFILE,
         str(path), "--result", result],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=60, check=False,
    )
    check(path.read_bytes() == source, f"{label}: source modified")
    check(not p.stderr, f"{label}: nonempty stderr (exit {p.returncode})")
    check(p.stdout.endswith(b"\n") and p.stdout.count(b"\n") == 1,
          f"{label}: response is not one LF-terminated record (exit {p.returncode})")
    line = p.stdout[:-1]
    check(line.startswith(b"{") and line.endswith(b"}"), f"{label}: not a JSON object")
    obj = json.loads(line.decode("utf-8", "strict"),
                     object_pairs_hook=unique_object, parse_constant=no_constants)
    check(type(obj) is dict and type(obj.get("schema")) is int and obj["schema"] == 1
          and obj.get("scope") == SCOPE, f"{label}: wrong schema/scope")
    return p.returncode, obj, sha(source)


def result_bits(code, obj, source_sha, result, shape, label):
    if code != 0 or obj.get("status") != "computed":
        raise GateFailure(f"{label}: unexpected refusal exit={code}, code={obj.get('code')}")
    check(set(obj) == {"schema", "status", "scope", "profile", "plan_version",
                       "source_sha256", "result", "receipt"}, f"{label}: top-level keys")
    check(obj["profile"] == PROFILE and type(obj["plan_version"]) is int
          and obj["plan_version"] == 4 and obj["source_sha256"] == source_sha,
          f"{label}: profile/version/source digest")
    r = obj["result"]
    check(type(r) is dict and set(r) == {"name", "dtype", "shape", "order", "encoding",
                                        "raw_le_sha256", "bits"}, f"{label}: result schema")
    check(r["name"] == result and r["dtype"] == "f64" and r["shape"] == shape
          and all(type(x) is int for x in r["shape"])
          and r["order"] == "column-major" and r["encoding"] == "ieee754-binary64-hex-word",
          f"{label}: result metadata")
    bits = r["bits"]
    check(type(bits) is list and len(bits) == shape[0] * shape[1]
          and all(type(x) is str and HEX_WORD.fullmatch(x) and math.isfinite(decode(x))
                  for x in bits), f"{label}: malformed/nonfinite result bits")
    check(r["raw_le_sha256"] == sha(raw_le(bits)), f"{label}: raw LE digest")
    receipt = obj["receipt"]
    check(type(receipt) is dict, f"{label}: missing receipt")
    return bits, receipt


def receipt_field(receipt, field, value, label):
    check(type(receipt.get(field)) is int and receipt[field] == value,
          f"{label}: receipt {field} != {value}")


def verify_bound(a, b, got, m, k, n, label):
    af = [Fraction.from_float(decode(x)) for x in a]
    bf = [Fraction.from_float(decode(x)) for x in b]
    for j in range(n):
        for i in range(m):
            products = [af[t*m+i] * bf[j*k+t] for t in range(k)]
            exact = sum(products, Fraction(0))
            scale = sum(map(abs, products), Fraction(0))
            actual = Fraction.from_float(decode(got[j*m+i]))
            bound = 4*k*U*scale + 4*k*ETA
            check(abs(actual - exact) <= bound,
                  f"{label}: exact Fraction bound failed row={i}, col={j}")


def read_fixture():
    data = FIXTURE.read_bytes()
    check(sha(data) == FIXTURE_SHA, "frozen fixture digest mismatch")
    result = []
    for line in data.decode("ascii").splitlines():
        fields = line.split("\t")
        check(len(fields) == 7, "bad fixture row")
        name, m, k, n, a, b, y = fields
        m, k, n = int(m), int(k), int(n)
        check(re.fullmatch(r"[a-z0-9_]+", name) is not None, "bad fixture name")
        a, b = words(a), words(b)
        check(len(a) == m*k and len(b) == k*n, f"{name}: fixture cardinality")
        expected = None if y == "NONFINITE" else words(y)
        if expected is not None:
            check(len(expected) == m*n, f"{name}: fixture output cardinality")
        result.append((name, m, k, n, a, b, expected))
    check(len(result) == len({x[0] for x in result}) == 18, "fixture cohort count")
    return result


def gate(binary):
    admitted = refused = lanes = input_routes = 0
    cases = read_fixture()
    with tempfile.TemporaryDirectory(prefix="ruat-runtime-f3-") as directory:
        path = Path(directory) / "synthetic.rvs"
        for name, m, k, n, a, b, expected in cases:
            literals = f"A={literal(a,m,k)}; B={literal(b,k,n)};\n"
            # Check the actual literal route independently, even for GEMM refusals.
            # This distinguishes a lexical/decimal admission failure from numeric overflow.
            for result, shape, bits in (("A", [m,k], a), ("B", [k,n], b)):
                label = f"{name}/literal-{result}"
                code, obj, digest = invoke(binary, path, literals, result, label)
                if code != 0:
                    raise GateFailure(f"{label}: UNSUPPORTED_LITERAL_ROUTE "
                                      f"exit={code}, code={obj.get('code')}")
                got, r = result_bits(code, obj, digest, result, shape, label)
                check(got == bits, f"{label}: raw literal bits mismatch")
                receipt_field(r, "gemm_calls", 0, label)
                input_routes += 1
            script = literals + "Y=gemm_f64(A,B);\n"
            code, obj, digest = invoke(binary, path, script, "Y", name)
            if expected is None:
                check(code == 2 and obj.get("status") == "error"
                      and obj.get("code") == "R4_GEMM_NONFINITE_OUTPUT",
                      f"{name}: wrong refusal exit={code}, code={obj.get('code')}")
                check(set(obj) == {"schema","status","scope","code","start","end",
                                   "kernels_started"}, f"{name}: error disclosed result/extra fields")
                check(all(type(obj[x]) is int for x in ("start","end","kernels_started"))
                      and 0 <= obj["start"] <= obj["end"] <= len(script)
                      and obj["kernels_started"] == 3, f"{name}: error span/kernel receipt")
                refused += 1
                print(f"{name}: refused nonfinite output, no partial result")
            else:
                got, r = result_bits(code, obj, digest, "Y", [m,n], name)
                check(got == expected, f"{name}: frozen serial output bits mismatch")
                verify_bound(a, b, got, m, k, n, name)
                for key, value in (
                    ("kernels_started",3),("gemm_calls",1),
                    ("gemm_work",2*m*k*n+m*k+k*n+m*n),
                    ("gemm_borrowed_bytes",8*(m*k+k*n)),("gemm_input_copy_bytes",0),
                    ("gemm_scratch_heap_peak",0),("gemm_output_bytes",8*m*n),
                    ("gemm_adopted_buffers",1),
                ):
                    receipt_field(r, key, value, name)
                admitted += 1
                lanes += m*n
                print(f"{name}: {m*n} exact serial bits and independent Fraction bound")
        # Separate output-cap witness, not a large matrix multiplication scale claim.
        m, k, n = 250, 1, 400
        one = "3ff0000000000000"
        script = f"A={literal([one]*m,m,k)}; B={literal([one]*n,k,n)}; Y=gemm_f64(A,B);\n"
        code, obj, digest = invoke(binary, path, script, "Y", "output-cap")
        got, r = result_bits(code, obj, digest, "Y", [m,n], "output-cap")
        check(len(got)==100000 and all(x==one for x in got), "output-cap: last/all bits")
        for field, value in (
            ("kernels_started",3),("gemm_calls",1),
            ("gemm_work",300650),("gemm_borrowed_bytes",5200),
            ("gemm_input_copy_bytes",0),("gemm_scratch_heap_peak",0),
            ("gemm_output_bytes",800000),("gemm_adopted_buffers",1),
            ("response_bound_bytes",1904096),
        ):
            receipt_field(r, field, value, "output-cap")
        print("output-cap: 100000 exact ones, 200000 arithmetic operations, complete bounded JSON")
    check((len(cases),admitted,refused,lanes,input_routes)==(18,14,4,611,36),
          "cohort totals mismatch")
    print(f"PASS R5 synthetic ordinary-f64-v1: {len(cases)} GEMM cases, {admitted} admitted, "
          f"{refused} nonfinite refusals, {lanes} output lanes; {input_routes} input literal routes")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="actual feature-enabled CLI executable")
    args = parser.parse_args()
    try:
        binary = args.binary.resolve(strict=True)
        check(binary.is_file(), "binary path is not a regular file")
        print(f"fixture_sha256={FIXTURE_SHA}; binary_sha256={sha(binary.read_bytes())}")
        gate(binary)
    except (GateFailure, OSError, UnicodeError, ValueError, TypeError, KeyError,
            subprocess.SubprocessError) as exc:
        print(f"FAIL R5 CLI gate: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
