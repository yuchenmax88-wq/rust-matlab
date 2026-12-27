#!/usr/bin/env python3
"""Run the two public A01-02 examples against frozen independent synthetic expectations.

This is a portable release-binary check, not a MATLAB comparison or timing benchmark.
"""
import ast
import json
from pathlib import Path
import struct
import subprocess
import sys


def output(path):
    completed = subprocess.run(
        [str(Path(path).resolve())], capture_output=True, text=True,
        timeout=60, check=True
    )
    assert completed.stderr == "", completed.stderr
    return completed.stdout.splitlines()


def fields(line, prefix):
    tag, *pairs = line.split("|")
    assert tag == prefix, line
    parsed = dict(pair.split("=", 1) for pair in pairs)
    assert len(parsed) == len(pairs), line
    return parsed


def raw(values):
    return [struct.pack(">d", float(v)).hex() for v in values]


def main():
    assert len(sys.argv) == 3, "Usage: runtime-mixed-array-v1.py STATIC_EXE RUNTIME_EXE"
    ref = json.loads(Path(__file__).with_name("runtime-mixed-array-v1-reference.json").read_text())
    static = output(sys.argv[1])
    assert len(static) == 66
    actual_fields = {}
    for line in static[:64]:
        (key, val), = fields(line, "A0102_PRICE").items()
        assert key not in actual_fields
        actual_fields[key] = int(val)
    assert actual_fields == ref["fields"]
    observed = fields(static[64], "A0102_STATIC")
    for key in ("request_bytes", "structural_bytes"):
        observed[key] = int(observed[key])
    assert observed == ref["static"]
    assert static[65] == "A0102_STATIC_ONLY|passed|actual_owned_handle_compile_and_price|no_numeric_execution"
    runtime = output(sys.argv[2])
    assert len(runtime) == 5
    for line, expected in zip(runtime[:4], ref["cases"]):
        actual = fields(line, "A0102_RUN")
        actual["Y_raw"] = raw(ast.literal_eval(actual.pop("Y")))
        for key in ("view_shape", "view_stride"):
            actual[key] = ast.literal_eval(actual[key])
        for key in ("N", "materialized", "borrowed_gemm", "peak", "final", "owner_bytes"):
            actual[key] = int(actual[key])
        assert actual == expected, (actual, expected)
    assert runtime[4] == "A0102_RUN|passed|actual_native_gemm_explicit_materialization_same_mixed_driver"
    print(json.dumps({"status": "pass", "static_fields": 64, "runtime_jobs": 4,
                      "raw_output_words": 16, "scope": "public synthetic, no timing"}))


if __name__ == "__main__":
    main()
