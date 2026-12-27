#!/usr/bin/env python3
"""Exercise the public NV-A03-01a branch-v1 contract through the real CLI.

Run after the feature release build:
  python -I -B validation/runtime-branch-v1.py target/release/ruat
  python -I -B validation/runtime-branch-v1.py target/release/ruat.exe

Optionally supply --default-exe PATH for a separately built default binary.
Only original synthetic project fixtures and public preregistration evidence
are used. The script is distributed under this repository's MIT license.
No upstream data, network requests, additional packages or absolute paths.
This tests the CLI, not internal replay, rollback or cancellation guarantees.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import tempfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check(condition, what):
    if not condition:
        raise ValueError(str(what))


def object_pairs(items):
    result = {}
    for key, value in items:
        check(key not in result, ("duplicate JSON key", key))
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError(("invalid JSON constant", value))


def invoke(exe, args, code):
    proc = subprocess.run([str(exe), *args], capture_output=True, timeout=30, check=False)
    check(proc.returncode == code and not proc.stderr,
          ("exit/stderr", args, proc.returncode, proc.stderr[:512], proc.stdout[:512]))
    raw = proc.stdout
    check(0 < len(raw) <= 2 * 1024 * 1024 + 1, "bounded response")
    check(raw.endswith(b"\n") and len(raw.splitlines()) == 1, "one JSON line")
    doc = json.loads(raw, object_pairs_hook=object_pairs, parse_constant=reject_constant)
    check(type(doc) is dict, "JSON object")
    return raw, doc


def command(path, name, flags=()):
    return ["runtime-experimental", "--profile", "ordinary-f64-v1", str(path),
            "--result", name, *flags]


def branch(path, name, cap=None):
    args = ["--plan", "branch-v1"]
    if cap is not None:
        args += ["--resident-bytes", str(cap)]
    return command(path, name, args)


def write(root, name, source, digest):
    check(sha(source) == digest, ("frozen fixture identity", name))
    p = root / name
    p.write_bytes(source)
    return p


def validate_error(doc, code, span=(0, 0), kernels=0):
    expected = dict(schema=1, status="error", scope="dense-runtime-experimental",
                    code=code, start=span[0], end=span[1], kernels_started=kernels)
    # Reject partial results, error-with-receipt, extra values and bools for integers.
    check(set(doc) == set(expected), "exclusive diagnostic record")
    for key, value in expected.items():
        check(type(doc[key]) is type(value) and doc[key] == value,
              ("diagnostic", key, doc, expected))


def word_result(name, shape, values):
    # All arithmetic for these synthetic fixtures is exactly representable.
    # Signed zero is intentional. Pack expected column-major doubles directly.
    le = [struct.pack("<d", x) for x in values]
    return dict(name=name, dtype="f64", shape=shape, order="column-major",
                encoding="ieee754-binary64-hex-word",
                raw_le_sha256=sha(b"".join(le)), bits=[x[::-1].hex() for x in le])


def validate_success(doc, digest, name, shape, values, receipt):
    header = dict(schema=1, status="computed", scope="dense-runtime-experimental",
                  profile="ordinary-f64-v1", plan_version=7, plan="branch-v1",
                  source_sha256=digest)
    check(set(doc) == set(header) | {"result", "receipt"}, "exclusive computed record")
    for key, value in header.items():
        check(type(doc[key]) is type(value) and doc[key] == value, ("header", key))
    check(doc["result"] == word_result(name, shape, values), "exact result metadata/bits/LE hash")
    check(all(type(i) is int for i in doc["result"]["shape"]), "integer axes")
    got = doc["receipt"]
    want = dict(receipt)
    want["created_dense_capacity"] = receipt["executed_literal_bytes"] + receipt["cow_gemm_output_bytes"]
    want["response_bound_bytes"] = 4096 + 19 * len(values)
    want["adapter_input_peak"] = 0
    want["gemm_scratch_heap_peak"] = 0
    want["gemm_adopted_buffers"] = receipt["gemm_calls"]
    for key, value in want.items():
        check(key in got and type(got[key]) is type(value) and got[key] == value, ("receipt", key, got))
    check(got["kernels_started"] == sum(got[k + "_kernels"] for k in ("pre", "then", "else", "post")),
          "whole branch kernel count")
    check(got["retained_dense_backing_bound"] ==
          got["all_plan_literal_bytes"] + got["potential_owned_output_bytes"], "all-region backing bound")
    for key, limit in (("estimated_work", 200_000_000), ("estimated_payload", 16 * 1024 * 1024)):
        check(type(got[key]) is int and 0 < got[key] <= limit, ("global budget", key))
    check(got["estimated_payload"] >= got["retained_dense_backing_bound"] + got["response_bound_bytes"],
          "global payload includes backing and response")
    return got["estimated_work"], got["estimated_payload"] - got["response_bound_bytes"]


# Public preregistration: each path is independent of result selection.
# A, B, C and U are column-major; D is computed independently from B * U.
MAIN_DIGESTS = {
    True: "fd36ab8dad7648755f22a2693a2ba1c136a701375f26e8f80251dda3d39c413c",
    False: "cf107ab997a2ab86d9d1495d278c274f1544a09c6ff2f8aa355d8e62f8b6ffe9",
}


def main_case(taken):
    x = 1 if taken else 2
    source = (f"X={x};A=[1,-0,3;4,5,6];B=A;\n"
              "if lt(X,2)\n"
              "B=cow_set_f64(A,2,2,-7);C=A(:,2);U=[2;3;4];\n"
              "else\nB=A;C=A(:,1);U=[4;3;2];B=cow_set_f64(B,1,1,-0);C=A(:,3);\n"
              "end\nD=gemm_f64(B,U);\n").encode("ascii")
    a = [1, 4, -0.0, 5, 3, 6]
    b = a.copy()
    if taken:
        b[3] = -7
        c, u = a[2:4], [2, 3, 4]
    else:
        b[0] = -0.0
        c, u = a[4:6], [4, 3, 2]
    d = [sum(b[r + 2 * j] * u[j] for j in range(3)) for r in range(2)]
    results = {"A": ([2, 3], a), "B": ([2, 3], b), "C": ([2, 1], c),
               "D": ([2, 1], d), "U": ([3, 1], u), "X": ([1, 1], [x])}
    receipt = dict(predicate_evaluations=1, taken_then=taken, pre_kernels=3,
                   then_kernels=3 if taken else 0, else_kernels=0 if taken else 4,
                   post_kernels=1, kernels_started=7 if taken else 8,
                   cow_detaches=1, cow_copied_bytes=48, cow_written_bytes=8,
                   executed_literal_bytes=88, cow_gemm_output_bytes=64,
                   gemm_calls=1, gemm_borrowed_bytes=72, gemm_input_copy_bytes=0,
                   gemm_output_bytes=16, view_ops=1 if taken else 2,
                   view_numeric_bytes_copied=0, all_plan_literal_bytes=112,
                   potential_owned_output_bytes=112, retained_dense_backing_bound=224)
    return source, results, receipt


NEGATIVES = (
    ("join-shape", b"X=0;\nif lt(X,1)\nY=[1,2];\nelse\nY=[1;2];\nend\n",
     "R2_JOIN_TYPE", (8, 15)),
    ("join-name", b"X=0;\nif lt(X,1)\nY=1;\nelse\nZ=2;\nend\n",
     "R2_JOIN_NAMES", (8, 15)),
    ("undefined-inactive", b"X=0;\nif lt(X,1)\nY=1;\nelse\nY=missing;\nend\n",
     "R_UNKNOWN_NAME", (28, 35)),
    ("bad-index-inactive", b"X=0;A=[1,2;3,4];\nif lt(X,1)\nY=A;\nelse\nY=cow_set_f64(A,3,1,0);\nend\n",
     "R_INDEX", (54, 55)),
    ("matrix-predicate", b"X=[1,2];\nif lt(X,1)\nY=1;\nelse\nY=2;\nend\n",
     "R2_PREDICATE_TYPE", (12, 19)),
    ("empty-arm", b"X=0;\nif lt(X,1)\nelse\nY=2;\nend\n",
     "R2_EMPTY_ARM", (8, 15)),
    ("nested-if", b"X=0;\nif lt(X,1)\nif lt(X,2)\nY=1;\nelse\nY=2;\nend\nelse\nY=3;\nend\n",
     "R2_CONTROL", (16, 18)),
    ("shadow", b"lt=1;X=0;\nif lt(X,1)\nY=1;\nelse\nY=2;\nend\n",
     "R_A03_PREDICATE_SHADOW", (13, 15)),
)


def corrupt_controls(doc, digest, name, shape, values, receipt):
    # A coherent new digest cannot legitimize wrong bits. Other witnesses have
    # correct numeric words but wrong executions or missing unselected capacity.
    mutants = []
    wrong = copy.deepcopy(doc)
    wrong["result"]["bits"][0] = "0000000000000000"
    wrong["result"]["raw_le_sha256"] = sha(b"".join(bytes.fromhex(w)[::-1] for w in wrong["result"]["bits"]))
    mutants.append(wrong)
    wrong = copy.deepcopy(doc)
    wrong["result"]["raw_le_sha256"] = "0" * 64
    mutants.append(wrong)
    for key, value in (("taken_then", not receipt["taken_then"]), ("predicate_evaluations", 0),
                       ("cow_copied_bytes", 0), ("all_plan_literal_bytes", 88),
                       ("retained_dense_backing_bound", 223),
                       ("then_kernels" if not receipt["taken_then"] else "else_kernels", 1)):
        wrong = copy.deepcopy(doc)
        wrong["receipt"][key] = value
        mutants.append(wrong)
    for bad in mutants:
        try:
            validate_success(bad, digest, name, shape, values, receipt)
        except ValueError:
            continue
        raise ValueError("corrupt record falsely passed")
    return len(mutants)


def continuity(exe, root):
    alias = b"A=[1,-0,3;4,5,6];B=A;\n"
    a = write(root, "alias.rscript", alias,
              "f1117ddc9c72558bc98291c1832939f10db6afec3e56c2db4c1052d3f62a0430")
    b = write(root, "cow.rscript", alias[:-1] + b"B=cow_set_f64(B,2,2,-7);\n",
              "61f28710be6a6f4054d1878cf43f68afd9022b3d8d9fef84837a539addf2f3df")
    for p, flags, digest in (
        (a, [], "ca12d56a9a72bcab8499c15566b7a666dc36c9988b2418b205bb88a6fe161127"),
        (b, ["--plan", "cow-v1"], "92fd8aee4dd8e03a3c9ffd010f10f621b6f032af071e4aa00d2ec997fba623e1"),
    ):
        raw, _ = invoke(exe, command(p, "B", flags), 0)
        check(sha(raw) == digest, ("v4/v5 bytes", p.name))
    p = write(root, "sparse.rscript", b"S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n",
              "6531c73f5d2c4fec6ccdc3a7884e8bc0a728ab3be8bfe2ac4b93617812955090")
    inputs = []
    carrier = b"NVCOO1\0\0" + struct.pack("<4Q", 3, 3, 5, 3)
    carrier += b"".join(struct.pack("<QQd", *t) for t in
                        ((1, 1, 2), (1, 1, -1), (2, 3, 4), (3, 2, -2), (3, 2, 2)))
    for i, (x, digest) in enumerate((
        ((3, 5, 7), "d870598fbfc0adc351b4e425440f6db423a3ef3270a876fd545bc1846ebf34de"),
        ((1, 2, 3), "21f936c9c0bbeb5ff0b9520d97f30ddfa6cdc6950c2ce2cab2da215eaf20fd9a"),
    ), 1):
        inputs.append(write(root, f"B-{i}.nvcoo", carrier + struct.pack("<3d", *x), digest))
    for i, digest in enumerate((
        "49abe96ef5a924dc51794711a1ba3a052fba7163c51db62dd1f2781f6dbdee6b",
        "8d521530f85ab5f31d4756f6c1c818fc943053593ac19711c0bd235ab111db77",
    ), 1):
        raw, _ = invoke(exe, command(p, "Y", ["--plan", "sparse-replay-v1", "--input", str(inputs[0]),
                                             "--input", str(inputs[1]), "--emit-case", str(i),
                                             "--sparse-bytes", "324"]), 0)
        check(sha(raw) == digest, ("v6 bytes", i))
    print("v4/v5/v6: all four frozen stdout digests unchanged", flush=True)


def execute_tests(exe, root, default_exe):
    continuity(exe, root)
    passed = denied = mutations = 0
    for taken in (True, False):
        source, results, receipt = main_case(taken)
        digest = MAIN_DIGESTS[taken]
        path = write(root, ("public-then" if taken else "public-else-equal") + ".rscript", source, digest)
        budgets = set()
        for name, (shape, values) in results.items():
            _, doc = invoke(exe, branch(path, name, 224), 0)
            budgets.add(validate_success(doc, digest, name, shape, values, receipt))
            passed += 1
            _, bad = invoke(exe, branch(path, name, 223), 2)
            validate_error(bad, "R3_RESIDENT_LIMIT")
            denied += 1
            if name == "A":
                mutations += corrupt_controls(doc, digest, name, shape, values, receipt)
        check(len(budgets) == 1, "result selection must not change whole-plan estimate")
        _, doc = invoke(exe, branch(path, "D"), 0)
        validate_success(doc, digest, "D", *results["D"], receipt)
        passed += 1
        print(path.name, "6 full cap selections, 6 exact short denials, default cap", flush=True)

    for name, source, code, span in NEGATIVES:
        path = root / (name + ".rscript")
        path.write_bytes(source)
        _, bad = invoke(exe, branch(path, "Y"), 2)
        validate_error(bad, code, span)
        denied += 1

    for selected, digit, digest in (
        (False, 0, "d0239e6e53d59318e204655da6568b6ec898a04e206fd8e1ceebb06e7f62e5dd"),
        (True, 2, "22bcb778daf09652c25d1bad0a3fb47b8e8fa4211f5bc9b87b58a35a11bac0b5"),
    ):
        source = (f"X={digit};P=1e308;Q=2;\nif lt(X,1)\nR=7;\nelse\n"
                  "R=gemm_f64(P,Q);\nend\nZ=R;\n").encode("ascii")
        path = write(root, f"overflow-{selected}.rscript", source, digest)
        _, bad = invoke(exe, branch(path, "Z", 47), 2)
        validate_error(bad, "R3_RESIDENT_LIMIT")
        denied += 1
        if selected:
            _, bad = invoke(exe, branch(path, "Z", 48), 2)
            validate_error(bad, "R4_GEMM_NONFINITE_OUTPUT", (40, 53), 5)
            denied += 1
        else:
            _, doc = invoke(exe, branch(path, "Z", 48), 0)
            validate_success(doc, digest, "Z", [1, 1], [7], dict(
                predicate_evaluations=1, taken_then=True, pre_kernels=4,
                then_kernels=1, else_kernels=0, post_kernels=0, kernels_started=5,
                all_plan_literal_bytes=40, potential_owned_output_bytes=8,
                retained_dense_backing_bound=48, executed_literal_bytes=40, cow_gemm_output_bytes=0,
                cow_detaches=0, cow_copied_bytes=0, cow_written_bytes=0, gemm_calls=0,
                gemm_input_copy_bytes=0, gemm_borrowed_bytes=0, gemm_output_bytes=0,
                view_ops=0, view_numeric_bytes_copied=0))
            passed += 1
    print("overflow: unselected kernel skipped, chosen kernel refused; both caps enforced", flush=True)

    for count, digest in (
        (256, "d94a6b1e962b6c4b2e9f53015553cfe7fdc489552e8835042887ffc9b9ca31fa"),
        (257, "0075b372d0087e30678396e74fc52ed3b36223e7b34b359e30aa3228cfba3fcc"),
    ):
        source = b"X=0;\nif lt(X,1)\n" + b"Y=1;\n" * 255 + b"else\n" + b"Y=2;\n" * count + b"end\n"
        path = write(root, f"aggregate-{count}.rscript", source, digest)
        if count == 257:
            _, bad = invoke(exe, branch(path, "Y", 8388608), 2)
            pos = source.rindex(b"Y=2;") + 2
            validate_error(bad, "R_STATEMENT_LIMIT", (pos, pos + 1))
            denied += 1
            continue
        _, doc = invoke(exe, branch(path, "Y", 4104), 0)
        validate_success(doc, digest, "Y", [1, 1], [1], dict(
            predicate_evaluations=1, taken_then=True, pre_kernels=2, then_kernels=255,
            else_kernels=0, post_kernels=0, kernels_started=257, all_plan_literal_bytes=4104,
            potential_owned_output_bytes=0, retained_dense_backing_bound=4104,
            executed_literal_bytes=2056, cow_gemm_output_bytes=0, cow_detaches=0,
            cow_copied_bytes=0, cow_written_bytes=0, gemm_calls=0, gemm_borrowed_bytes=0,
            gemm_input_copy_bytes=0, gemm_output_bytes=0, view_ops=0, view_numeric_bytes_copied=0))
        passed += 1
        _, bad = invoke(exe, branch(path, "Y", 4103), 2)
        validate_error(bad, "R3_RESIDENT_LIMIT")
        denied += 1
    print("aggregate: 512 assignments at exact bound, 513 assignments refused", flush=True)

    path = root / "public-then.rscript"
    _, bad = invoke(exe, branch(path, "NotDeclared"), 2)
    validate_error(bad, "R5_RESULT_NAME")
    denied += 1
    _, bad = invoke(exe, branch(path, "A", 0), 2)
    validate_error(bad, "R3_RESIDENT_LIMIT")
    denied += 1
    nonexistent = root / "not-a-source.rscript"
    for cap in ("-1", "+1", "01", "", "8388609", "18446744073709551616"):
        _, bad = invoke(exe, branch(nonexistent, "A", cap), 2)
        validate_error(bad, "R_CLI_USAGE")
        denied += 1
    for flags in (["--resident-bytes", "1", "--resident-bytes", "2"],
                  ["--plan", "branch-v1"], ["--sparse-bytes", "224"]):
        _, bad = invoke(exe, branch(nonexistent, "A") + flags, 2)
        validate_error(bad, "R_CLI_USAGE")
        denied += 1
    if default_exe is not None:
        _, bad = invoke(default_exe, branch(path, "A"), 2)
        check(bad.get("status") == "error" and bad.get("scope") != "dense-runtime-experimental"
              and "result" not in bad, "default command refused")
        print("default-off CLI witness passed", flush=True)
    print(f"PASS: {passed} v7 computations, {denied} v7 refusals, {mutations} corrupt-record controls, "
          "4 prior-version stdout digests", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("--default-exe", type=Path)
    args = parser.parse_args()
    exe = args.exe.resolve(strict=True)
    default_exe = args.default_exe.resolve(strict=True) if args.default_exe is not None else None
    with tempfile.TemporaryDirectory(prefix="ruat-branch-") as tmp:
        execute_tests(exe, Path(tmp), default_exe)


if __name__ == "__main__":
    main()
