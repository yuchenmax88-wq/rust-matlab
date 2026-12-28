#!/usr/bin/env python3
"""Convert frozen independent public scalar-patch fixture JSON to Rust trace table."""
import hashlib,json,pathlib,sys
data=pathlib.Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(data).hexdigest()=="291517b41858e0969f9d0d25a5d653c029a7c6af17c03f2079cd2fe8e0cd574e"
x=json.loads(data)
s='// Independent literal chunk trace from frozen scalar predicate oracle.\nconst CASES:&[Case]=&[\n'
for c in x['cases']:
 off,n=c['source_range'];po,p,v=c['patch'];s+=f'Case{{name:"{c["id"]}",source_len:{c["source_len"]},range:ByteRangeV1{{offset:{off},len:{n}}},patch:ScalarBytePatchV1{{offset:{po},len:{p},value:{v}}},work:{c["work"]},chunks:&['
 for ch in c['trace']:
  src='None'if ch['source_offset']is None else f'Some({ch["source_offset"]})'
  s+=f'Chunk{{kind:CopyPatchChunkKind::{ch["kind"]},start:{ch["initialized"]},len:{ch["chunk"]},source:{src},before:{ch["work_before"]},after:{ch["work_after"]}}},'
 s+=']},\n'
s+='];\n'
pathlib.Path(sys.argv[2]).write_bytes(s.encode("utf-8"))
