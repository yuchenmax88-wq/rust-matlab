"""Independent inert typed Level5 file-to-file fixtures; no MATLAB-generated data."""
from pathlib import Path
import hashlib,json,struct,subprocess,sys,zlib
assert len(sys.argv)==3
cli,out=(Path(x).resolve() for x in sys.argv[1:]);out.mkdir(exist_ok=False)
sha=lambda x:hashlib.sha256(x).hexdigest()
# Every record is independently authored as raw unsigned bit words, not cast.
CASES=[
 ("Double",6,9,8,2,2,[0x8000000000000000,1,0x7fefffffffffffff,0]),
 ("Single",7,7,4,2,3,[0x80000000,1,0x00800000,0x7f7fffff,0,0xff7fffff]),
 ("I8",8,1,1,1,2,[0x80,0x7f]),
 ("U8",9,2,1,1,2,[0,0xff]),
 ("I16",10,3,2,1,2,[0x8000,0x7fff]),
 ("U16",11,4,2,1,2,[0,0xffff]),
 ("I32",12,5,4,1,2,[0x80000000,0x7fffffff]),
 ("U32",13,6,4,1,2,[0,0xffffffff]),
 ("I64",14,12,8,1,2,[0x8000000000000000,0x7fffffffffffffff]),
 ("U64",15,13,8,1,3,[0,0x0020000000000001,0xffffffffffffffff]),
 ("Logic",0x209,2,1,1,4,[0,1,0,1]),
 ("SmallOne",8,1,1,1,1,[0x81]),
]
CLASS={6:"mxDOUBLE",7:"mxSINGLE",8:"mxINT8",9:"mxUINT8",10:"mxINT16",11:"mxUINT16",12:"mxINT32",13:"mxUINT32",14:"mxINT64",15:"mxUINT64",0x209:"mxUINT8"}
STORAGE={1:"miINT8",2:"miUINT8",3:"miINT16",4:"miUINT16",5:"miINT32",6:"miUINT32",7:"miSINGLE",9:"miDOUBLE",12:"miINT64",13:"miUINT64"}
def header(e):return b"MATLAB 5.0 MAT-file, independent typed synthetic".ljust(116,b" ")+bytes(8)+struct.pack(e+"H",256)+(b"IM" if e=="<" else b"MI")
def tag(e,k,b,small=False):
 if small:
  assert 1<=len(b)<=4
  return struct.pack(e+"I",(len(b)<<16)|k)+b+bytes(4-len(b))
 return struct.pack(e+"II",k,len(b))+b+bytes((-len(b))%8)
def matrix(e,c):
 name,flag,k,w,r,n,words=c;fmt={1:"B",2:"H",4:"I",8:"Q"}[w]
 plane=struct.pack(e+str(len(words))+fmt,*words)
 prefix=tag(e,6,struct.pack(e+"II",flag,0))+tag(e,5,struct.pack(e+"II",r,n))+tag(e,1,name.encode())
 payload=prefix+tag(e,k,plane,small=name=="SmallOne")
 full=tag(e,14,payload)
 return full,8+len(prefix)+(4 if name=="SmallOne" else 8),plane
def run(args,exit):
 r=subprocess.run([cli,*map(str,args)],capture_output=True,timeout=30);assert r.returncode==exit and not r.stderr,(args,r.returncode,r.stdout,r.stderr)
 data=json.loads(r.stdout);assert data['status']==('ok' if exit==0 else 'error')
 return data,r.stdout
summary={}
for e in ("<",">"):
 p=out/("le" if e=="<" else "be");p.mkdir()
 mats=[matrix(e,c) for c in CASES];source=header(e)+b"".join(m[0] for m in mats)
 src=p/"source.mat";src.write_bytes(source)
 report,rb=run(["inspect-typed",src],0);(p/"inspect.json").write_bytes(rb)
 assert report['schema']=="ruat-mat5-typed-experimental/1" and report['source_sha256']==sha(source) and report['source_bytes']==len(source)
 assert report['native_conversion'] is False and report['source_execution'] is False and report['identity_authenticated'] is False
 at=128
 for c,(wire,off,plane),v in zip(CASES,mats,report['variables'],strict=True):
  name,flag,k,w,r,n,words=c
  assert (v['name'],v['class'],v['storage'],v['logical'],v['width'],v['rows'],v['cols'])==(name,CLASS[flag],STORAGE[k],flag==0x209,w,r,n)
  assert (v['wire_offset'],v['wire_bytes'],v['wire_sha256'])==(at,len(wire),sha(wire))
  assert (v['plane_offset'],v['plane_bytes'],v['plane_sha256'])==(at+off,len(plane),sha(plane))
  assert source[at+off:at+off+len(plane)]==plane
  at+=len(wire)
 assert at==len(source)
 dest=p/"selected.mat";selected=["Single","U64","Logic","SmallOne"]
 result,rb=run(["extract-typed",src,dest,*reversed(selected)],0);(p/"extract.json").write_bytes(rb)
 expected=header(e)+b"".join(m[0] for c,m in zip(CASES,mats) if c[0] in selected)
 assert result['selected']==selected and set(result['excluded'])==set(c[0] for c in CASES)-set(selected)
 assert dest.read_bytes()==expected and result['target_sha256']==sha(expected)
 selected_info,rb=run(["inspect-typed",dest],0);(p/"selected-inspect.json").write_bytes(rb)
 assert [v['name'] for v in selected_info['variables']]==selected
 for v in selected_info['variables']:
  old=next(x for x in report['variables'] if x['name']==v['name'])
  for k in ['class','storage','logical','width','rows','cols','wire_sha256','plane_sha256']:
   assert old[k]==v[k]
 run(["extract-typed",src,dest,"Double"],2);assert dest.read_bytes()==expected
 allfile=p/"all.mat";run(["extract-typed",src,allfile],0);assert allfile.read_bytes()==source
 assert src.read_bytes()==source
 run(["inspect",src],2)
 summary[p.name]={"source_sha256":sha(source),"selected_sha256":sha(expected),"variables":len(CASES),"components":sum(len(c[-1]) for c in CASES)}
# Negative whole-carrier validation and selector refusal, no target output.
e="<";valid=matrix(e,CASES[0])[0];base=header(e)+valid
def bad(c):return matrix(e,c)[0]
def zmember(x):
 z=zlib.compress(x);return struct.pack("<II",15,len(z))+z
errors={
 "storage":base+bad(("Y",7,9,8,1,1,[0])),
 "logical":base+bad(("Y",0x209,2,1,1,1,[2])),
 "complex":base+bad(("Y",0x806,9,8,1,1,[0])),
 "global":base+bad(("Y",0x406,9,8,1,1,[0])),
 "single-inf":base+bad(("Y",7,7,4,1,1,[0x7f800000])),
 "double-nan":base+bad(("Y",6,9,8,1,1,[0x7ff8000000000001])),
 "duplicate":base+bad(("Double",8,1,1,1,1,[0])),
 "shape":base+bad(("Y",7,7,4,1,2,[0])),
 "compressed":base+zmember(matrix(e,CASES[1])[0]),
 "trailing":base+b"X",
 "bad-name":base+bad(("1Y",8,1,1,1,1,[0])),
 "truncated":base+matrix(e,CASES[1])[0][:-1],
 "excess-count":base+b"".join(bad((f"Y{i}",8,1,1,1,1,[0])) for i in range(128)),
}
p=out/"refusals";p.mkdir()
for name,raw in errors.items():
 src=p/(name+".mat");dst=p/(name+"-out.mat");src.write_bytes(raw)
 r,rb=run(["extract-typed",src,dst,"Double"],2);assert r['schema']=="ruat-mat5-typed-experimental/1" and not dst.exists() and src.read_bytes()==raw
 (p/(name+".json")).write_bytes(rb)
src=p/"valid.mat";src.write_bytes(base)
for name,names in [("missing",["Missing"]),("duplicate-selector",["Double","Double"])]:
 dst=p/(name+".mat");run(["extract-typed",src,dst,*names],2);assert not dst.exists()
# The previous mixed transport has not quietly acquired typed conversion semantics.
typed_mix=p/"typed-mixed.mat";typed_mix.write_bytes(header(e)+matrix(e,CASES[1])[0]+zmember(valid));run(["inspect-mixed",typed_mix],2)
result={"positive_files":len(summary),"classes":11,"records_each":len(CASES),"negative_cases":len(errors)+2,"positive":summary,"scope":"synthetic bitwise typed file-to-file, no native conversion"}
(out/"RESULT.json").write_text(json.dumps(result,indent=2)+"\n");print(json.dumps(result))
