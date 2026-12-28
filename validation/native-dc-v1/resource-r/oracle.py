#!/usr/bin/env python3
"""Public DC v1 independent accounting by ordinary MNA and frozen resource formulas.
No implementation or held-out case imports.
"""
import json
from fractions import Fraction as Q
from pathlib import Path
cases=[
 dict(name="one_node_current",nodes=1,slots=2,n=1,m=1,A=[[Q(1,4)]],b=[Q(3,4)],x=[Q(3)],delivered=Q(9,4),resistor=Q(9,4),controlled=Q(0)),
 dict(name="voltage_resistor",nodes=1,slots=2,n=2,m=2,A=[[Q(1,10),Q(1)],[Q(1),Q(0)]],b=[Q(0),Q(5)],x=[Q(5),Q(-1,2)],delivered=Q(5,2),resistor=Q(5,2),controlled=Q(0)),
 dict(name="controlled_two_nodes",nodes=2,slots=4,n=2,m=2,A=[[Q(1,2),Q(0)],[Q(1,8),Q(1,4)]],b=[Q(2),Q(0)],x=[Q(4),Q(-2)],delivered=Q(8),resistor=Q(9),controlled=Q(-1)),
]
out=[]
for c in cases:
 n,m=c['n'],c['m'];M=sum(bool(v) for row in c['A'] for v in row)
 assert [sum(a*x for a,x in zip(row,c['x'])) for row in c['A']]==c['b']
 assert c['delivered']==c['resistor']+c['controlled']
 C=256+64*(c['nodes']+c['slots']);E=1024+128*n+256*c['slots'];R=64*(n+c['slots']+M);N=16*n+64*M
 src=[8*(n+1),8*M,8*M,8*n];iw=[2*(n+1),2*M,3*M,3*n];vw=3*n+4*M+2
 S=(m+2)*n+m*(m+1)+4*m+1;floor=S+7*n+8*M+3
 before=C+E+R+N+sum(iw)+vw
 d=dict(c,M=M,C=C,E=E,R=R,N=N,host_work=C+2*E+R+N,source_bytes=src,import_work=iw,csc_work=vw,gmres_scratch_words=S,gmres_floor=floor,peak=sum(src)+8*(n+S),before_gmres=before,audit_cap_exact_if_one_refill=before+4096+E,audit_cap_one_short_if_one_refill=before+4096+E-1,expected_success_work_if_one_refill=before+4096+E)
 for k in ('A','b','x','delivered','resistor','controlled'):
  v=d[k];d[k]=[[str(x) for x in row] for row in v] if k=='A' else [str(x) for x in v] if isinstance(v,list) else str(v)
 out.append(d)
# Independently derive all nominal early refusal exact prefix fixtures for one node.
a=out[0];base=a['C']+a['E']+a['R']+a['N'];before=a['before_gmres']
cuts=[]
w=0
for stage in ('C','E','R','N'):
 c=a[stage];cuts.append(dict(kind='work',stage=stage,cap=w+c-1,spent=w,accepted=0,payload=0));w+=c
w=base;p=0
for i,(b,c) in enumerate(zip(a['source_bytes'],a['import_work'])):
 for kind in ('resident','payload'):
  cuts.append(dict(kind=kind,field=i,cap=p+b-1,spent=w,accepted=i,payload=p))
 cuts.append(dict(kind='work',field=i,cap=w+c-1,spent=w,accepted=i,payload=p))
 w+=c;p+=b
cuts.append(dict(kind='work',stage='CSC',cap=w+a['csc_work']-1,spent=w,accepted=4,payload=p))
cuts.append(dict(kind='work',stage='GMRES',cap=before+a['gmres_floor']-1,spent=before,accepted=4,payload=p))
cuts.append(dict(kind='resident',stage='GMRES',cap=a['peak']-1,spent=before,accepted=4,payload=p))
cuts.append(dict(kind='work',stage='Audit',cap=a['audit_cap_one_short_if_one_refill'],spent=before+4096,accepted=6,payload=p))
(Path(__file__).parent/'expected.json').write_bytes((json.dumps(dict(cases=out,cuts=cuts),sort_keys=True,indent=2)+'\n').encode())
print('public cases',len(out),'one-short controls',len(cuts), 'one-node', {k:a[k] for k in ['peak','before_gmres','host_work','gmres_floor','audit_cap_exact_if_one_refill']})
