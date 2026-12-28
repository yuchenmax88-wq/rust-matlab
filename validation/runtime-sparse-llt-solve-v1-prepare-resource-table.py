#!/usr/bin/env python3
"""Regenerate independent public sparse LLT solve resource table, with LF on all hosts."""
import pathlib
import subprocess
import sys
import tempfile

source = pathlib.Path(__file__).resolve().parent
oracle = "nv-sparse-01c-public-resource-oracle.py"
generator = "nv-sparse-01c-resource-regression-gen.py"

def lf(path):
    return path.read_bytes().replace(b"\r\n", b"\n")

with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    for name in (oracle, generator):
        (root / name).write_bytes(lf(source / name))
    subprocess.run([sys.executable, "-I", "-B", str(root / oracle), str(root)],
                   check=True, stdout=subprocess.DEVNULL)
    for filename in ("nv-sparse-01c-public-resource-small.json",
                     "nv-sparse-01c-public-resource-large.json"):
        out = root / filename
        out.write_bytes(lf(out))
    table = root / "resource_regression_data.rs"
    subprocess.run([sys.executable, "-I", "-B", str(root / generator), str(root), str(table)],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["rustfmt", "--edition", "2024", str(table)], check=True)
    sys.stdout.buffer.write(lf(table))
