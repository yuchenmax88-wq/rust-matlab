#!/usr/bin/env python3
"""Source-free C1 reference: explicit cases and algebraic counts, not an interpreter."""
import json,struct,hashlib
from fractions import Fraction
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from metadata import quote,context
P=Path(__file__).resolve().parent
C=[]
def bits(v):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(v)))[0]
def scalar(v,shape=None):return dict(shape=[1,1] if shape is None else shape,values=[bits(v)])
def vec(v):return dict(shape=[len(v),1],values=list(map(bits,v)))
def ctl(ie=0,it=0,iff=0,re=0,ri=0,reads=0,bound=0,rb=0,ob=0):
 return dict(if_entries=ie,if_true=it,if_false=iff,repeat_entries=re,repeat_iterations_started=ri,repeat_iterations_completed=ri,scalar_reads=reads,work_credits=ie+re+ri+reads,work_bound_credits=bound,resident_bound_bytes=rb,owner_bound_slots=ob)
def ok(label,source,inputs,expected,control,kernels,alloc,work,cap=None,result='Y',stream=False,recipe=None):
 C.append(dict(label=label,source=source,inputs=inputs,expected=expected,control=control,kernels=kernels,alloc=alloc,work=work,cap=cap,result=result,stream=stream,recipe=recipe))
def bad(label,source,inputs,code,stage='compile',kernels=0,span=None,raw=None,cap=None,result='Y'):
 e=dict(code=code,stage=stage,kernels_started=kernels)
 if span is not None:e.update(start=span[0],end=span[1])
 if raw is not None:e.update(element_index=0,raw_bits=bits(raw))
 if code=='R_CONTROL_COUNT':e.update(case=0,input_offset=None)
 C.append(dict(label=label,source=source,inputs=inputs,error=e,cap=cap,result=result))
A=vec([2,-4,8]);L='if lt(P,0);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end'
# Import four words 12 + control 2 + one scale12 + output3. Peak base32+24.
for label,v,shape,truth in [('negative',-1,None,True),('positive',1,None,False),('signed_zero',-0.0,None,False),('rank0',-2,[],True)]:
 ok('if_'+label,L,dict(A=A,P=scalar(v,shape)),vec([4,-8,16]if truth else[-6,12,-24]),ctl(1,int(truth),int(not truth),reads=1,bound=29,rb=56,ob=3),1,3,29)
L2='if lt(-1,0);Y=A;else;Y=scale_f64(A,2);end'
# Literal comparison pays dispatch only; alternate arm sets nominal work/peak.
ok('if_literals',L2,dict(A=A),A,ctl(1,1,0,bound=25,rb=48,ob=2),0,1,13)
L3='if lt(P,P);Y=scale_f64(A,2);else;Y=A;end'
ok('if_same_name_two_reads',L3,dict(A=A,P=scalar(1)),A,ctl(1,0,1,reads=2,bound=30,rb=56,ob=3),0,2,18)
L4='if lt(P,0);Y=A;else;Y=scale_f64(A,2);end'
ok('cold_overflow',L4,dict(A=scalar(1e308),P=scalar(-1)),scalar(1e308),ctl(1,1,0,reads=1,bound=13,rb=24,ob=3),0,2,9)
loop='Y=A;repeat(N,8);Y=scale_f64(Y,2);end'
# Loop abstraction written Y separate from retained root; one generation retained while new output allocated.
for label,n in [('zero',0),('one',1),('three',3),('max',8),('minus_zero',-0.0)]:
 i=int(n);factor=2**i
 ok('repeat_'+label,loop,dict(A=A,N=scalar(n)),vec([2*factor,-4*factor,8*factor]),ctl(re=1,ri=i,reads=1,bound=12+2+8*13+3,rb=80,ob=4),i,2+i,12+2+i*13+3)
for label,n in [('negative',-1),('fraction',0.5),('over_max',9),('u64_exclusive',2**64)]:
 bad('count_'+label,loop,dict(A=A,N=scalar(n)),'R_CONTROL_COUNT','execute',span=(11,12),raw=n)
# Exact MAX 2^53+1 is representable metadata, count 2^53+2 rejected (body alias no kernels; work cap deliberately huge).
huge='Y=A;repeat(N,9007199254740993);Y=A;end'
bad('count_exact_u64_not_f64_max',huge,dict(A=scalar(1),N=scalar(9007199254740994)),'R_CONTROL_COUNT','execute',span=(11,12),raw=9007199254740994,cap=[64,10**18,64])
zero='Y=A;repeat(N,0);Y=scale_f64(Y,2);end'
ok('zero_max_valid',zero,dict(A=A,N=scalar(-0.0)),A,ctl(re=1,reads=1,bound=17,rb=32,ob=2),0,2,17)
bad('zero_max_positive',zero,dict(A=A,N=scalar(1)),'R_CONTROL_COUNT','execute',span=(11,12),raw=1)
# High iteration recurrence exact dyadic toggling. Two inputs, base16; closure carry +8, output+8. Actual first peak24, later32.
large_loop='Y=A;repeat(N,10001);Y=scale_f64(Y,-1);end'
ok('real_10001_iterations',large_loop,dict(A=scalar(3),N=scalar(10001)),scalar(-3),ctl(re=1,ri=10001,reads=1,bound=6+2+10001*5+1,rb=32,ob=4),10001,10003,6+2+10001*5+1)
# Nested inner if and repeat. Three scalar root owners, Y closure class; one output generation.
nested='Y=A;repeat(N,3);if lt(P,0);Y=scale_f64(Y,-1);else;Y=scale_f64(Y,2);end;end'
ok('repeat_if_nested',nested,dict(A=scalar(3),N=scalar(3),P=scalar(-1)),scalar(-3),ctl(3,3,0,1,3,4,9+2+3*(1+2+4)+1,40,5),3,6,9+2+3*7+1)
inner='Y=A;if lt(P,0);repeat(N,3);Y=scale_f64(Y,2);end;else;Y=A;end'
ok('if_repeat_nested',inner,dict(A=scalar(1),N=scalar(3),P=scalar(-1)),scalar(8),ctl(1,1,0,1,3,2,9+2+2+3*5+1,40,5),3,6,29)
# Negative zero scalar shape and explicit scalar rank distinction.
bad('rank1_predicate',L,dict(A=A,P=scalar(-1,[1])),'R_CONTROL_SCALAR',span=(6,7))
bad('rank3_repeat_count',loop,dict(A=A,N=scalar(1,[1,1,1])),'R_CONTROL_SCALAR',span=(11,12))
for token in ['1.5','1e1','18446744073709551616','01']:
 s='Y=A;repeat(N,'+token+');Y=A;end';i=s.index(token,13)
 bad('max_'+token,s,dict(A=A,N=scalar(0)),'R_CONTROL_MAX',span=(i,i+len(token)))
for label,src,code in [('join_names','if lt(0,1);Y=A;else;Z=A;end','R_CONTROL_JOIN_NAMES'),('join_layout','if lt(0,1);Y=A;else;Y=nd_reshape(A,1,3);end','R_CONTROL_JOIN_LAYOUT'),('carry_names','Y=A;repeat(N,0);Z=A;end','R_CONTROL_CARRY_NAMES'),('carry_layout','Y=A;repeat(N,0);Y=nd_reshape(Y,1,3);end','R_CONTROL_CARRY_LAYOUT')]:
 start=src.index('if' if label.startswith('join')else'repeat');bad(label,src,dict(A=A,N=scalar(0)),code,span=(start,len(src)))
for prefix,src,name in [('cold_branch','if lt(0,1);Y=A;else;A=scale_f64(A,2);Y=A;end','A'),('zero_repeat','Y=A;repeat(N,0);A=Y;end','A')]:
 i=src.index(name+'=',src.index('else') if prefix=='cold_branch' else src.index('repeat'));bad('frozen_'+prefix,src,dict(A=A,N=scalar(0)),'R_CONTROL_FROZEN_BINDING',span=(i,i+1))
bad('cold_undefined','if lt(0,1);Y=A;else;Y=UNKNOWN;end',dict(A=A),'R_UNKNOWN_NAME',span=(22,29))
bad('zero_bad_body','Y=A;repeat(N,0);Y=UNKNOWN;end',dict(A=A,N=scalar(0)),'R_UNKNOWN_NAME',span=(18,25))
# Actual late overflow in iteration2 (after first successfully doubles finite 4e307).
s='Y=A;repeat(N,3);Y=scale_f64(Y,2);end';i=s.index('scale_f64')
bad('late_overflow',s,dict(A=scalar(5e307),N=scalar(3)),'R_NATIVE_SCALE_NONFINITE','execute',2,(i,s.index(')',i)+1),float('inf'))
# Fresh >100k data through genuine loop/file; materialized input and output arrays generated separately by runner.
N=100003;s='Y=A;repeat(N,2);Y=scale_f64(Y,-2);end'
ok('large_nonconstant_file',s,dict(N=scalar(2)),None,ctl(re=1,ri=2,reads=1,bound=3*(N+1)+2+2*(1+4*N)+3*N+3,rb=8*(3*N+1),ob=4),2,4,3*(N+1)+2+2*(1+4*N)+3*N+3,stream=True,recipe=N)
# Independent static cap one-short controls, body input poisoned only in test harness after header.
for index,code in [(0,'R_NATIVE_RESIDENT_LIMIT'),(1,'R_NATIVE_WORK_LIMIT')]:
 cap=[80,121,32];cap[index]-=1
 bad('known_preflight_'+str(index),loop,dict(A=A,N=scalar(0)),code,'admission',span=(0,0),cap=cap)
# Structural parser controls, with first offending token/EOF from literal source only.
for label,src,code,tok in [('unmatched_else','else;Y=A;','R_CONTROL_SYNTAX','else'),('unmatched_end','end;Y=A;','R_CONTROL_SYNTAX','end'),('missing_else','if lt(0,1);Y=A;end','R_CONTROL_SYNTAX','end'),('empty_then','if lt(0,1);else;Y=A;end','R_CONTROL_SYNTAX','else'),('empty_repeat','Y=A;repeat(N,0);end','R_CONTROL_SYNTAX','end'),('unsupported_while','while;Y=A;','R_CONTROL_UNSUPPORTED','while')]:
 i=src.index(tok);bad(label,src,dict(A=A,N=scalar(0)),code,span=(i,i+len(tok)))
# Combined static nesting, every body nonempty and no unknown names. 33rd opener exact.
s='Y=A;'+'repeat(N,0);'*33+'Y=A;'+'end;'*33
idx=4+32*len('repeat(N,0);');bad('depth33',s,dict(A=A,N=scalar(0)),'R_CONTROL_DEPTH',span=(idx,idx+6))
# Closed shape invariant but repeated large MAX product overflows u128 work or usize kernels.
s='Y=A;repeat(N,18446744073709551615);repeat(N,18446744073709551615);Y=scale_f64(Y,2);end;end'
bad('nested_max_resource',s,dict(A=scalar(1),N=scalar(0)),'R_CONTROL_RESOURCE')
# Ordinary reserved-prefix local variable and CRLF source digest, no alternate parser.
s='if lt(0,1);\r\nifx=A;Y=scale_f64(ifx,2);\r\nelse;\r\nifx=A;Y=A;\r\nend'
ok('keyword_prefix_crlf',s,dict(A=A),vec([4,-8,16]),ctl(1,1,0,bound=25,rb=48,ob=2),1,2,25)
# Independent metadata quote exact/one-short across final context cap and earliest source quote.
# Existing frozen math/diagnostics above unchanged. Source poison only for explicit cap cases.
meta_source='if lt(-1,0);Y=A;else;Y=scale_f64(A,2);end'
meta=quote(meta_source,1);metactx=context(2);metatotal=meta['program']+metactx
ok('metadata_exact',meta_source,dict(A=A),A,ctl(1,1,0,bound=25,rb=48,ob=2),0,1,13)
C[-1]['metadata_cap']=metatotal
for tag,cap in [('effective_one_short',metatotal-1),('full_quote_one_short',16384+meta['program']-1),('lex_floor_one_short',16384+meta['L']-1)]:
 bad('metadata_'+tag,meta_source,dict(A=A),'R_NATIVE_METADATA_LIMIT','admission',span=(0,0));C[-1]['metadata_cap']=cap;C[-1]['poison']=True
# R3 MAX0: impossible outer repeat still proves nested layout/name/type/metadata, but
# no dynamic work/kernel quote overflow from impossible inner huge loops.
max0_nested='Y=A;repeat(N,0);repeat(N,18446744073709551615);repeat(N,18446744073709551615);Y=scale_f64(Y,2);end;end;end'
ok('max0_impossible_nested_huge',max0_nested,dict(A=A,N=scalar(0)),A,ctl(re=1,reads=1,bound=17,rb=32,ob=2),0,2,17)
s=max0_nested.replace('scale_f64(Y,2)','nd_reshape(Y,1,3)');i=s.rindex('repeat(');j=s.index('end',i)+3
bad('max0_nested_bad_carry',s,dict(A=A,N=scalar(0)),'R_CONTROL_CARRY_LAYOUT',span=(i,j))
# Independent exact quote from source token data, no implementation lex import.
for c in C:
 if 'error'not in c:
  c['program_metadata']=quote(c['source'],len(c['inputs'])+int(bool(c.get('recipe'))))['program']
  c['context_metadata']=context(c['control']['owner_bound_slots'])
P.joinpath('reference.json').write_bytes((json.dumps(C,sort_keys=True,separators=(',',':'))+'\n').encode())
if __name__=='__main__':print(len(C),sum('error'not in x for x in C))
# Persistent session: exact one request atomic, A,N are mutable in persistent mode.
# N changes during body but entry count remains original3; Y and N carried shape unchanged.
S=[]
def pdesc(a,token):return dict(array=a,token=token)
def prec(line,variables,opwork,alloc,precommit,owners,control=None,kernels=0):
 return dict(line=line,variables=variables,opwork=opwork,alloc=alloc,precommit=precommit,owners=owners,control=control,kernels=kernels)
def pb(line,code,stage,kernels,raw=None):
 e=dict(line=line,error=dict(code=code,stage=stage,kernels_started=kernels))
 if raw is not None:e['error'].update(element_index=0,raw_bits=bits(raw))
 return e
# Startup two scalar imports: W6/P16. Initial separate Y alias A. In each loop leaf both scales kept until drop.
# Conservative loop closure written N,Y separate, root A,N retained => peak six distinct scalar owners (48).
s='repeat(N,3);N=scale_f64(N,0);Y=scale_f64(Y,2);end'
S.append(dict(label='capture_count',inputs=dict(A=scalar(2),N=scalar(3)),records=[
 prec('Y=A;',dict(Y=pdesc(scalar(2),'A')),0,0,16,2),
 prec(s,dict(Y=pdesc(scalar(16),'Yfinal')),2+3*(1+8),6,32,4,ctl(re=1,ri=3,reads=1,bound=29,rb=48,ob=6),6),
 prec(':describe N',dict(N=pdesc(scalar(0),'Nfinal')),0,0,24,3),
 prec(':get Y',dict(Y=scalar(16)),1,0,24,3),
 prec(':get N',dict(N=scalar(0)),1,0,24,3),
 dict(line=':budget',budget=dict(committed_bytes=24,live_owners=3,work_spent=37,payload_spent=16,accepted_allocations=8,peak_resident_bytes=48)),
 dict(line=':clear',clear=True),dict(line=':budget',budget=dict(committed_bytes=0,live_owners=0,work_spent=37,payload_spent=16,accepted_allocations=8,peak_resident_bytes=48))]))
# Later overflow rolls back all staged binding changes; first scale is finite, second overflows at 1e308*2.
s='repeat(N,2);Y=scale_f64(Y,2);end'
S.append(dict(label='late_failure_rollback',inputs=dict(A=scalar(5e307),N=scalar(2)),records=[prec('Y=A;',dict(Y=pdesc(scalar(5e307),'A')),0,0,16,2),pb(s,'R_NATIVE_SCALE_NONFINITE','execute',2,float('inf')),prec(':describe Y',dict(Y=pdesc(scalar(5e307),'A')),0,0,16,2),prec(':get Y',dict(Y=scalar(5e307)),1,0,16,2),dict(line=':budget',budget=dict(committed_bytes=16,live_owners=2,work_spent=19,payload_spent=16,accepted_allocations=4))]))
# Actual persistent cap includes already-owned context table exactly once.
pmeta=context(16,3)+meta['program']
S.append(dict(label='metadata_exact',inputs=dict(A=A),metadata_cap=pmeta,records=[prec(meta_source,dict(Y=pdesc(A,'A')),1,0,24,1,ctl(1,1,0,bound=13,rb=48,ob=2),0),prec(':describe Y',dict(Y=pdesc(A,'A')),0,0,24,1),dict(line=':budget',budget=dict(committed_bytes=24,live_owners=1,work_spent=10,payload_spent=24,accepted_allocations=1,peak_resident_bytes=24))]))
S.append(dict(label='metadata_one_short',inputs=dict(A=A),metadata_cap=pmeta-1,records=[pb(meta_source,'R_NATIVE_METADATA_LIMIT','admission',0),prec(':describe A',dict(A=pdesc(A,'A')),0,0,24,1),dict(line=':budget',budget=dict(committed_bytes=24,live_owners=1,work_spent=9,payload_spent=24,accepted_allocations=1,peak_resident_bytes=24))]))
for se in S:
 names=set(se['inputs']);se['context_metadata']=context(16,3)
 for rec in se['records']:
  line=rec['line'];rec['program_metadata']=0 if line.startswith(':') else quote(line,len(names))['program']
  if rec.get('clear'):names.clear()
  elif 'error'not in rec and not line.startswith(':'):names.update(rec['variables'])
P.joinpath('persistent.json').write_bytes((json.dumps(S,sort_keys=True,separators=(',',':'))+'\n').encode())
