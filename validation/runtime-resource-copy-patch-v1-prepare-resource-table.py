#!/usr/bin/env python3
"""Regenerate the independent public scalar-patch trace table with canonical LF."""
import pathlib,subprocess,sys,tempfile
source=pathlib.Path(__file__).resolve().parent
with tempfile.TemporaryDirectory() as d:
 root=pathlib.Path(d)
 for name in ("nv-res-01a2a-resource-prereg.py","nv-res-01a2a-resource-trace-gen.py"):
  (root/name).write_bytes((source/name).read_bytes().replace(b"\r\n",b"\n"))
 raw=subprocess.check_output([sys.executable,"-I","-B",str(root/"nv-res-01a2a-resource-prereg.py")]).replace(b"\r\n",b"\n")
 inp=root/"trace.json";inp.write_bytes(raw)
 out=root/"copy_patch_resource_data.rs"
 subprocess.run([sys.executable,"-I","-B",str(root/"nv-res-01a2a-resource-trace-gen.py"),str(inp),str(out)],check=True)
 subprocess.run(["rustfmt","--edition","2024",str(out)],check=True)
 sys.stdout.buffer.write(out.read_bytes().replace(b"\r\n",b"\n"))
