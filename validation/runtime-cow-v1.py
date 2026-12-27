#!/usr/bin/env python3
"""Check the public NV-A01-01 fixtures and v4 continuity against a real CLI.

Usage: python -I -B validation/runtime-cow-v1.py /path/to/feature-built/ruat
Pure stdlib, temporary synthetic scripts only. No installed MATLAB is needed.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import tempfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


CASES = [
    ("alias", "A=[1,-0,3;4,5,6];B=A;\n", ("A", "B"), (0, 0, 0, 48)),
    ("full", "A=[1,-0,3;4,5,6];B=A;B=cow_set_f64(B,2,2,-7);\n", ("A", "B"), (1, 48, 8, 96)),
    ("col", "A=[1,-0,3;4,5,6];C=A(:,2);D=cow_set_f64(C,2,1,-0);\n", ("A", "C", "D"), (1, 16, 8, 64)),
]
SOURCE_DIGESTS = {
    "alias": "f1117ddc9c72558bc98291c1832939f10db6afec3e56c2db4c1052d3f62a0430",
    "full": "61f28710be6a6f4054d1878cf43f68afd9022b3d8d9fef84837a539addf2f3df",
    "col": "a4b018dcc99a5423363ba560b7302cb2049e4a5ce25e5a9d1b01926404aae9b7",
}
FIELDS = ("cow_detaches", "cow_copied_bytes", "cow_written_bytes", "retained_dense_backing_bound")


def check(condition, what):
    if not condition:
        raise ValueError(what)


def run(exe, path, name, suffix, status):
    proc = subprocess.run([exe, "runtime-experimental", "--profile", "ordinary-f64-v1", str(path),
                           "--result", name, *suffix], capture_output=True, timeout=30, check=False)
    check(proc.returncode == status and not proc.stderr, (proc.returncode, proc.stderr, proc.stdout))
    check(len(proc.stdout.splitlines()) == 1 and proc.stdout.endswith(b"\n"), proc.stdout)
    return proc.stdout, json.loads(proc.stdout)


def validate(data, kind, name, receipt):
    matrix = [[1, -0.0, 3], [4, 5, 6]]
    if kind == "full" and name == "B":
        matrix[1][1] = -7
    if kind == "col" and name in ("C", "D"):
        matrix = [[row[1]] for row in matrix]
        if name == "D":
            matrix[1][0] = -0.0
    shape = [len(matrix), len(matrix[0])]
    words = [struct.pack("<d", matrix[i][j]) for j in range(shape[1]) for i in range(shape[0])]
    selected = data["result"]
    check((data["schema"], data["status"], data["plan_version"], data["plan"], data["profile"]) ==
          (1, "computed", 5, "cow-v1", "ordinary-f64-v1"), "dialect")
    check(data["source_sha256"] == SOURCE_DIGESTS[kind], "source digest")
    check((selected["name"], selected["dtype"], selected["order"], selected["shape"]) ==
          (name, "f64", "column-major", shape), "result metadata")
    check(selected["bits"] == [w[::-1].hex() for w in words], "word bits")
    check(selected["raw_le_sha256"] == sha(b"".join(words)), "raw_le_sha256")
    check(tuple(data["receipt"][k] for k in FIELDS) == receipt, "measured receipt")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    exe = parser.parse_args().exe.resolve(strict=True)
    with tempfile.TemporaryDirectory() as tmp:
        for kind, source, names, receipt in CASES:
            path = Path(tmp) / (kind + ".rscript")
            encoded = source.encode("ascii")
            check(sha(encoded) == SOURCE_DIGESTS[kind], "frozen input")
            path.write_bytes(encoded)
            if kind in ("alias", "full"):
                status, digest = {
                    "alias": (0, "ca12d56a9a72bcab8499c15566b7a666dc36c9988b2418b205bb88a6fe161127"),
                    "full": (2, "1ba07254e2bd005bcdf1cbb7b12c5c9ccc58ed1765332dac43cd25d871cbe85c"),
                }[kind]
                old, _ = run(exe, path, "B", [], status)
                check(sha(old) == digest, "v4 byte-for-byte continuity")
            for name in names:
                raw, data = run(exe, path, name, ["--plan", "cow-v1", "--resident-bytes", str(receipt[-1])], 0)
                validate(data, kind, name, receipt)
                print(kind, name, data["result"]["raw_le_sha256"], sha(raw), receipt)
                # Anti-false-pass control: retain valid word evidence, corrupt only the receipt.
                data["receipt"]["cow_copied_bytes"] += 8
                try:
                    validate(data, kind, name, receipt)
                except ValueError as e:
                    check(str(e) == "measured receipt", "unexpected mutation rejection")
                else:
                    raise ValueError("corrupt receipt falsely passed")
            _, bad = run(exe, path, names[-1], ["--plan", "cow-v1", "--resident-bytes", str(receipt[-1]-1)], 2)
            check(bad["code"] == "R3_RESIDENT_LIMIT" and bad["kernels_started"] == 0 and "result" not in bad,
                  "one-byte-short pre-admission")
    print("PASS: 7 v5 bound-equal computations, 3 one-byte-short denials, 2 v4 byte digests, 7 corrupt receipt controls")


if __name__ == "__main__":
    main()
