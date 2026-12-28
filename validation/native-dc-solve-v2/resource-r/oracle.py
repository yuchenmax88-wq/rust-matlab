#!/usr/bin/env python3
"""Independent public D2 represented small MNA and nominal resource arithmetic.
No production implementation imports. Fractions describe authored fixture truth.
"""
from fractions import Fraction as Q
import json
from pathlib import Path
MAX=2**64-1
# [kind,from,to,sense+,sense-,param] reference node = k.
def R(f,t,p):return [0,f,t,MAX,MAX,Q(p)]
def V(f,t,p):return [1,f,t,MAX,MAX,Q(p)]
def I(f,t,p):return [2,f,t,MAX,MAX,Q(p)]
def C(f,t,sp,sm,p):return [3,f,t,sp,sm,Q(p)]
cases=[
 ('one_node',1,[R(0,1,4),I(1,0,Q(3,4))],[Q(3)],1,'ok',None),
 ('voltage_only',1,[V(0,1,5)],[Q(5),Q(0)],2,'ok',None),
 ('controlled',2,[R(0,2,2),R(1,2,4),I(2,0,2),C(1,2,0,2,Q(1,8))],[Q(4),Q(-2)],2,'ok',None),
 ('zero_rhs',1,[R(0,1,4),I(1,0,0)],[Q(0)],1,'ok',None),
 ('voltage_loop',1,[V(0,1,5),V(0,1,5),R(0,1,10)],None,3,'VoltageLoop',1),
 ('negative_dominance',1,[R(0,1,2),C(0,1,0,1,-1)],None,1,'NodalDominance',0),
 ('unanchored',2,[R(0,1,1),C(0,2,0,2,Q(1,2)),C(0,2,0,2,Q(-1,2))],None,2,'Unanchored',0),
 ('empty_original',1,[I(1,0,1)],None,1,'Unanchored',0),
 ('normalize_value_erasure',2,[R(0,2,Q('1e-300')),R(1,2,1),C(0,2,1,2,Q('1e-300'))],None,2,'NormalizeValue',0),
 ('normalize_rhs_overflow',1,[R(0,1,Q('1e308')),I(1,0,Q('1e308'))],None,1,'NormalizeRhs',0),
 ('normalize_rhs_erasure',1,[R(0,1,Q('1e-300')),I(1,0,Q('1e-300'))],None,1,'NormalizeRhs',0),
]
def calc(k,rs):
 n=k+sum(r[0]==1 for r in rs);A=[[Q(0)for _ in range(n)]for _ in range(n)];b=[Q(0)]*n;T=0;v=k
 def put(i,j,a):
  nonlocal T
  if i==k or j==k:return
  # Device current column indices k..n-1 overlap the ground sentinel,
  # so voltage-source stamping uses a separate direct helper below.
  T+=1;A[i][j]+=a
 def term(i,j,a):
  nonlocal T
  T+=1;A[i][j]+=a
 for kind,f,t,sp,sm,p in rs:
  if kind==0:
   for i,a in ((f,Q(1)),(t,Q(-1))):
    for j,z in ((f,Q(1)),(t,Q(-1))):put(i,j,a*z/p)
  elif kind==1:
   for i,a in ((f,Q(1)),(t,Q(-1))):
    if i!=k:term(i,v,a);term(v,i,a)
   b[v]+=p;v+=1
  elif kind==2:
   if f!=k:b[f]-=p
   if t!=k:b[t]+=p
  elif kind==3:
   for i,a in ((f,Q(1)),(t,Q(-1))):
    for j,z in ((sp,Q(1)),(sm,Q(-1))):put(i,j,a*z*p)
 return n,A,b,T
out=[]
for name,k,rs,x,m,expected,index in cases:
 n,A,b,T=calc(k,rs);M=sum(v!=0 for row in A for v in row);s=len(rs)
 if x is not None:assert [sum(a*y for a,y in zip(row,x))for row in A]==b
 ptr=[0];rows=[];values=[]
 for c in range(n):
  for r in range(n):
   if A[r][c]:rows.append(r);values.append(str(A[r][c]))
  ptr.append(len(rows))
 src=[40*s,8*s];compiled=[8*(n+1),8*M,8*M,8*n];P=sum(src+compiled)
 S=(m+2)*n+m*(m+1)+4*m+1
 roles=[8*(k+1),k+1,8*n,k+1,8*M,8*n,32*n,8*n,8*k]
 L=[k+1,k+1,n,k+1,M,n,n,n,k]
 rank=P+sum(roles[:4]);norm=P+roles[2]+sum(roles[4:6])
 gmres=P+sum(roles[4:6])+8*(n+S);audit=gmres+sum(roles[6:])
 d1_stage1=sum(src)+40*n+56*T
 d1_stage2=sum(src)+32*n+56*T+sum(compiled)
 d1_peak=max(d1_stage1,d1_stage2)
 out.append(dict(name=name,nodes=k,n=n,M=M,devices=s,terms=T,records=[r[:5] for r in rs],parameters=[str(r[5])for r in rs],ptr=ptr,rows=rows,values=values,rhs=list(map(str,b)),x=None if x is None else list(map(str,x)),expected=expected,index=index,restart=m,source_bytes=src,compiled_bytes=compiled,P=P,roles=roles,lengths=L,gmres=[8*n,8*S],rank_peak=rank,norm_peak=norm,gmres_peak=gmres,audit_peak=audit,d2_peak=max(rank,norm,audit),d1_peak=d1_peak,ctx_peak=max(d1_peak,rank,norm,audit),rank_floor=4*(k+1)+n+16*s,audit_floor=2*n+k+128*s,csc_work=3*n+4*M+2,gmres_floor=S+7*n+8*M+3))
a=out[0];assert a['P']==136 and a['d1_peak']==224 and a['d2_peak']==288
base=4122; rank_auth=58; audit_auth=264; gmres_auth=78; rank_pre=4096; gmres_pre=4096; csc=9
cuts=[
 ('original CSC',base+csc-1,0,0),
 ('rank admission',base+csc+a['rank_floor']-1,csc,0),
 ('normalize admission',base+csc+rank_auth-1,csc+rank_auth-1,4),
 ('normalized CSC',base+csc+rank_pre+csc-1,csc+rank_pre,6),
 ('GMRES admission',base+2*csc+rank_pre+a['gmres_floor']-1,2*csc+rank_pre,6),
 ('audit admission',base+2*csc+rank_pre+gmres_pre+a['audit_floor']-1,2*csc+rank_pre+gmres_pre,8),
 ('audit dynamic last',base+2*csc+rank_pre+gmres_pre+audit_auth-1,2*csc+rank_pre+gmres_pre+audit_auth-1,11),
]
# Actual D1 prepay baseline should be verified, not assumed if current source contract changes.
data=dict(cases=out,one_node=dict(d1_baseline_work=base,rank_authorized=rank_auth,rank_actions=25,audit_authorized=audit_auth,audit_actions=10,gmres_authorized=gmres_auth,prepaid_high=[4096,4096,4096],work_high=2*csc+3*4096,work_exact=2*csc+rank_pre+gmres_pre+audit_auth,cuts=[dict(stage=s,context_work_cap=cap,delta_work=spent,d2_actual_accepted=allocs)for s,cap,spent,allocs in cuts]))
(Path(__file__).parent/'expected.json').write_bytes((json.dumps(data,sort_keys=True,indent=2)+'\n').encode())
print('cases',len(out),'one-node P, D1 peak, D2 peak',a['P'],a['d1_peak'],a['d2_peak'],'high paid',data['one_node']['work_high'],'exact paid',data['one_node']['work_exact'])
