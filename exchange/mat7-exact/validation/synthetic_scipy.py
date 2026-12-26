"""Optional explicit SciPy interoperability check on synthetic data only."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

import numpy as np
import scipy
from scipy.io import loadmat, savemat

if len(sys.argv) != 3:
    raise SystemExit("usage: synthetic_scipy.py ADAPTER NEW_EVIDENCE_DIRECTORY")
binary = Path(sys.argv[1]).resolve(strict=True)
out = Path(sys.argv[2]).resolve()
out.mkdir(exist_ok=False)

def run(*args):
    p = subprocess.run([str(binary), *map(str,args)], check=True, capture_output=True)
    assert not p.stderr
    r = json.loads(p.stdout)
    assert r["status"] == "ok"
    return r

def f64_bits(a):
    return np.ascontiguousarray(a, dtype="<f8").view("<u8")

real = np.array([[1., -0., 5e-324],
                 [np.finfo(np.float64).max, -2., np.finfo(np.float64).tiny]], dtype="<f8")
complex_value = np.empty((2,2),dtype="<c16")
complex_value.real = [[1.,2.],[-0.,-4.]]
complex_value.imag = [[-0.,0.],[5e-324,-3.]]
expected = {"A":real, "Long_name":complex_value}

def same(a,b):
    assert a.shape == b.shape and np.iscomplexobj(a) == np.iscomplexobj(b)
    assert np.array_equal(f64_bits(a.real),f64_bits(b.real)), "real bits"
    if np.iscomplexobj(a):
        assert np.array_equal(f64_bits(a.imag),f64_bits(b.imag)), "imaginary bits"

def csv(a):
    return ",".join(repr(float(x)) for x in a.ravel(order="C"))

source=out/"source.ruws"
source.write_text("ruat-workspace 2\n" + "".join(
    ("complex" if np.iscomplexobj(a) else "var") + f"\t{n}\t{a.shape[0]}\t{a.shape[1]}\t"+
    csv(a.real) + ("\t" + csv(a.imag) if np.iscomplexobj(a) else "") + "\n"
    for n,a in expected.items()), encoding="utf-8")
native_mat=out/"native.mat"
export=run("export",source,native_mat)
loaded=loadmat(native_mat,verify_compressed_data_integrity=True)
assert {k for k in loaded if not k.startswith("__")} == set(expected)
for name,a in expected.items():
    same(loaded[name],a)
scipy_mat=out/"scipy.mat"
savemat(scipy_mat,expected,format="5",do_compression=True)
native_ws=out/"scipy.ruws"
run("import",scipy_mat,native_ws)
lines=native_ws.read_text(encoding="utf-8").splitlines()
assert lines[0]=="ruat-workspace 2"
seen=set()
for line in lines[1:]:
    kind,name,r,c,re,*im=line.split("\t")
    assert name not in seen and kind in ("var","complex")
    seen.add(name)
    shape=(int(r),int(c))
    part=lambda s: np.array([float(x) for x in s.split(",")],dtype="<f8").reshape(shape)
    a=part(re)
    if im:
        z=np.empty(shape,dtype="<c16")
        z.real=a;z.imag=part(im[0]);a=z
    same(a,expected[name])
assert seen==set(expected)
report={"scope":"independent SciPy synthetic bidirectional check, not MATLAB",
        "scipy":scipy.__version__,"numpy":np.__version__,
        "rust_export_sha256":hashlib.sha256(native_mat.read_bytes()).hexdigest(),
        "scipy_export_sha256":hashlib.sha256(scipy_mat.read_bytes()).hexdigest(),
        "rust_to_scipy":"bitwise exact both arrays, including signed zero and subnormal",
        "scipy_to_rust":"bitwise exact both arrays, including signed zero and subnormal"}
assert report["rust_export_sha256"]==export["mat_sha256"]
(out/"RESULT.json").write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps(report))
