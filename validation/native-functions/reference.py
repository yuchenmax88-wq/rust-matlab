#!/usr/bin/env python3
"""Independent C2 algebraic cases, no candidate parser or interpreter."""
import json,struct,hashlib
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from metadata import quote,context
P=Path(__file__).resolve().parent; C=[]; S=[]
def bits(v):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(v)))[0]
def scalar(v,shape=None):return dict(shape=[1,1] if shape is None else shape,values=[bits(v)])
def vec(v):return dict(shape=[len(v),1],values=list(map(bits,v)))
def ctl(calls,dep,bound,rb,ob,ie=0,it=0,iff=0,re=0,ri=0,reads=0):
 return dict(if_entries=ie,if_true=it,if_false=iff,repeat_entries=re,repeat_iterations_started=ri,repeat_iterations_completed=ri,scalar_reads=reads,work_credits=ie+re+ri+reads+2*calls,work_bound_credits=bound,resident_bound_bytes=rb,owner_bound_slots=ob,call_entries=calls,call_completed=calls,max_call_depth=dep)
def ok(label,s,inputs,expected,control,kernels,alloc,work,**kw):
 C.append(dict(label=label,source=s,inputs=inputs,expected=expected,control=control,kernels=kernels,alloc=alloc,work=work,result='Y',**kw))
def span(s,t,last=False):i=s.rindex(t) if last else s.index(t);return (i,i+len(t))
def bad(label,s,code,t=None,inputs=None,stage='compile',k=0,raw=None,sp=None,last=False,**kw):
 e=dict(code=code,stage=stage,kernels_started=k)
 if sp is None and t is not None:sp=span(s,t,last)
 if sp is not None:e.update(start=sp[0],end=sp[1])
 if raw is not None:e.update(element_index=0,raw_bits=bits(raw))
 C.append(dict(label=label,source=s,inputs=inputs if inputs is not None else dict(A=scalar(2)),error=e,result='Y',**kw))
A=vec([2,-4,8]); B=vec([-3,6,9]); f='function R=f(X);R=X;end;'
g='function R=g(X);R=scale_f64(X,2);end;'
s=f+'Y=call(f,A);'
ok('alias_bits',s,dict(A=A),A,ctl(1,1,14,24,1),0,1,14)
ok('rank0_alias_signed_zero',s,dict(A=scalar(-0.,[])),scalar(-0.,[]),ctl(1,1,6,8,1),0,1,6)
ok('all_top_only',s,dict(A=A),A,ctl(1,1,17,24,1),0,1,17,all=dict(A=A,Y=A));C[-1]['result']=None
s='function R=f(X);T=scale_f64(X,2);R=scale_f64(T,3);end;Y=call(f,A);'
ok('local_intermediates_separate',s,dict(A=A),vec([12,-24,48]),ctl(1,1,38,72,3),2,3,38)
s='function R=f(A);A=scale_f64(A,-2);R=A;end;Y=call(f,A);'
ok('shadow_formal_rebind',s,dict(A=A),vec([-4,8,-16]),ctl(1,1,26,48,2),1,2,26)
s='function R=f(X,Z);R=Z;end;P=call(f,A,A);Y=call(f,A,B);'
ok('alias_patterns_reuse',s,dict(A=A,B=B),B,ctl(2,1,25,48,2),0,2,25)
s='function R=f(X);R=call(g,X);end;function R=g(Z);R=Z;end;Y=call(f,A);'
ok('nested_return_formal',s,dict(A=A),A,ctl(2,2,16,24,1),0,1,16)
s='function R=f(X);R=call(g,X);end;'+g+'Y=A;repeat(N,0);Y=call(f,Y);end;Y=call(f,Y);'
# Root A,N, child g's output separate; only live call tree priced.
ok('cold_first_live_nested',s,dict(A=A,N=scalar(0)),vec([4,-8,16]),ctl(2,2,33,56,3,re=1,reads=1),1,3,33)
s='function R=f(X,N);R=X;repeat(N,18446744073709551615);repeat(N,18446744073709551615);R=scale_f64(R,2);end;end;end;Y=A;repeat(N,0);Y=call(f,Y,N);end;'
ok('only_cold_huge',s,dict(A=A,N=scalar(0)),A,ctl(0,0,17,32,2,re=1,reads=1),0,2,17)
s='function R=f(X);R=scale_f64(X,-1);end;Y=A;repeat(N,10001);Y=call(f,Y);end;'
w=6+2+10001*7+1
ok('real_10001_calls',s,dict(A=scalar(3),N=scalar(10001)),scalar(-3),ctl(10001,1,w,32,4,re=1,ri=10001,reads=1),10001,10003,w)
s='function R=f(X,P);if lt(P,0);R=scale_f64(X,2);else;R=X;end;end;Y=call(f,A,P);'
ok('cold_overflow_numerical_arm',s,dict(A=scalar(1e308),P=scalar(1)),scalar(1e308),ctl(1,1,15,24,3,ie=1,iff=1,reads=1),0,2,11)
s='function R=f(X);T=scale_f64(X,2);R=call(g,T);end;function R=g(X);R=scale_f64(X,3);end;Q=scale_f64(A,-1);Y=call(f,Q);'
ok('suspended_generated_parent',s,dict(A=A),vec([-12,24,-48]),ctl(2,2,52,96,4),3,4,52)
s='function R=f(X,Y,Z,U,V,W,S,T);R=T;end;Y=call(f,A,A,A,A,A,A,A,A);'
ok('arity8',s,dict(A=A),A,ctl(1,1,14,24,1),0,1,14)
s=f.replace(';',';\r\n')+'Y=call(f,A);\r\n'
ok('crlf_digest',s,dict(A=A),A,ctl(1,1,14,24,1),0,1,14)
base='function R=f(X);R=call(g,X);end;function R=g(X);R=X;end;Y=A;'
for n in [30,31]:
 s=base+'repeat(N,0);'*n+'Y=call(f,Y);'+'end;'*n
 if n==30:ok('combined_depth32',s,dict(A=A,N=scalar(0)),A,ctl(0,0,17,32,2,re=1,reads=1),0,2,17)
 else:bad('combined_depth33',s,'R_CONTROL_DEPTH','repeat',inputs=dict(A=A,N=scalar(0)))
# Root-approved phase-order reconciliation: graph depth preflight precedes semantic
# type checking. Earlier missing root name cannot hide later intrinsic >32 cursor depth.
s='function R=f(X);R=call(g,X);end;function R=g(X);R=X;end;P=Missing;Y=A;'+'repeat(N,0);'*31+'Y=call(f,Y);'+'end;'*31
bad('depth_preflight_before_unknown_name',s,'R_CONTROL_DEPTH','repeat',inputs=dict(A=A,N=scalar(0)))
# Valid 512 slots incl definition header/body, fillers alias assignments count only binds (no kernels).
for n in [509,510]:
 s=f+'Y=A;'*n+'Y=call(f,A);'
 if n==509:ok('statement512',s,dict(A=scalar(2)),scalar(2),ctl(1,1,6,8,1),0,1,6)
 else:bad('statement513',s,'R_STATEMENT_LIMIT','Y',last=True)
# Actual stream: >100k words x4, two nested scales rather than mock repeated aliases.
n=100003;s='function R=f(X);R=call(g,X);end;'+g+'Q=call(f,A);Y=call(f,Q);'
w=3*n+8+8*n+3*n+3
ok('large_stream_nested',s,{},None,ctl(4,2,w,24*n,3),2,3,w,stream=True,recipe=n)
# Fresh view alias and explicit materialize (rank1 reversed three data words).
s='function R=f(X);R=nd_slice(X,1,3,3,-1);end;Y=call(f,A);'
ok('view_direct_logical_presentation',s,dict(A=dict(shape=[3],values=A['values'])),dict(shape=[3],values=A['values'][::-1]),ctl(1,1,17,24,1),1,1,17,scale_calls=0,view_calls=1,materialize_calls=0)
# rank1 materialize charges 3*N and view zero work
s+='Y=nd_materialize(Y);'
ok('view_explicit_materialize',s,dict(A=dict(shape=[3],values=A['values'])),dict(shape=[3],values=A['values'][::-1]),ctl(1,1,23,48,2),2,2,23,scale_calls=0,view_calls=1,materialize_calls=1)
# Structural / graph exact precedence
for label,s,code,t,last in [
 ('arity9_formal','function R=f(X,Y,Z,U,V,W,S,T,I);R=X;end;Y=call(f,A);','R_FUNCTION_ARITY','I',False),
 ('arity9_actual','function R=f(X,Y,Z,U,V,W,S,T);R=X;end;Y=call(f,A,A,A,A,A,A,A,A,A);','R_ARG_LIMIT','call',False),
 ('arity_extra',f+'Y=call(f,A,A);','R_FUNCTION_ARITY','call(f,A,A)',False),
 ('arity_fewer','function R=f(X,Z);R=X;end;Y=call(f,A);','R_FUNCTION_ARITY','call(f,A)',False),
 ('callee_only',f+'Y=call(f);','R_FUNCTION_CALL','call(f)',False),
 ('nonbare_actual',f+'Y=call(f,scale_f64(A,2));','R_FUNCTION_CALL','scale_f64(A,2)',False),
 ('nested_call',f+'Y=scale_f64(call(f,A),2);','R_FUNCTION_CALL','call(f,A)',False),
 ('predicate_precedence',f+'if lt(call(f,A),0);Y=A;else;Y=A;end','R_CONTROL_PREDICATE','call',False),
 ('bare_call',f+'call(f,A);','R_CONTROL_UNSUPPORTED','call',False),
 ('undefined',f+'Y=call(nope,A);','R_FUNCTION_UNDEFINED','nope',False),
 ('self_cycle','function R=f(X);R=call(f,X);end;Y=call(f,A);','R_FUNCTION_RECURSION','f,X',False),
 ('mutual_cycle','function R=f(X);R=call(g,X);end;function R=g(X);R=call(f,X);end;Y=call(f,A);','R_FUNCTION_RECURSION','f,X',False),
 ('cold_unknown','function R=f(X);R=call(absent,X);end;Y=A;repeat(N,0);Y=call(f,Y);end','R_FUNCTION_UNDEFINED','absent',False),
 ('unused',f+'Y=A;','R_FUNCTION_UNUSED','f(X)',False),
 ('unknown_in_unused',f+'function R=g(X);R=call(absent,X);end;Y=call(f,A);','R_FUNCTION_UNDEFINED','absent',False),
 ('duplicate_func',f+f+'Y=call(f,A);','R_FUNCTION_NAME','f(X)',True),
 ('duplicate_formal','function R=f(X,X);R=X;end;Y=call(f,A,A);','R_FUNCTION_NAME','X);',False),
 ('return_collision','function X=f(X);X=X;end;Y=call(f,A);','R_FUNCTION_NAME','X);',False),
 ('decl_after_top','Y=A;'+f+'Y=call(f,A);','R_FUNCTION_SYNTAX','function',False),
 ('nested_decl','function R=f(X);function S=g(Z);S=Z;end;R=X;end;Y=call(f,A);','R_FUNCTION_SYNTAX','function',True),
 ('reserved_function','function R=if(X);R=X;end;Y=call(f,A);','R_FUNCTION_NAME','if',False),
 ('reserved_return','function if=f(X);if=X;end;Y=call(f,A);','R_FUNCTION_NAME','if',False),
 ('unbound_capture','function R=f(X);R=A;end;Y=call(f,A);','R_UNKNOWN_NAME','A;',False),
 ('unbound_argument',f+'Y=call(f,Missing);','R_UNKNOWN_NAME','Missing',False),
 ('missing_return','function Missing=f(X);T=X;end;Y=call(f,A);','R_FUNCTION_RETURN','Missing',False),
 ('frozen_binding',f+'A=call(f,A);','R_CONTROL_FROZEN_BINDING','A=',False),
 ('bad_formal','function R=f(2);R=A;end;Y=call(f,A);','R_FUNCTION_SYNTAX','2',False),
 ('missing_formal','function R=f();R=A;end;Y=call(f,A);','R_FUNCTION_SYNTAX',')',False),
 ('late_signature',f+'Q=call(f,A);Y=call(f,B);','R_FUNCTION_SIGNATURE','B);',False),
 ('cold_signature',f+'Q=call(f,A);Y=Q;repeat(N,0);Y=call(f,B);end;','R_FUNCTION_SIGNATURE','B);',False),
 ]:
 sp=span(s,t,last)
 if t in ('f,X','f(X)','X);','A;','A=','B);'):sp=(sp[0],sp[0]+1)
 ins=dict(A=scalar(2),N=scalar(0),B=vec([2,4])) if label in ('cold_unknown','late_signature','cold_signature') else None
 bad(label,s,code,inputs=ins,sp=sp)
# Existing Parser expr unexpected right paren
s=f+'Y=call();';bad('shared_empty_call',s,'R_EXPR',')',last=True)
s=f;bad('function_only',s,'R_EMPTY_SOURCE',sp=(len(s),len(s)))
s='function R=f(X);R=X;';bad('missing_terminator',s,'R_CONTROL_SYNTAX',sp=(len(s),len(s)))
# Dynamic fault span from function definition, prefix across actual calls.
s=g+'T=call(g,A);Y=call(g,T);'
bad('second_call_overflow',s,'R_NATIVE_SCALE_NONFINITE','scale_f64(X,2)',inputs=dict(A=scalar(5e307)),stage='execute',k=2,raw=float('inf'))
# Caps from simple alias exact quote, no-data poisoned controls.
s=f+'Y=call(f,A);';q=quote(s,1);ct=context(1);total=q['program']+ct
ok('metadata_equal',s,dict(A=A),A,ctl(1,1,14,24,1),0,1,14,metadata_cap=total)
for label,cap in [('metadata_effective_short',total-1),('metadata_program_short',16384+q['program']-1),('metadata_lex_short',16384+q['L']-1)]:
 bad(label,s,'R_NATIVE_METADATA_LIMIT',sp=(0,0),stage='admission',inputs=dict(A=A),metadata_cap=cap,poison=True)
for label,cap,code in [('resident_short',[23,14,24],'R_NATIVE_RESIDENT_LIMIT'),('work_short',[24,13,24],'R_NATIVE_WORK_LIMIT')]:
 bad(label,s,code,sp=(0,0),stage='admission',inputs=dict(A=A),cap=cap,poison=True)
for c in C:
 if 'error' not in c:
  c['program_metadata']=quote(c['source'],len(c['inputs'])+int(bool(c.get('recipe'))))['program']
  c['context_metadata']=context(c['control']['owner_bound_slots'])
  # Every current synthetic target uses ordinary exact Vec allocation; the untaken branch
  # bound is deliberately larger than its actual measured owner peak.
  c['peak_actual']=16 if c['label']=='cold_overflow_numerical_arm' else c['control']['resident_bound_bytes']
# Persistent owner identity and regression after late failure
def pd(a,t):return dict(array=a,token=t)
def pr(line,variables,opwork,alloc,precommit,owners,control=None,kernels=0):return dict(line=line,variables=variables,opwork=opwork,alloc=alloc,precommit=precommit,owners=owners,control=control,kernels=kernels)
def pe(s,code,stage='compile',k=0,**extra):return dict(line=s,error=dict(code=code,stage=stage,kernels_started=k,**extra))
def ses(label,inputs,records,**kw):S.append(dict(label=label,inputs=inputs,records=records,**kw))
s='function R=f(X,Z);R=Z;end;P=call(f,A,A);Y=call(f,A,B);'
ses('same_body_two_alias_identities',dict(A=A,B=B),[
 pr(s,dict(Y=pd(B,'b')),4,0,48,2,ctl(2,1,4,48,2)),
 pr(':describe P',dict(P=pd(A,'a')),0,0,48,2),
 pr(':describe A',dict(A=pd(A,'a')),0,0,48,2),
 pr(':describe B',dict(B=pd(B,'b')),0,0,48,2),
 pe(':describe R','R5_RESULT_NAME','serialize'),
 pe('Y=call(f,A);','R_FUNCTION_UNDEFINED',start=7,end=8),
 dict(line=':budget',budget=dict(committed_bytes=48,live_owners=2,work_spent=22,payload_spent=48,accepted_allocations=2,peak_resident_bytes=48))])
s=g+'Y=call(g,Y);Y=call(g,Y);';i=s.index('scale_f64')
ses('atomic_late_fault',dict(A=scalar(5e307)),[
 pr('Y=A;',dict(Y=pd(scalar(5e307),'a')),0,0,8,1),
 pe(s,'R_NATIVE_SCALE_NONFINITE','execute',2,start=i,end=i+len('scale_f64(X,2)'),element_index=0,raw_bits=bits(float('inf'))),
 pr(':describe Y',dict(Y=pd(scalar(5e307),'a')),0,0,8,1),
 pr(':get Y',dict(Y=scalar(5e307)),1,0,8,1),
 pe(':describe R','R5_RESULT_NAME','serialize'),
 dict(line=':budget',budget=dict(committed_bytes=8,live_owners=1,work_spent=15,payload_spent=8,accepted_allocations=3,peak_resident_bytes=24))])
s='function R=f(X);T=scale_f64(X,2);R=scale_f64(T,3);end;Y=call(f,A);'
ses('local_death_and_result',dict(A=A),[
 pr(s,dict(Y=pd(vec([12,-24,48]),'y')),26,2,48,2,ctl(1,1,26,72,3),2),
 pe(':describe T','R5_RESULT_NAME','serialize'),
 pr(':describe A',dict(A=pd(A,'a')),0,0,48,2),
 pr(':get Y',dict(Y=vec([12,-24,48])),3,0,48,2),
 dict(line=':budget',budget=dict(committed_bytes=48,live_owners=2,work_spent=38,payload_spent=24,accepted_allocations=3,peak_resident_bytes=72))])
# Returned noncanonical view: backing ownership survives actual caller/child pop.
rev=dict(shape=[3],values=A['values'][::-1]);inp=dict(shape=[3],values=A['values'])
s='function R=f(X);R=nd_slice(X,1,3,3,-1);end;Y=call(f,A);'
ses('returned_view_alias',dict(A=inp),[
 pr(s,dict(Y=dict(array=rev,token='a',kind='dense-view',offset=2,strides=[-1],canonical_owner=False)),2,0,24,1,ctl(1,1,2,24,1),1),
 pr(':describe A',dict(A=pd(inp,'a')),0,0,24,1),
 pr(':get Y',dict(Y=rev),6,0,24,1),
 pr('Z=nd_materialize(Y);',dict(Z=pd(rev,'z')),9,1,48,2,None,1),
 pr(':get Z',dict(Z=rev),3,0,48,2),
 dict(line=':budget',budget=dict(committed_bytes=48,live_owners=2,work_spent=29,payload_spent=24,accepted_allocations=2,peak_resident_bytes=48))])
s=f+'Y=call(f,A);';meta=context(16,3)+quote(s,1)['program']
ses('persistent_metadata_equal',dict(A=A),[pr(s,dict(Y=pd(A,'a')),2,0,24,1,ctl(1,1,2,24,1)),dict(line=':budget',budget=dict(committed_bytes=24,live_owners=1,work_spent=11,payload_spent=24,accepted_allocations=1))],metadata_cap=meta)
ses('persistent_metadata_short',dict(A=A),[pe(s,'R_NATIVE_METADATA_LIMIT','admission',start=0,end=0),pe(':describe Y','R5_RESULT_NAME','serialize'),dict(line=':budget',budget=dict(committed_bytes=24,live_owners=1,work_spent=9,payload_spent=24,accepted_allocations=1))],metadata_cap=meta-1)
for se in S:
 names=set(se['inputs']);se['context_metadata']=context(16,3)
 for r in se['records']:
  line=r['line'];r['program_metadata']=0 if line.startswith(':')else quote(line,len(names))['program']
  # Explicit top P in first multi-site, definitions do not persist.
  if 'error' not in r and not line.startswith(':'):
   names.update(r['variables'])
   if line.startswith('function R=f(X,Z)'):names.add('P')
for name,v in [('reference.json',C),('persistent.json',S)]:P.joinpath(name).write_bytes((json.dumps(v,sort_keys=True,separators=(',',':'))+'\n').encode())
print(len(C),sum('error'not in c for c in C),len(S),sum(len(s['records'])for s in S))
