#!/usr/bin/env python3
"""Independent rational static MNA coefficients and requested stage resource shape."""
from fractions import Fraction as Q
import json,struct
M=2**64-1
bits=lambda x:struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def case(name,nodes,decs):
    # records: (kind, from, to, sense+, sense-, finite SI parameter), reference=nodes.
    unknowns=nodes+sum(k==1 for k,*_ in decs);terms=[];res=[Q(0)for _ in range(unknowns)]
    vi=nodes
    # Actual node index nodes denotes reference; voltage current columns start at nodes;
    # use explicit potential mapping None or true unknown to avoid ambiguity.
    node=lambda n:None if n==nodes else n
    def put(i,j,x):
        if i is not None and j is not None:terms.append((i,j,Q(x)))
    def residual(i,x):
        if i is not None:res[i]+=Q(x)
    for kind,f,t,sp,sm,x in decs:
        a,b=node(f),node(t);v=Q(x)
        if kind==0:
            g=1/v
            put(a,a,g);put(a,b,-g);put(b,a,-g);put(b,b,g)
        elif kind==1:
            put(a,vi,1);put(b,vi,-1);put(vi,a,1);put(vi,b,-1);residual(vi,-v);vi+=1
        elif kind==2:
            residual(a,v);residual(b,-v)
        elif kind==3:
            p,m=node(sp),node(sm);put(a,p,v);put(a,m,-v);put(b,p,-v);put(b,m,v)
        else:raise ValueError(kind)
    fold={}
    for i,j,x in terms:fold[i,j]=fold.get((i,j),Q(0))+x
    ptr=[0];rows=[];raw=[]
    for j in range(unknowns):
        for i in range(unknowns):
            x=fold.get((i,j),Q(0))
            if x:rows.append(i);raw.append(bits(x))
        ptr.append(len(rows))
    # Public D1 signed-zero addendum: IEEE -F(0), represented +0 residual -> -0 RHS.
    rhs=[bits(-0.0 if not x else -x)for x in res]
    lengths=[unknowns,unknowns,len(terms),unknowns+1,len(rows),len(rows),unknowns];widths=[32,8,56,8,8,8,8];request=[a*b for a,b in zip(lengths,widths)];source=48*len(decs);peaks=[source+sum(request[:2]),source+sum(request[:3]),source+request[0]+request[2]+sum(request[3:])]
    return dict(name=name,nodes=nodes,records=[w for k,f,t,s,m,x in decs for w in(k,f,t,s,m)],params=[bits(x)for *_,x in decs],unknowns=unknowns,terms=len(terms),nnz=len(rows),ptr=ptr,rows=rows,value_bits=raw,rhs_bits=rhs,lengths=lengths,requested_bytes=request,source_nominal=source,stage_peaks_nominal=peaks,retained_generated_nominal=sum(request[3:]))
C=[case('mixed',3,[(0,0,1,M,M,2),(0,1,3,M,M,2),(0,2,3,M,M,1),(1,0,3,M,M,10),(2,3,2,M,M,2),(3,2,1,0,3,Q(1,4))]),case('simple',1,[(0,0,1,M,M,2),(2,1,0,M,M,3)]),case('current_only',1,[(2,1,0,M,M,3)]),case('zero_vccs',1,[(3,0,1,0,1,0)]),case('cancel_vccs',1,[(3,0,1,0,1,1),(3,0,1,0,1,-1)])]
assert C[0]['terms']==10 and C[0]['nnz']==8 and C[0]['ptr']==[0,4,6,7,8] and C[0]['rows']==[0,1,2,3,0,1,2,0] and C[0]['stage_peaks_nominal']==[448,1008,1176]
assert C[1]['terms']==1 and C[1]['stage_peaks_nominal']==[136,192,224]
assert [x['nnz']for x in C[2:]]==[0,0,0] and [x['terms']for x in C[2:]]==[0,1,2]
print(json.dumps(C,sort_keys=True,separators=(',',':')))
