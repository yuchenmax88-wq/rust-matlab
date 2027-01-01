#!/usr/bin/env python3
"""N6a7b independent schema8 release CLI scorer; no product imports or synthetic proof."""
import argparse, hashlib, json, math, re, struct, subprocess
from fractions import Fraction as Q
from pathlib import Path
HERE=Path(__file__).resolve().parent
HEADER="schema kind scope format nodes devices unknowns diode_devices source_owner_ids structure_owner_ids branch_kind_owner_id schedule_owner_ids program_count initial_program_index initial_drive_owner_ids schedule_count event_rows initial_time_bits observe_start observe_count linear_policy"
BEGIN="schema kind ordinal role committed method time_bits time h_bits lineage predecessor older_lineage step_index x_owner_id program_schema drive_owner_ids schedule_selection roster_selection observe_start observe_count sample lower_knot_index upper_knot_index disposition nonlinear physical_authorized physical"
PROOF="schema kind ordinal gauge canonical terminal_factor directions"
CHUNK="schema kind ordinal first_index count values"
STATE_END="schema kind ordinal observe_count"
PREFIX="schema kind attempted_ordinal gauge canonical terminal_factor directions"
ACTIVE="schema kind attempted_ordinal lane active_direction cause"
BASEFAIL="schema kind attempted_ordinal current_step_index class cause code lower_stage schedule_selection roster_selection lookup_active_work schedule_error"
END="schema kind scope outcome complete exhausted terminal_confirmed last_step_index accepted_prefix emitted_prefix committed_event_prefix emitted_event_prefix attempted_pulls failure_emitted response_before_end flushed_before_end work_spent payload_before_end peak_resident_bytes time_bits lte verified_external"
SCOPE="timed-plan-general-discrete"
LABEL=["initial","be","bdf2","event"]
def keys(d,w): assert list(d)==w.split(),(list(d),w)
def uint(v,maxv=(1<<128)-1): assert type(v) is int and 0<=v<=maxv;return v
def owner(v): assert isinstance(v,list) and len(v)==2;uint(v[0],(1<<32)-1);uint(v[1],(1<<64)-1);return tuple(v)
def hexword(s): assert isinstance(s,str) and re.fullmatch("[0-9a-f]{16}",s);return int(s,16)
def fbits(v): return struct.unpack(">Q",struct.pack(">d",v))[0]
def fval(s): return struct.unpack(">d",struct.pack(">Q",hexword(s)))[0]
def unique(p):
 d={}
 for k,v in p:
  assert k not in d,k
  d[k]=v
 return d
def work(w,auth):
 keys(w,"prepaid authorized unused actions refills barriers");assert w["authorized"]==auth and w["prepaid"]==auth+w["unused"]
def money(p,a): assert math.isfinite(p) and p==float(a),(p,a)
def ratio(v):
 assert len(v)==5; row,n,d,ne,de=v
 uint(row,(1<<64)-1)
 for m,e in [(n,ne),(d,de)]:
  assert type(e) is int and -(1<<31)<=e<(1<<31)
  assert (m==0 and e==0) or (type(m) is int and 1<<52<=m<1<<53)
 if n==0:return Q(0)
 assert d>0
 # Finite binary64 source exponent bounds, reject pathological huge exponents.
 assert abs(ne-de)<10000
 return Q(n,d)*Q(2)**(ne-de)
def audit(a,want):
 if a["kind"]=="rounded":
  keys(a,"kind row ratio_bits");assert want=="rounded_componentwise"
  x=fval(a["ratio_bits"]);assert math.isfinite(x) and x>=0;return Q(x),Q(x)
 keys(a,"kind lower upper");assert a["kind"]=="exact" and want=="exact_componentwise"
 lo,hi=map(ratio,(a["lower"],a["upper"]));assert lo<=hi;return lo,hi
def canonical(c,n,z):
 keys(c,"nnz prepaid ptr_owner row_owner value_owner")
 assert c["nnz"]==z and c["prepaid"]==2*(n+1)+n+4*z
 ids=[owner(c[k]) for k in ("ptr_owner","row_owner","value_owner")];assert len(set(ids))==3;return ids
def factor(f,c,n,z,fill,pol):
 keys(f,"source_nnz source_owners profile scaling fill_slots placements fill_insertions pivots rank rank_pivots factor_owner_ids factor_capacity_bytes prepaid authorized")
 assert f["source_nnz"]==z
 src=canonical(c,n,z)
 assert [owner(x) for x in f["source_owners"]]==src
 assert all(f[k]==pol[k] for k in ("profile","scaling","fill_slots"))
 assert f["placements"]==z+fill and f["fill_insertions"]==fill
 assert f["placements"]<=pol["fill_slots"] and f["pivots"]==f["rank_pivots"]==n
 assert f["rank"]==("proven_non_singular" if pol["profile"]=="certified_pivots" else "numerical_only")
 ids=[owner(x) for x in f["factor_owner_ids"]]
 assert len(ids)==2 and len(set(ids+src))==5
 assert len(f["factor_capacity_bytes"])==2 and all(type(x) is int and x>0 for x in f["factor_capacity_bytes"])
 assert f["prepaid"]>=f["authorized"]>0
 return ids
def gauge(g,opened,floating=False):
 if floating:
  keys(g,"outcome node component_root ground_root open_devices authorized");assert g["outcome"]=="floating" and g["node"]!=g["ground_root"]
 else: keys(g,"outcome ground_root open_devices authorized");assert g["outcome"]=="referenced"
 assert g["open_devices"]==opened and g["authorized"]>0
def directions(d,b,c,n,z,fill,policy,correct):
 keys(d,"factor_prepaid solve_prepaid solver_prepaid last_completed")
 assert d["factor_prepaid"]+d["solve_prepaid"]==d["solver_prepaid"]
 assert b["nonlinear"]["directions_completed"]==int(correct)
 if not correct:
  assert d["last_completed"] is None and d["solver_prepaid"]==0
  assert b["disposition"]=="repinned-adequate";return
 assert b["disposition"]=="moved-corrected"
 l=d["last_completed"];keys(l,"input_x_owner canonical rhs_owner factor solve original_audit")
 assert owner(l["input_x_owner"])!=owner(b["x_owner_id"])
 assert l["canonical"]["value_owner"]!=c["value_owner"]
 fids=factor(l["factor"],l["canonical"],n,z,fill,policy["correction"])
 s=l["solve"];keys(s,"rhs_owner output_owner output_capacity_bytes audit prepaid authorized")
 assert s["rhs_owner"]==l["rhs_owner"]
 assert owner(s["output_owner"]) not in [owner(b["x_owner_id"]),owner(s["rhs_owner"]),*fids,*canonical(l["canonical"],n,z)]
 assert s["output_capacity_bytes"]>=8*n and s["prepaid"]>=s["authorized"]>0
 lo,hi=audit(s["audit"],policy["solve"]["audit"])
 assert lo==hi==0,(lo,hi) # all success fixtures deliberately exact dyadic
 a=l["original_audit"];keys(a,"checked_rows prepaid authorized")
 assert a["checked_rows"]==n and a["prepaid"]>=a["authorized"]>0
 assert d["factor_prepaid"]==l["factor"]["prepaid"] and d["solve_prepaid"]==s["prepaid"]
def model(case):
 if case=="coupled":
  return 2,8,3,[0,1,1,2,2,3,4],[0,1,3,1,3,1,2],[0,0,1,1,2,2,2],[0,0,0,2,3,3,3],None
 if case=="scale":
  return 100000,449999,2,[0,1,1,2],[0,1,3,1],[0,0,1,1],[0,0,0,2],None
 if case=="event_fill_control":
  return 4,17,2,[0,1,1,2],[0,1,3,1],[0,0,1,1],[0,0,1,2],None
 if case=="unproven":
  return 2,6,2,[0,1,1],[0,1,3],[0,0,1],[0,0,0],None
 if case in ("exact_solve_refusal","exterior"):
  return 1,2,1,[0],[0],[0],[0],1
 if case=="floating":return 1,1,3,[0,1],[0,1],[0,0],[0,0],2
 if case=="singular":return 1,3,2,[0,1],[0,1],[0,0],[0,0],2
 if case=="uncertified":return 2,5,2,[0,1],[0,1],[0,0],[0,0],2
 if case=="event_fill":return 4,17,2,[0,1],[0,1],[0,0],[0,0],2
 raise ValueError(case)
def score(wire,case,start,count,pol,deck_size):
 n,dev,pc,times,tags,progs,xs,failed=model(case)
 z,fill=({"coupled":(4,0),"scale":(249999,49999),"event_fill":(9,1),"event_fill_control":(9,1),"unproven":(4,0),"uncertified":(4,0)}.get(case,(1,0)))
 digest=hashlib.sha256();total=frames=obs=events=0
 with wire.open("rb") as f:
  def read():
   nonlocal total,frames
   raw=f.readline();assert raw.endswith(b"\n") and len(raw)<=4096,raw[:100]
   assert raw.isascii();digest.update(raw);total+=len(raw);frames+=1
   q=json.loads(raw,object_pairs_hook=unique,parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
   assert q["schema"]==8;return q
  h=read();keys(h,HEADER);assert h["kind"]=="header" and h["scope"]==SCOPE and h["format"]=="NVMNATEXT6"
  assert (h["nodes"],h["devices"],h["unknowns"],h["program_count"])==(n,dev,n,pc)
  assert h["observe_start"]==start and h["observe_count"]==count and h["initial_program_index"]==0
  assert h["diode_devices"]==0 and h["linear_policy"]==pol
  keys(h["linear_policy"],"backend correction solve terminal")
  keys(h["linear_policy"]["correction"],"profile scaling fill_slots");keys(h["linear_policy"]["solve"],"audit relative_tolerance_bits");keys(h["linear_policy"]["terminal"],"profile scaling fill_slots")
  schedule_len=({"floating":6,"singular":3,"uncertified":3,"event_fill":4,"exact_solve_refusal":2,"exterior":2}.get(case,len(times)))
  assert h["schedule_count"]==schedule_len
  seen={};prev=None
  for k,(t,tag,p,x) in enumerate(zip(times,tags,progs,xs)):
   b=read();keys(b,BEGIN)
   assert b["kind"]=="state_begin" and b["ordinal"]==b["step_index"]==k and b["committed"] is True
   assert b["role"]==b["method"]==LABEL[tag] and b["program_schema"]==3
   assert hexword(b["time_bits"])==fbits(t)==fbits(b["time"])
   assert b["lineage"]==k+1 and b["predecessor"]==(None if k==0 else k)
   assert b["older_lineage"]==(k-1 if tag==2 else None)
   assert b["h_bits"] is None if tag in (0,3) else hexword(b["h_bits"])==fbits(1.)
   dr=b["drive_owner_ids"];assert len(dr)==3 and len({owner(v) for v in dr})==3
   if p in seen:assert dr==seen[p]
   else:assert dr not in seen.values();seen[p]=dr
   if k:assert (dr!=prev)==(tag==3)
   else:assert dr==h["initial_drive_owner_ids"]
   prev=dr;owner(b["x_owner_id"])
   sc=b["schedule_selection"];assert (sc["ordinal"],sc["method_tag"],hexword(sc["target_time_bits"]))==(k,tag,fbits(t));work(sc["work"],16)
   ro=b["roster_selection"]
   if tag==3:
    assert ro["row_index"]==events and ro["schedule_ordinal"]==k and ro["right_drive_owner_ids"]==dr
    work(ro["work"],128 if k==2 and case=="coupled" else 64);events+=1
   else:assert ro is None
   if k==2 and case in ("coupled","scale","event_fill_control"):assert b["sample"]=="interpolated"
   assert b["observe_start"]==start and b["observe_count"]==count
   proof=read();keys(proof,PROOF);assert proof["kind"]=="linear_proof" and proof["ordinal"]==k
   opened=n if p>0 and case in ("coupled","scale","event_fill_control","unproven") else 0
   gauge(proof["gauge"],opened)
   canonical(proof["canonical"],n,z)
   factor(proof["terminal_factor"],proof["canonical"],n,z,fill,pol["terminal"])
   correct=k in ((3,4) if case=="coupled" else (3,) if case=="scale" else (2,3) if case=="event_fill_control" else ())
   directions(proof["directions"],b,proof["canonical"],n,z,fill,pol,correct)
   physical=b["physical"]
   if case in ("coupled","scale","event_fill_control"):
    money(physical["resistor_absorbed_w"],n*x*x);money(physical["source_delivered_w"],n*x*x)
   i=start
   while i<start+count:
    o=read();keys(o,CHUNK);assert o["kind"]=="observations" and o["ordinal"]==k and o["first_index"]==i
    m=min(32,start+count-i);assert o["count"]==m==len(o["values"])
    for v in o["values"]:
     keys(v,"index unit bits value")
     assert v["index"]==i and v["unit"]=="V" and hexword(v["bits"])==fbits(v["value"])
     assert v["value"]==x
     i+=1;obs+=1
   e=read();keys(e,STATE_END);assert e["kind"]=="state_end" and e["ordinal"]==k and e["observe_count"]==count
  if failed is not None:
   a=read();keys(a,PREFIX);assert a["kind"]=="linear_failure_prefix" and a["attempted_ordinal"]==failed
   b=read();keys(b,ACTIVE);assert b["kind"]=="linear_failure_active" and b["attempted_ordinal"]==failed
   assert a["terminal_factor"] is None
   if case!="exterior":assert a["directions"] is not None
   if case=="floating":
    gauge(a["gauge"],1,True);assert a["canonical"] is None
    assert b["lane"]=="diagnostic" and b["cause"]=={"kind":"floating"} and b["active_direction"] is None
   elif case=="exterior":
    assert b["lane"]=="lower" and b["active_direction"] is None and b["cause"] is None
    assert a["gauge"] is None and a["canonical"] is None
   elif case in ("singular","uncertified"):
    gauge(a["gauge"],1);canonical(a["canonical"],n,0 if case=="singular" else 4)
    assert b["lane"]=="diagnostic" and b["active_direction"] is None and b["cause"]["kind"]=="factor"
    er=b["cause"]["error"];assert er["operation"]=="factor" and er["stage"]=="PivotScan"
    assert er["cause"]["kind"]=="numeric" and er["cause"]["code"]==("SingularZeroColumn" if case=="singular" else "UnprovenPivot")
    assert er["site"]["column"]==(0 if case=="singular" else 1)
   else:
    assert b["lane"]=="direction";act=b["active_direction"];keys(act,"input_x_owner canonical rhs_owner factor solve original_audit")
    owner(act["input_x_owner"]);owner(act["rhs_owner"]);canonical(act["canonical"],n,z)
    assert act["solve"] is None and act["original_audit"] is None
    er=b["cause"]["error"]
    if case=="event_fill":
     assert act["factor"] is None and b["cause"]["kind"]=="factor"
     assert er["cause"]["kind"]=="input" and er["cause"]["code"]=="FillLimit"
     assert er["cause"]["need"]==10 and er["cause"]["cap"]==9
    else:
     factor(act["factor"],act["canonical"],1,1,0,pol["correction"])
     assert b["cause"]["kind"]=="solve" and er["operation"]=="solve" and er["stage"]=="AuditRows"
     assert er["cause"]["kind"]=="residual" and hexword(er["cause"]["tolerance_bits"])==0
     lo,hi=audit(er["cause"]["evidence"],"exact_componentwise")
     exact=Q(1,(1<<55)-1);assert 0<lo<=exact<=hi
   e=read();keys(e,BASEFAIL);assert e["kind"]=="failure" and e["attempted_ordinal"]==failed and e["current_step_index"]==failed-1
   if case!="exterior":assert e["cause"]==("general_diagnostic" if case in ("floating","singular","uncertified") else "general_direction")
   if case not in ("exact_solve_refusal","exterior"):assert e["roster_selection"]["schedule_ordinal"]==2
  before=total;end=read();keys(end,END)
  assert end["kind"]=="end" and end["scope"]==SCOPE
  assert end["accepted_prefix"]==end["emitted_prefix"]==len(times)
  assert end["committed_event_prefix"]==end["emitted_event_prefix"]==events
  assert end["last_step_index"]==len(times)-1 and hexword(end["time_bits"])==fbits(times[-1])
  assert end["response_before_end"]==end["flushed_before_end"]==before
  assert end["payload_before_end"]==deck_size+before
  assert end["failure_emitted"]==(failed is not None)
  assert end["complete"]==end["exhausted"]==end["terminal_confirmed"]==(failed is None)
  assert end["outcome"]==("complete" if failed is None else "error") and end["lte"] is False and end["verified_external"] is False
  assert not f.read(1)
 expected_frames=2+len(times)*(3+(count+31)//32)+(3 if failed is not None else 0)
 assert frames==expected_frames and obs==len(times)*count
 return dict(case=case,start=start,count=count,states=len(times),events=events,frames=frames,observations=obs,bytes=total,sha256=digest.hexdigest(),linear_policy=pol)
def policy(c,t,profile="ordinary-f64",scaling="none",audit_kind="exact-componentwise",tol="0"):
 def label(s):return s.replace("-","_")
 return dict(backend="native_row_pivot_v1",correction=dict(profile=label(profile),scaling=label(scaling),fill_slots=c),solve=dict(audit=label(audit_kind),relative_tolerance_bits=f"{fbits(float(tol)):016x}"),terminal=dict(profile="certified_pivots",scaling=label(scaling),fill_slots=t))
def resource(deck):
 return ["--resident-bytes",str(768<<20),"--work-credits","1000000000000","--payload-bytes",str(256<<20),"--metadata-bytes","8000000","--owner-slots","512","--pin-slots","512","--reservation-slots","512","--input-bytes",str(deck.stat().st_size),"--response-bytes",str(128<<20)]
def linear(c,t,profile="ordinary-f64",scaling="none",audit_kind="exact-componentwise",tol="0"):
 return ["--correction-profile",profile,"--correction-scaling",scaling,"--correction-fill-slots",str(c),"--solve-audit",audit_kind,"--solve-relative-tolerance",tol,"--terminal-scaling",scaling,"--terminal-fill-slots",str(t)]
def invoke(binary,out,name,deck,sel,opts,expected):
 cmd=[binary,"native-physics-general-timed-plan",str(deck),*sel,*resource(deck),*opts]
 raw=out/(name+".ndjson");err=out/(name+".stderr")
 with raw.open("wb") as a,err.open("wb") as b:status=subprocess.run(cmd,stdout=a,stderr=b,check=False).returncode
 (out/(name+".status")).write_text(f"{status}\n")
 assert status==expected,(name,status,err.read_text()[-3000:])
 if expected==0:assert not err.stat().st_size
 else:assert err.stat().st_size and all(len(line)<=4096 for line in err.read_bytes().splitlines())
 return raw
def old_replay(binary,out,source):
 d=source/"validation/native-text-open-timed-plan-observation-v"
 expected={line.split()[1]:line.split()[0] for line in (d/"ACTUAL-RAW-SHA256SUMS").read_text().splitlines()}
 for name,mode,count in [("old_long","native-physics-timed-plan",None),("fixed_two_v","native-physics-open-timed-plan",2),("pure_g","native-physics-open-timed-plan",1),("unproven","native-physics-open-timed-plan",2)]:
  deck=d/"fixtures"/(name+".txt")
  if count is None:
   flags=["--resident-bytes","134217728","--work-credits","1000000000","--payload-bytes","33554432","--metadata-bytes","8000000","--owner-slots","128","--pin-slots","256","--reservation-slots","64","--input-bytes","65536","--response-bytes","16777216"]
   key=name
  else:
   flags=["--resident-bytes",str(256<<20),"--work-credits","1000000000000","--payload-bytes",str(256<<20),"--metadata-bytes","1000000","--owner-slots","512","--pin-slots","512","--reservation-slots","512","--input-bytes",str(deck.stat().st_size),"--response-bytes",str(128<<20)]
   key=f"{name}-0-{count}"
  p=subprocess.run([binary,mode,str(deck),"--observe-all",*flags],capture_output=True,check=False)
  assert p.returncode==(2 if name=="unproven" else 0)
  for ext,data in [("ndjson",p.stdout),("stderr",p.stderr)]:
   assert hashlib.sha256(data).hexdigest()==expected[key+"."+ext],(key,ext)
   (out/("legacy-"+key+"."+ext)).write_bytes(data)
  q=subprocess.run([binary,mode,str(deck),"--observe-all",*flags,*linear(4,4)],capture_output=True,check=False)
  assert q.returncode==2 and not q.stdout
 print(json.dumps({"legacy_schema6_and7":"byte-exact","legacy_reject_new_flags":True}),flush=True)
def main():
 ap=argparse.ArgumentParser();ap.add_argument("binary");ap.add_argument("out",type=Path);ap.add_argument("--scale",action="store_true");ap.add_argument("--source",type=Path,default=HERE.parent.parent);a=ap.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 v=a.source/"validation/native-text-general-timed-plan-v/fixtures";own=HERE/"fixtures"
 old_replay(a.binary,a.out,a.source)
 def run(case,deck,c,t,selection=None,profile="ordinary-f64",scaling="none",audit_kind="exact-componentwise",tol="0",suffix=""):
  n,*_=model(case);start,count=selection or (0,n);sel=["--observe-all"] if selection is None else ["--observe-range",f"{start}:{count}"]
  raw=invoke(a.binary,a.out,f"{case}-{start}-{count}{suffix}",deck,sel,linear(c,t,profile,scaling,audit_kind,tol),2 if model(case)[-1] is not None else 0)
  print(json.dumps(score(raw,case,start,count,policy(c,t,profile,scaling,audit_kind,tol),deck.stat().st_size)),flush=True)
 for profile in ("ordinary-f64","certified-pivots"):
  for scaling in ("none","exact-power-of-two-rows"):
   for audit_kind in ("exact-componentwise","rounded-componentwise"):
    run("coupled",v/"coupled.txt",4,4,profile=profile,scaling=scaling,audit_kind=audit_kind,suffix=f"-{profile}-{scaling}-{audit_kind}")
 run("coupled",v/"coupled.txt",4,4,(1,1),tol="-0",suffix="-signed-zero-policy")
 for case,c,t in [("floating",1,1),("singular",1,1),("uncertified",4,4),("event_fill",9,10),("exact_solve_refusal",1,1),("exterior",1,1),("unproven",4,4),("event_fill_control",10,10)]:
  deck=own/("event_fill.txt" if case=="event_fill_control" else case+".txt");run(case,deck,c,t)
 for name,deck,sel,opts in [("terminal_fill",v/"fill4.txt",["--observe-all"],linear(10,9)),("marker5",v/"marker5.txt",["--observe-all"],linear(4,4)),("missing_end",v/"missing_end.txt",["--observe-all"],linear(4,4)),("out_of_range",v/"coupled.txt",["--observe-range","2:1"],linear(4,4)),("missing_policy",v/"coupled.txt",["--observe-all"],linear(4,4)[:-2]),("duplicate_policy",v/"coupled.txt",["--observe-all"],linear(4,4)+["--terminal-fill-slots","4"]),("signed_fill",v/"coupled.txt",["--observe-all"],linear("+4",4)),("underflow_tolerance",v/"coupled.txt",["--observe-all"],linear(4,4,tol="1e-9999"))]:
  assert not invoke(a.binary,a.out,name,deck,sel,opts,2).stat().st_size
 if a.scale:
  scale=v/"scale_100k.txt"
  assert scale.stat().st_size==20573709 and hashlib.sha256(scale.read_bytes()).hexdigest()=="ef72982622ffd3dbbd69f1af37dac1092eea551fa521a5e4bfbbf56cb39dadf0"
  for sel in (None,(31,65),(99999,1)):run("scale",scale,299998,299998,sel)
if __name__=="__main__":main()
