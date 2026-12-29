#!/usr/bin/env python3
"""Public synthetic profiled GEMM route smoke. No private V/R/P inputs or timing."""
import json
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

enabled, disabled = (Path(v).resolve() for v in sys.argv[1:])
def bits(v):
    return struct.pack(">d", v).hex()

def run(exe, args, data=None, want=0):
    p = subprocess.run([str(exe), *args], input=data, capture_output=True, timeout=120)
    assert p.returncode == want and not p.stderr, (args, p.returncode, p.stdout, p.stderr)
    return p.stdout, [json.loads(row) for row in p.stdout.splitlines()]

def fast(backend):
    return ["--gemm-profile", "ordinary-fast-fma-v1", "--gemm-backend", backend]

def fields(d, backend, committed, actual):
    assert (d["schema"], d["profile"], d["requested_backend"],
            d["actual_backend"], d["gemm_completed_calls"]) == (
        4, "ordinary-fast-fma-v1", backend, actual, committed), d

def value(d):
    y = d["variables"]["Y"]
    assert y["shape"] == [2, 2]
    assert y["bits"] == list(map(bits, [2, 6, 6, 12])), d

source = b"A=[1,2;3,4];B=[2,0;0,3];Y=A*B;"
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / "synthetic.rscript"
    path.write_bytes(source)
    args = ["calc", str(path), "--result", "Y"]
    ordinary = ["--gemm-profile", "ordinary-f64-v1"]
    raw, rows = run(enabled, args)
    assert len(rows) == 1 and rows[0]["schema"] == 3
    value(rows[0])
    for exe, opt in [(enabled, ordinary), (disabled, []), (disabled, ordinary)]:
        assert run(exe, args + opt)[0] == raw, "ordinary default/explicit must be byte-identical"
    missing = ["calc", str(path.with_name("no-source.rscript"))]
    bad = run(enabled, missing + ordinary + ["--gemm-backend", "scalar-fma"], want=2)[1][0]
    assert (bad["schema"], bad["code"], bad["stage"]) == (3, "R_NATIVE_GEMM_PROFILE", "options")
    assert "requested_backend" not in bad and bad["kernels_started"] == 0
    for backend in ("scalar-fma", "x86-v3-fma"):
        flags = fast(backend)
        unavailable = run(disabled, missing + flags, want=2)[1][0]
        fields(unavailable, backend, 0, None)
        assert (unavailable["code"], unavailable["stage"], unavailable["unavailable_reason"],
                unavailable["paid_gemm_work"], unavailable["kernels_started"]) == (
            "R_NATIVE_GEMM_BACKEND_UNAVAILABLE", "options", "feature-disabled", 0, 0), unavailable
        # A CI machine without V3 must return a typed refusal, not silently skip
        # or pass this required actual-platform execution gate.
        d = run(enabled, args + flags)[1][0]
        fields(d, backend, 1, backend)
        value(d)
        assert d["receipt"]["work_spent"] == rows[0]["receipt"]["work_spent"]
        assert d["receipt"]["program_metadata_bytes"] == rows[0]["receipt"]["program_metadata_bytes"]
        assert d["receipt"]["effective_metadata_bytes"] == rows[0]["receipt"]["effective_metadata_bytes"]
        d = run(enabled, ["workbench", "session-script-run", *flags], source)[1][0]
        fields(d, backend, 1, backend)
        value(d)
        no_gemm = path.with_name("no-gemm.rscript")
        no_gemm.write_bytes(b"Y=ones_f64(1,1);")
        d = run(enabled, ["calc", str(no_gemm), "--result", "Y", *flags])[1][0]
        fields(d, backend, 0, None)
        # Prior success persists; a staged success before an unrelated failure
        # does not increment count, and has no failing GEMM work prefix.
        seq = source + b"\nY=Y*B;Z=1./0;\n:get Y\n:quit\n"
        rr = run(enabled, ["repl", *flags], seq)[1]
        assert len(rr) == 3, rr
        fields(rr[0], backend, 1, backend)
        fields(rr[1], backend, 1, backend)
        assert rr[1]["code"] == "R_NATIVE_BINARY_NONFINITE" and rr[1]["paid_gemm_work"] == 0
        fields(rr[2], backend, 1, backend)
        value(rr[2])
print("P2 public native profile smoke GO: scalar + actual V3, calc/repl/workbench, refusal/rollback/default")
