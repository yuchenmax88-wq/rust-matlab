"""Independent Python struct/zlib synthesized mixed Level5 carriers (not MATLAB files)."""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import zlib

assert len(sys.argv) == 3, "usage: synthetic_mixed.py CLI NEW_OUT"
cli, out = (Path(x).resolve() for x in sys.argv[1:])
out.mkdir(exist_ok=False)
sha = lambda b: hashlib.sha256(b).hexdigest()
S = 0x8000000000000000
T = 1
M = 0x7fefffffffffffff
P = 0x3ff0000000000000
N = 0xc000000000000000

def head(e):
    text = b"MATLAB 5.0 MAT-file, independent synthetic mixed transport"
    return text.ljust(116, b" ") + bytes(8) + struct.pack(e+"H", 0x100) + (b"IM" if e=="<" else b"MI")

def tag(e, kind, data):
    return struct.pack(e+"II",kind,len(data)) + data + bytes((-len(data))%8)

def matrix(e,name,r,c,real,imag=None,flag=6):
    assert len(real)==r*c and (imag is None or len(imag)==r*c)
    def plane(a):
        return struct.pack(e+str(r*c)+"Q",*(a[i*c+j] for j in range(c) for i in range(r)))
    data=tag(e,6,struct.pack(e+"II",flag | (0x800 if imag is not None else 0),0))
    data+=tag(e,5,struct.pack(e+"II",r,c))+tag(e,1,name.encode("ascii"))+tag(e,9,plane(real))
    if imag is not None:data+=tag(e,9,plane(imag))
    return tag(e,14,data)

def packed(e,clear,transform=lambda b:b):
    body=transform(zlib.compress(clear))
    return struct.pack(e+"II",15,len(body))+body

def run(args,expected):
    q=subprocess.run([cli,*map(str,args)],capture_output=True,timeout=30)
    assert q.returncode==expected and not q.stderr,(args,q.returncode,q.stdout,q.stderr)
    data=json.loads(q.stdout)
    assert data["status"]==("ok" if expected==0 else "error")
    return data,q.stdout

def bits(text):
    return tuple(struct.unpack(">Q",struct.pack(">d",float(x)))[0] for x in text.split(","))

def workspace(path):
    lines=path.read_text().splitlines()
    assert lines[0] in ("ruat-workspace 1","ruat-workspace 2")
    v={}
    for line in lines[1:]:
        kind,name,r,c,*planes=line.split("\t")
        assert kind in ("var","complex")
        v[name]=(int(r),int(c),bits(planes[0]),bits(planes[1]) if kind=="complex" else None)
    return v

EXPECTED={"A":(2,3,(S,T,M,0,S|T,S|M),None),"B":(2,2,(P,N,S,0),(M,S|M,T,S|T)),"C":(1,2,(M,S),None)}
summary={}
for e in ("<",">"):
    mats={name:matrix(e,name,*val) for name,val in EXPECTED.items()}
    for name,order in [("direct-first",[("A",False),("B",True),("C",False)]),("compressed-first",[("B",True),("A",False),("C",True)])]:
        p=out/(("le" if e=="<" else "be")+"-"+name);p.mkdir()
        wires=[packed(e,mats[v]) if zipped else mats[v] for v,zipped in order]
        raw=head(e)+b"".join(wires);clear=head(e)+b"".join(mats[v] for v,_ in order)
        src=p/"mixed.mat";src.write_bytes(raw)
        j,report=run(["inspect-mixed",src],0);(p/"inspect.json").write_bytes(report)
        assert j["schema"]=="ruat-mat7-mixed-experimental/1" and j["source_sha256"]==sha(raw) and j["clear_sha256"]==sha(clear)
        assert j["source_bytes"]==len(raw) and j["clear_bytes"]==len(clear) and j["clear_bytes"]<=j["clear_capacity"]<=2*1024*1024
        assert j["source_execution"] is False and j["identity_authenticated"] is False
        assert j["endian"]==("little" if e=="<" else "big")
        assert j["direct_members"]==sum(not z for _,z in order) and j["compressed_members"]==sum(z for _,z in order)
        assert j["direct_bytes"]==sum(len(mats[v]) for v,z in order if not z)
        assert j["components"]==16
        wi=ci=128
        for (v,z),wire,member in zip(order,wires,j["members"],strict=True):
            assert member["kind"]==("miCOMPRESSED" if z else "miMATRIX")
            assert (member["wire_offset"],member["wire_bytes"],member["wire_sha256"])==(wi,len(wire),sha(wire))
            assert (member["clear_offset"],member["clear_bytes"],member["clear_sha256"])==(ci,len(mats[v]),sha(mats[v]))
            assert member["packed_offset"]==(wi+8 if z else None) and member["packed_bytes"]==(len(wire)-8 if z else None)
            assert (member["calls"]>0 and member["work"]>0) if z else (member["calls"]==member["work"]==0)
            wi+=len(wire);ci+=len(mats[v])
        assert wi==len(raw) and ci==len(clear)
        l=j["ledger"]
        assert l["accepted_members"]==l["attempts"]==j["compressed_members"]
        assert l["packed_bytes"]==l["consumed_bytes"]==sum(len(w)-8 for w,(_,z) in zip(wires,order) if z)
        assert l["decoded_bytes"]==l["produced_bytes"]==sum(len(mats[v]) for v,z in order if z)
        assert j["total_prepaid_work"]==j["adapter_prepaid_work"]+l["work"]<=48*1024*1024
        allfile=p/"all.ruws"; subset=p/"selected.ruws"
        both,allreport=run(["import-mixed",src,allfile],0);(p/"all-report.json").write_bytes(allreport)
        one,onereport=run(["import-mixed",src,subset,"B"],0);(p/"selected-report.json").write_bytes(onereport)
        assert workspace(allfile)==EXPECTED and workspace(subset)=={"B":EXPECTED["B"]}
        assert one["selected"]==["B"] and set(one["excluded"])=={"A","C"}
        h=sha(allfile.read_bytes());run(["import-mixed",src,allfile],2);assert sha(allfile.read_bytes())==h
        run(["inspect",src],2);assert raw==src.read_bytes()
        summary[p.name]={"source_sha256":sha(raw),"clear_sha256":sha(clear),"workspace_sha256":h,"members":len(order),"components":j["components"]}
# Late failures cannot be hidden by selecting an earlier variable.
e="<"; A=matrix(e,"A",*EXPECTED["A"]);B=matrix(e,"B",*EXPECTED["B"])
base=head(e)+A+packed(e,B)
badclass=matrix(e,"Z",1,1,(P,),None,flag=5)
cases={
 "duplicate":base+packed(e,A),
 "late-direct-badclass":base+badclass,
 "late-packed-badclass":base+packed(e,badclass),
 "nested-compressed":base+packed(e,packed(e,A)),
 "packed-two-matrices":base+packed(e,A+B),
 "bad-zlib-suffix":head(e)+A+packed(e,B,lambda b:b+b"X"),
 "checksum":head(e)+A+packed(e,B,lambda b:b[:-1]+bytes([b[-1]^1])),
 "compressed-padding":head(e)+packed(e,B)+bytes(1)+A,
 "truncated-direct":base+A[:-1],
 "unknown-top":base+tag(e,8,b"xxxx"),
 "nonzero-padding":base+struct.pack("<II",14,1)+b"\0"+b"\1"+bytes(6),
 "all-direct":head(e)+A+B,
 "all-compressed":head(e)+packed(e,A)+packed(e,B),
 "excess-count":base+A*127,
 "trailing-byte":base+b"X",
}
p=out/"refusals";p.mkdir()
for name,raw in cases.items():
    src=p/(name+".mat");dst=p/(name+".ruws");src.write_bytes(raw)
    r,report=run(["import-mixed",src,dst,"A"],2);assert r["schema"]=="ruat-mat7-mixed-experimental/1" and not dst.exists() and src.read_bytes()==raw
    (p/(name+".json")).write_bytes(report)
result={"positive_cases":len(summary),"negative_cases":len(cases),"positive":summary,"scope":"Python struct/zlib synthetic exact binary64 mixed transport; not MATLAB-generated"}
(out/"RESULT.json").write_text(json.dumps(result,indent=2)+"\n")
print(json.dumps(result),flush=True)
