#!/usr/bin/env python3
"""Regenerate the public independent LLT resource regression table, with LF on all hosts."""
import pathlib
import subprocess
import sys
import tempfile

source = pathlib.Path(__file__).resolve().parent
names = (
    "nv-sparse-01b-r2-resource-quote.py",
    "nv-sparse-01b-r2-resource-public-oracle.py",
    "nv-sparse-01b-r2-resource-public-large.py",
    "nv-sparse-01b-resource-regression-gen.py",
)

def lf(path):
    return path.read_bytes().replace(b"\r\n", b"\n")

with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    for name in names:
        (root / name).write_bytes(lf(source / name))
    for script, filename in (
        (names[1], "nv-sparse-01b-r2-resource-public-expected.json"),
        (names[2], "nv-sparse-01b-r2-resource-public-large-expected.json"),
    ):
        out = root / filename
        subprocess.run([sys.executable, "-I", "-B", str(root / script), str(out)],
                       check=True, stdout=subprocess.DEVNULL)
        out.write_bytes(lf(out))
    table = root / "resource_regression_data.rs"
    subprocess.run([sys.executable, "-I", "-B", str(root / names[3]), str(root), str(table)],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["rustfmt", "--edition", "2024", str(table)], check=True)
    sys.stdout.buffer.write(lf(table))
