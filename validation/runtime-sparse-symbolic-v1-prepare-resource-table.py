#!/usr/bin/env python3
"""Regenerate the public independent resource regression table, with LF on all hosts."""
import pathlib
import subprocess
import sys
import tempfile

source = pathlib.Path(__file__).resolve().parent
names = (
    "nv-sparse-01a-resource-public-oracle.py",
    "nv-sparse-01a-resource-public-large.py",
    "nv-sparse-01a-resource-regression-gen.py",
)

def lf(path):
    return path.read_bytes().replace(b"\r\n", b"\n")

with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    for name in names:
        (root / name).write_bytes(lf(source / name))
    for script, filename in (
        (names[0], "nv-sparse-01a-resource-public-expected.json"),
        (names[1], "nv-sparse-01a-resource-public-large-expected.json"),
    ):
        out = root / filename
        subprocess.run([sys.executable, "-I", "-B", str(root / script), str(out)],
                       check=True, stdout=subprocess.DEVNULL)
        out.write_bytes(lf(out))
    table = root / "resource_regression_data.rs"
    subprocess.run([sys.executable, "-I", "-B", str(root / names[2]), str(root), str(table)],
                   check=True, stdout=subprocess.DEVNULL)
    sys.stdout.buffer.write(lf(table))
