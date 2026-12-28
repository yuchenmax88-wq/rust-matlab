#!/usr/bin/env python3
"""Regenerate public native-DC references in an isolated directory.
Use binary stdout and explicit LF for frozen print-based generators.
No product execution, source edits, tolerance adjustments or fixture updates.
"""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent.parent
RUN = ("import runpy,sys;sys.stdout.reconfigure(newline='\\n');"
       "runpy.run_path(sys.argv[1],run_name='__main__')")


def invoke(script, stdin=None):
    return subprocess.run([sys.executable, "-I", "-B", "-c", RUN, str(script)],
                          input=stdin, stdout=subprocess.PIPE, check=True).stdout


def exact(actual, expected):
    assert actual == (ROOT / expected).read_bytes(), expected


def files_generated(relative, scripts, outputs):
    with tempfile.TemporaryDirectory(prefix="native-dc-ref-") as tmp:
        tmp = Path(tmp)
        for script in scripts:
            shutil.copyfile(ROOT / relative / script, tmp / script)
        for script in scripts:
            invoke(tmp / script)
        for local, expected in outputs:
            exact((tmp / local).read_bytes(), expected)


V1 = Path("validation/native-dc-v1")
D1 = Path("validation/native-dc-compile-v2")
D2 = Path("validation/native-dc-solve-v2")
for name in (V1, D1):
    files_generated(name, ["reference.py"], [
        ("reference.json", name / "reference.json"),
        ("table.rs", Path("tests/fixtures") / name.name / "table.rs"),
    ])
files_generated(V1 / "resource-r", ["oracle.py"], [
    ("expected.json", V1 / "resource-r/expected.json"),
])
rr = D1 / "resource-r"
raw = invoke(ROOT / rr / "reference.py")
exact(raw, rr / "reference.json")
exact(invoke(ROOT / rr / "render.py", raw),
      Path("src/resource_context_v1/ledger_v1/group_native/d1-cases.rs"))
files_generated(D2, ["math-reference.py", "render.py"], [
    ("math-reference.json", D2 / "math-reference.json"),
    ("zero-bounds.json", D2 / "zero-bounds.json"),
    ("table.rs", Path("tests/fixtures/native-dc-solve-v2/table.rs")),
])
rr = D2 / "resource-r"
files_generated(rr, ["oracle.py", "render.py"], [
    ("expected.json", rr / "expected.json"),
    ("dc2-case-table.rs",
     Path("src/resource_context_v1/ledger_v1/group_native/dc2-case-table.rs")),
])
print("All six native-DC public reference groups byte-exact.")
