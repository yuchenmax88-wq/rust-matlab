#!/usr/bin/env python3
"""Record canonical native and offline build artifacts; no packaging claim."""
import hashlib
import json
import os
from pathlib import Path
import sys

MIB = 1024 * 1024
TARGET = Path("target")
artifacts = (
    (TARGET / ("release/ruat.exe" if os.name == "nt" else "release/ruat"),
     # N7d3b measured Linux O3 CLI 9,502,392 B (N7d3a 9,407,752 B).
     # Add only 128 KiB to the prior 9 MiB artifact envelope for the real
     # primary COD operators/receipts. Keep O3 and all numerical gates.
     # N7e2 measured Linux O3 native CLI 9,596,800 B (N7e1 9,560,776 B).
     # Add 64 KiB to the existing envelope for actual ordinary planar FFT,
     # IFFT, typed receipts and diagnostic presentation.
     # This is a binary artifact budget, not a runtime or data-size limit.
     9 * MIB + 192 * 1024),
    (TARGET / "wasm32-unknown-unknown/release-size/libruat.rlib", None),
    (TARGET / "ruat-workbench.wasm", 26 * MIB),
    (TARGET / "RUAT.html", 26 * MIB),
)
rows = []
for p, limit in artifacts:
    if not p.is_file() or p.is_symlink():
        sys.exit(f"Missing plain canonical artifact: {p}")
    size = p.stat().st_size
    if size == 0 or (limit is not None and size > limit):
        sys.exit(f"Invalid canonical artifact size: {p}: {size} bytes (limit {limit})")
    with p.open("rb") as f:
        sha = hashlib.file_digest(f, "sha256").hexdigest()
    rows.append({"path": p.as_posix(), "bytes": size, "sha256": sha, "limit_bytes": limit})
print(json.dumps({"scope": "canonical_build_artifacts_only", "artifacts": rows},
                 sort_keys=True))
