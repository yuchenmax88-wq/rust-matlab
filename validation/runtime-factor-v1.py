#!/usr/bin/env python3
"""Run the real public reusable LU demo against independent synthetic predictions."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def parse(line, prefix):
    tag, *entries = line.split("|")
    assert tag == prefix, line
    fields = dict(i.split("=", 1) for i in entries)
    assert len(fields) == len(entries)
    return fields


def main():
    assert len(sys.argv) == 2, "Usage: runtime-factor-v1.py EXECUTABLE"
    oracle = Path(__file__).with_name("runtime-factor-v1-oracle.py")
    assert hashlib.sha256(oracle.read_bytes()).hexdigest() == "650158329ffe81621de62c17edf237ca9deb66b3e109086e14d58095e8b0cf8a"
    predicted = subprocess.check_output([sys.executable, "-I", "-B", str(oracle), "--suite", "public"])
    # Python text stdout uses CRLF on Windows pipes. Hash the canonical LF JSON
    # stream; retain the frozen independent expected-byte digest and reject
    # any stray carriage return rather than accepting arbitrary data changes.
    predicted = predicted.replace(b"\r\n", b"\n")
    assert b"\r" not in predicted
    assert hashlib.sha256(predicted).hexdigest() == "2213d12af9e481d67c4403d6f3ad9872cbc0bbeb17c72145d14f794ea141a2cf"
    case = json.loads(predicted)["cases"][0]
    factor = case["factor"]
    demo = subprocess.run([str(Path(sys.argv[1]).resolve())], check=True,
                          text=True, capture_output=True, timeout=60)
    assert not demo.stderr, demo.stderr
    lines = demo.stdout.splitlines()
    assert len(lines) == 5
    actual = parse(lines[0], "A0401_FACTOR")
    expected = {
        "source": factor["source_digest"], "factor": factor["factor_digest"],
        "resident": str(factor["factor_numeric_resident_bytes"]), "work": "1929",
        "polls": "19", "pivots": str(factor["counts"]["pivots_completed"]),
        "swaps": str(factor["counts"]["pivot_suffix_swaps"]),
    }
    assert actual == expected, (actual, expected)
    for line, job, work, polls in zip(lines[1:4], case["solves"][:3], [1644, 1644, 1747], [12, 12, 19]):
        exp = job["expected"]
        expect = {"name": job["label"], "x": ",".join(exp["x_column_major"]),
                  "resident": str(exp["solve_numeric_resident_bytes"]),
                  "work": str(work), "polls": str(polls),
                  "forward": str(exp["counts"]["forward_pivots_completed"]),
                  "adoptions": "1"}
        assert parse(line,"A0401_SOLVE") == expect, (line, expect)
    assert lines[4] == "A0401_PASS|same_immutable_factor|no_refactor"
    print(json.dumps({"status":"pass","factor_jobs":1,"solves":3,"raw_output_words":12,
                      "scope":"public synthetic ordinary binary64; no timing or MATLAB comparison"}))


if __name__ == "__main__":
    main()
