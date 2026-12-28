#!/usr/bin/env python3
"""Independent structural CSC graph-clique oracle, root-approved R1 semantics.
Only synthetic public fixtures; no production code or output. Numeric values
are checked for finite nonzero but do not enter structural factor identities.
Structural tags Natural=0/Provided=1 and single-fault metadata are root-approved.
Compound metadata/structure precedence frozen by root. R1 resource outcomes are reference predictions, never observed product behavior.
"""
from hashlib import sha256
from itertools import combinations,permutations
import json,struct,sys,random
SENT=(1<<32)-1;ONE=0x3ff0000000000000;NEGONE=0xbff0000000000000
ORDER_KIND={'Natural':0,'Provided':1}
def chunks(xs,size=4096):
    for i in range(0,len(xs),size):yield xs[i:i+size]
def encode(xs,fmt='I'):
    for z in chunks(xs):yield struct.pack('<'+str(len(z))+fmt,*z)
def rawsha(xs,fmt='I'):
    s=sha256()
    for b in encode(xs,fmt):s.update(b)
    return s.hexdigest()
def addwords(h,xs,fmt='I'):
    for b in encode(xs,fmt):h.update(b)
def sample(xs):
    if not xs:return []
    i=sorted({0,len(xs)-1,len(xs)//2,*range(min(4,len(xs))),*range(max(0,len(xs)-4),len(xs))})
    return [[k,xs[k]]for k in i]
def array_fact(xs,compact=False,fmt='I'):
    x=dict(length=len(xs),sha256=rawsha(xs,fmt),sample=sample(xs))
    if not compact:x['words']=list(xs)
    return x
def flatten(pairs):return [v for pair in pairs for v in pair]
class Refusal(Exception):
    def __init__(self,kind,**details):self.data=dict(status='refused',kind=kind,**details)

def csc(n,edges,diag=True,diag_word=ONE,values=None):
    cols=[{}for _ in range(n)]
    if diag:
        for j in range(n):cols[j][j]=diag_word
    for i,j in edges:
        assert 0<=i<j<n
        cols[j][i]=ONE;cols[i][j]=ONE
    for i,j,w in values or []:cols[j][i]=w
    ptr=[0];rows=[];raw=[]
    for col in cols:
        for i,w in sorted(col.items()):rows.append(i);raw.append(w)
        ptr.append(len(rows))
    return dict(n=n,m=n,ptr=ptr,rows=rows,raw=raw)
LIMITS=dict(resident=8*1024*1024,work=40_000_000,payload=16*1024*1024,fill=300000)
CODES={
 'Type':'R_A04_SPS_TYPE','Shape':'R_A04_SPS_SHAPE','Layout':'R_A04_SPS_LAYOUT',
 'StructurePointerEndpoint':'R_A04_SPS_STRUCTURE','StructurePointer':'R_A04_SPS_STRUCTURE',
 'StructureRow':'R_A04_SPS_STRUCTURE','StructureRaw':'R_A04_SPS_STRUCTURE',
 'MissingDiagonal':'R_A04_SPS_MISSING_DIAGONAL','PatternAsymmetry':'R_A04_SPS_PATTERN_ASYMMETRY',
 'PermutationLength':'R_A04_SPS_PERMUTATION','PermutationRange':'R_A04_SPS_PERMUTATION','PermutationDuplicate':'R_A04_SPS_PERMUTATION',
 'Capability':'R_A04_SPS_CAPABILITY','FillLimit':'R_A04_SPS_FILL_LIMIT','ResidentLimit':'R_A04_SPS_RESIDENT_LIMIT',
 'PayloadLimit':'R_A04_SPS_PAYLOAD_LIMIT','WorkLimit':'R_A04_SPS_WORK_LIMIT'}
def refusal(kind,phase,**details):
    raise Refusal(kind,code=CODES[kind],phase=phase,**details)

def metadata(x,provided,limits=None):
    # Exact root R1 ordering, no structural row/raw/mirror scan here.
    if limits is not None:
        for k,hard in LIMITS.items():
            if limits[k]>hard:refusal('Capability','metadata',resource=k,need=limits[k],cap=hard)
    if x.get('kind','csc')!='csc':refusal('Type','metadata')
    n=x['n'];m=x['m'];ptr=x['ptr'];rows=x['rows'];raw=x['raw'];M=len(rows)
    if n<=0 or n!=m or n>100000:refusal('Shape','metadata',n=n,m=m)
    if M>300000 or M>n*n or len(raw)!=M or len(ptr)!=n+1 or x.get('layout_bad',False):
        refusal('Layout','metadata',n=n,M=M)
    S=x.get('source_capacity',8*(n+1+2*M));Qb=x.get('provided_capacity',0 if provided is None else 4*len(provided))
    if S<8*(n+1+2*M)or Qb<(0 if provided is None else 4*len(provided)):
        refusal('Layout','metadata')
    if ptr[0]!=0 or ptr[-1]!=M:refusal('StructurePointerEndpoint','metadata',metadata=True)
    if provided is not None and len(provided)!=n:refusal('PermutationLength','metadata',need=n,actual=len(provided),metadata=True)
    if limits is not None and limits['fill']<n:refusal('FillLimit','metadata',resource='fill',need=n,cap=limits['fill'],counted_fill=0)
    R1=S+Qb+20*n
    l=LIMITS if limits is None else limits
    if R1>l['resident']:refusal('ResidentLimit','metadata',resource='resident',need=R1,cap=l['resident'])
    if R1+4096>l['payload']:refusal('PayloadLimit','metadata',resource='payload',need=R1+4096,cap=l['payload'])
    if limits is not None and limits['work']<1025:refusal('WorkLimit','preflight',resource='work',need=1025,cap=limits['work'])
    return dict(n=n,M=M,source=S,provided=Qb,R1=R1,mathematical_fill_lower=n,mathematical_fill_upper=n*(n+1)//2,policy_max_fill=300000)

def sym_structure(x):
    # Metadata already checked. Entire pointers, then entire rows, then raw,
    # then symmetry and diagonal in one ascending-column pass.
    n=x['n'];ptr=x['ptr'];rows=x['rows'];raw=x['raw'];M=len(rows)
    for j in range(n):
        if not 0<=ptr[j]<=ptr[j+1]<=M:refusal('StructurePointer','Pointers',column=j)
    columns=[]
    for j in range(n):
        seen=set();previous=-1
        for s in range(ptr[j],ptr[j+1]):
            i=rows[s]
            if i<0 or i>=n or i<=previous:refusal('StructureRow','Rows',column=j,row=i,slot=s)
            seen.add(i);previous=i
        columns.append(seen)
    for s,w in enumerate(raw):
        if w&0x7fffffffffffffff==0 or (w>>52)&0x7ff==0x7ff:
            refusal('StructureRaw','Raw',word=s,raw_word=f'{w:016x}')
    for j in range(n):
        diag=False
        for s in range(ptr[j],ptr[j+1]):
            i=rows[s]
            if i==j:diag=True
            elif j not in columns[i]:refusal('PatternAsymmetry','Symmetry',column=j,row=i,slot=s)
        if not diag:refusal('MissingDiagonal','Symmetry',column=j,row=j)
    return columns
def order(n,provided):
    if provided is None:return list(range(n)),list(range(n)),'Natural'
    if len(provided)!=n:refusal('PermutationLength','metadata',need=n,actual=len(provided),metadata=True)
    inv=[SENT]*n
    for k,p in enumerate(provided):
        if not 0<=p<n:refusal('PermutationRange','Permutation',index=k,old=p)
        if inv[p]!=SENT:refusal('PermutationDuplicate','Permutation',index=k,old=p,previous=inv[p])
        inv[p]=k
    assert all(provided[inv[k]]==k and inv[provided[k]]==k for k in range(n))
    return list(provided),inv,'Provided'

def explicit_clique(columns,p,q):
    """Independent graph elimination: adjacency sets and explicit fill cliques.
    Production must not use this quadratic/cubic method.
    """
    n=len(columns);a=[set()for _ in range(n)]
    for k in range(n):
        a[k]={q[i]for i in columns[p[k]]if q[i]!=k}
    assert all(k in a[j]for k,c in enumerate(a)for j in c)
    L=[];parent=[]
    for j in range(n):
        # All lower-numbered eliminated vertices have been removed.
        live=sorted(a[j]);assert all(i>j for i in live)
        L.append([j]+live)
        parent.append(live[0]if live else SENT)
        # Eliminating vertex j fills a clique on its remaining neighbors.
        for i,k in combinations(live,2):a[i].add(k);a[k].add(i)
        for i in live:a[i].remove(j)
        a[j].clear()
    return L,parent

def draft_tree(columns,p,q):
    """Secondary mathematical check of proposed ancestor compression only;
    not used to derive expected factor/etree outputs.
    """
    n=len(columns);parent=[SENT]*n;anc=[SENT]*n
    for k in range(n):
        # Match original canonical old-coordinate row traversal, NOT sorting new rows.
        for old in sorted(columns[p[k]]):
            i=q[old]
            if i>=k:continue
            while i!=SENT and i<k:
                nxt=anc[i];anc[i]=k
                if nxt==SENT:parent[i]=k
                else:assert i<nxt<=k,(k,i,nxt)
                i=nxt
    return parent
def check_reach(columns,p,q,L,parent):
    n=len(columns);expected=[set()for _ in range(n)]
    for j,col in enumerate(L):
        for k in col[1:]:expected[k].add(j)
    for k in range(n):
        seen=set()
        for old in sorted(columns[p[k]]):
            j=q[old]
            if j>=k:continue
            while j!=k and j not in seen:
                assert j<k;seen.add(j);j=parent[j]
                assert j<=k
        assert seen==expected[k],(n,k,seen,expected[k])
    assert draft_tree(columns,p,q)==parent

def analytic_structure(x,p,q,recipe):
    n=x['n']
    if recipe=='diagonal':
        assert x['ptr']==list(range(n+1))and x['rows']==list(range(n))
        return [[j]for j in range(n)],[SENT]*n
    if recipe=='star':
        # Star center old 0. Prior leaf elimination creates no fill; after
        # eliminating center, all remaining leaves form a complete graph.
        center=q[0];L=[];parent=[]
        for j in range(n):
            if j<center:col=[j,center]
            else:col=list(range(j,n))
            L.append(col);parent.append(col[1]if len(col)>1 else SENT)
        return L,parent
    raise AssertionError(recipe)
def materialize(L,parent):
    n=len(L);ptr=[0];row=[];inc=[[]for _ in range(n)]
    for j,col in enumerate(L):
        assert col[0]==j and all(a<b for a,b in zip(col,col[1:]))
        assert parent[j]==(col[1]if len(col)>1 else SENT)
        start=len(row);row.extend(col);ptr.append(len(row))
        for offset,k in enumerate(col[1:],1):inc[k].append((j,start+offset))
    ip=[0];pairs=[]
    for i,rr in enumerate(inc):
        assert all(rr[j-1][0]<rr[j][0] for j in range(1,len(rr)))
        for j,s in rr:assert ptr[j]<s<ptr[j+1]and row[s]==i
        pairs.extend(rr);ip.append(len(pairs))
    F=len(row);assert len(pairs)==F-n
    return ptr,row,ip,pairs
def source_fact(x,compact=False,recipe=None):
    a=dict(n=x['n'],m=x['m'],M=len(x['rows']),ptr=array_fact(x['ptr'],compact,'Q'),row=array_fact(x['rows'],compact,'Q'),raw=array_fact(x['raw'],compact,'Q'))
    if recipe:a['recipe']=recipe
    for k in ('kind','layout_bad','source_capacity','provided_capacity'):
        if k in x:a[k]=x[k]
    return a
def digest_pattern(n,M,ptr,row):
    h=sha256(b'nv-sparse-pattern-v1\0');h.update(struct.pack('<QQ',n,M));addwords(h,ptr);addwords(h,row);return h.digest()
def digest_plan(n,M,F,U,kind,pattern,p,q,lp,lr,ip,pairs):
    h=sha256(b'nv-sparse-llt-symbolic-plan-v1\0');h.update(struct.pack('<QQQQB',n,M,F,U,ORDER_KIND[kind]));h.update(pattern)
    for x in (p,q,lp,lr,ip,flatten(pairs)):addwords(h,x)
    return h.hexdigest()
def oracle(label,x,provided=None,compact=False,recipe=None,max_fill=None,limits=None):
    n=x['n'];M=len(x['rows']);out=dict(label=label,source=source_fact(x,compact,recipe),order='Natural'if provided is None else 'Provided',provided=None if provided is None else array_fact(provided,compact),caller_fill_cap=max_fill)
    limits=dict(LIMITS,**(limits or {}))
    if max_fill is not None:limits['fill']=max_fill
    out['limits']=limits
    try:out['quote_expected']=dict(status='metadata_valid',**metadata(x,provided))
    except Refusal as e:out['quote_expected']=e.data
    try:
        meta=metadata(x,provided,limits)
        col=sym_structure(x);p,q,kind=order(n,provided)
        if recipe and n>64:L,parent=analytic_structure(x,p,q,recipe)
        else:
            L,parent=explicit_clique(col,p,q);check_reach(col,p,q,L,parent)
            if recipe:assert (L,parent)==analytic_structure(x,p,q,recipe)
        lp,lr,ip,pairs=materialize(L,parent)
        F=len(lr);U=sum((len(c)-1)*len(c)//2 for c in L);pattern=digest_pattern(n,M,x['ptr'],x['rows'])
        plan=digest_plan(n,M,F,U,kind,pattern,p,q,lp,lr,ip,pairs)
        hb=len(b'nv-sparse-pattern-v1\0')+16+4*(n+1+M)
        pb=len(b'nv-sparse-llt-symbolic-plan-v1\0')+65+4*(2*n+2+3*F)
        assert len(p)+len(q)+len(lp)+len(lr)+len(ip)+2*len(pairs)==2*n+2+3*F
        cap=limits['fill']
        # Exact fill lower-bound/crossing row, independent of within-row reach
        # traversal order or work-cap precedence. No actual product success claim.
        if F>cap:
            running=n;row=None
            for k in range(n):
                running+=ip[k+1]-ip[k]
                if running>cap:row=k;break
            assert row is not None;fill=dict(outcome='crosses_fill_cap',requested=cap+1,cap=cap,row=row)
        else:fill=dict(outcome='fits_fill_cap',requested=F,cap=cap,row=None)
        P=4*(3*n+3+M+3*F);S=meta['source'];Qb=meta['provided']
        out['expected']=dict(status='structurally_valid',F=F,U=U,p=array_fact(p,compact),q=array_fact(q,compact),etree=array_fact(parent,compact),Lptr=array_fact(lp,compact),Lrow=array_fact(lr,compact),incptr=array_fact(ip,compact),incpairs=array_fact(flatten(pairs),compact),pattern_digest=pattern.hex(),plan_digest=plan,hash_bytes=dict(pattern=hb,plan=pb,pattern_blocks=(hb+72)//64,plan_blocks=(pb+72)//64),fill_only=fill,exact_capacity_example=dict(source=S,provided=Qb,retained=P,R1=S+Qb+20*n,R2=S+Qb+28*n+8+4*M+4*F,R3=S+Qb+P+4*n))
    except Refusal as e:out['expected']=e.data
    return out

def star(n):return csc(n,[(0,i)for i in range(1,n)])
def diagonal(n):return csc(n,[])
def grid(r,c):
    edges=[]
    for i in range(r):
        for j in range(c):
            v=i*c+j
            if i+1<r:edges.append((v,v+c))
            if j+1<c:edges.append((v,v+1))
    return csc(r*c,edges)
def graph_checks():
    # Exhaust every simple undirected graph through order4, every permutation.
    total=0;h=sha256()
    for n in range(1,5):
        edges=list(combinations(range(n),2))
        for mask in range(1<<len(edges)):
            x=csc(n,[e for k,e in enumerate(edges)if mask>>k&1]);col=sym_structure(x)
            for perm in permutations(range(n)):
                p,q,kind=order(n,list(perm));L,parent=explicit_clique(col,p,q);check_reach(col,p,q,L,parent)
                lp,lr,ip,pairs=materialize(L,parent)
                h.update(bytes([n,mask&255]));addwords(h,p);addwords(h,lp);addwords(h,lr);addwords(h,parent);addwords(h,ip);addwords(h,flatten(pairs));total+=1
    # Larger random disconnected/asymmetric ordering graphs, deterministic.
    rng=random.Random(138049)
    for i in range(128):
        n=rng.randrange(5,13);edges=[(j,k)for j in range(n)for k in range(j+1,n)if rng.randrange(4)==0]
        x=csc(n,edges);col=sym_structure(x);p=list(range(n));rng.shuffle(p);p,q,kind=order(n,p);L,parent=explicit_clique(col,p,q);check_reach(col,p,q,L,parent)
        lp,lr,ip,pairs=materialize(L,parent);addwords(h,[n]);addwords(h,p);addwords(h,lp);addwords(h,lr);addwords(h,parent);addwords(h,ip);addwords(h,flatten(pairs));total+=1
    return dict(cases=total,sha256=h.hexdigest(),seed=138049)

def cases():
    edges=[(0,1),(0,2),(0,3),(0,4),(1,2)]
    same_a=csc(5,edges);same_b=csc(5,edges[:-1]+[(2,3)])
    cycle=csc(5,[(0,1),(1,2),(2,3),(3,4),(0,4)])
    disconnected=csc(7,[(0,2),(2,4),(1,3),(3,5)])
    tri=csc(3,list(combinations(range(3),2)))
    triangle_cancel=csc(3,list(combinations(range(3),2)),values=[(1,1,0x4000000000000000),(2,2,0x4000000000000000)])
    triangle_value_variant=csc(3,list(combinations(range(3),2)),values=[(1,1,0x4000000000000000),(2,2,0x4000000000000000),(1,2,0x3ff8000000000000),(2,1,0x3ff8000000000000)])
    vals=[('single',diagonal(1),None),('triangle-natural',tri,None),('triangle-provided-cycle',tri,[2,0,1]),('triangle-provided-id',tri,[0,1,2]),('triangle-structural-cancel',triangle_cancel,None),('triangle-value-variant',triangle_value_variant,None),('nonsymmetric-value-pattern',csc(2,[(0,1)],values=[(0,1,0x4000000000000000)]),None),('negative-diag-symbolic',csc(2,[(0,1)],diag_word=NEGONE),None),('same-nnz-fill-a',same_a,None),('same-nnz-fill-b',same_b,None),('cycle-natural',cycle,None),('cycle-non-involution',cycle,[2,4,1,0,3]),('disconnected',disconnected,None),('disconnected-permuted',disconnected,[6,4,1,5,3,2,0]),('grid-natural',grid(3,4),None),('grid-permuted',grid(3,4),[2,5,1,9,6,0,10,4,11,3,7,8])]
    out=[oracle(*t)for t in vals]
    # Source-pattern identity must not be inferred from equal filled structure.
    x,y=out[8]['expected'],out[9]['expected']
    assert x['Lrow']==y['Lrow']and x['Lptr']==y['Lptr']and x['etree']==y['etree']and x['incpairs']==y['incpairs']
    assert x['pattern_digest']!=y['pattern_digest']and x['plan_digest']!=y['plan_digest']
    assert out[4]['expected']['plan_digest']==out[5]['expected']['plan_digest']
    assert out[1]['expected']['plan_digest']!=out[3]['expected']['plan_digest']
    # Invalid canonical authorities: single faults only; test-only raw
    # injection unless genuine public ingress allows the invalid carrier.
    def clone(x):return {k:(v[:]if isinstance(v,list)else v)for k,v in x.items()}
    bad=clone(tri);bad['ptr'][0]=1;out.append(oracle('bad-ptr-first',bad))
    bad=clone(tri);bad['ptr'][1]=7;out.append(oracle('bad-ptr-descending',bad))
    bad=clone(tri);bad['rows'][1]=bad['rows'][0];out.append(oracle('duplicate-row',bad))
    bad=clone(tri);bad['rows'][1],bad['rows'][2]=bad['rows'][2],bad['rows'][1];out.append(oracle('unsorted-row',bad))
    bad=clone(tri);bad['rows'][2]=3;out.append(oracle('out-of-range-row',bad))
    for name,w in [('positive-zero',0),('negative-zero',1<<63),('nan-payload',0x7ff8000000000042),('negative-infinity',0xfff0000000000000)]:
        bad=clone(tri);bad['raw'][4]=w;out.append(oracle(name,bad))
    bad=clone(tri);del bad['rows'][4];del bad['raw'][4];bad['ptr'][2]-=1;bad['ptr'][3]-=1;out.append(oracle('missing-diagonal',bad))
    bad=clone(tri);del bad['rows'][1];del bad['raw'][1];bad['ptr'][1]-=1;bad['ptr'][2]-=1;bad['ptr'][3]-=1;out.append(oracle('missing-mirror',bad))
    for label,p in [('wrong-permutation-length',[0,1]),('duplicate-permutation',[0,1,1]),('out-of-range-permutation',[0,1,3]),('sentinel-permutation',[0,1,SENT])]:out.append(oracle(label,tri,p))
    bad=clone(tri);bad['ptr'][-1]-=1;out.append(oracle('bad-ptr-last',bad))
    out.append(oracle('empty-order',csc(0,[])))
    bad=clone(tri);bad['m']=4;out.append(oracle('rectangular',bad))
    bad=clone(tri);bad['raw'].pop();out.append(oracle('raw-length-mismatch',bad))
    out.append(oracle('finite-minsub-diagonal',csc(1,[],diag_word=1)))
    out.append(oracle('finite-maxsym-pattern',csc(2,[(0,1)],values=[(0,1,0x7fefffffffffffff),(1,0,0xffefffffffffffff)])))
    out.append(oracle('fill-cap-below-diagonal-floor',tri,max_fill=2))
    # Compound priority adversaries, accepted R1 pass order.
    bad=clone(tri);bad['kind']='dense';bad['m']=4;out.append(oracle('priority-type-before-shape',bad,[0],max_fill=0))
    bad=clone(tri);bad['m']=4;bad['raw'].pop();out.append(oracle('priority-shape-before-layout',bad,[0]))
    bad=clone(tri);bad['raw'].pop();bad['ptr'][0]=1;out.append(oracle('priority-layout-before-endpoint',bad,[0]))
    bad=clone(tri);bad['ptr'][0]=1;out.append(oracle('priority-endpoint-before-perm-length',bad,[0],max_fill=0))
    bad=clone(tri);bad['raw'][0]=0;out.append(oracle('priority-perm-length-before-minfill-raw',bad,[0],max_fill=0))
    bad=clone(tri);bad['ptr'][1]=7;bad['rows'][1]=0;bad['raw'][0]=0;out.append(oracle('priority-minfill-before-pointer',bad,max_fill=2))
    out.append(oracle('priority-r1-resident-before-work-pointer',bad,limits={'resident':100,'work':0}))
    out.append(oracle('priority-r1-payload-before-work-pointer',bad,limits={'payload':100,'work':0}))
    out.append(oracle('priority-preflight-work-before-pointer',bad,limits={'work':1024}))
    out.append(oracle('priority-pointer-before-row-raw',bad))
    bad=clone(tri);bad['rows'][4]=bad['rows'][3];bad['raw'][0]=0;out.append(oracle('priority-row-later-before-raw-earlier',bad))
    def remove(x,i,j):
        s=x['ptr'][j]+x['rows'][x['ptr'][j]:x['ptr'][j+1]].index(i)
        del x['rows'][s];del x['raw'][s]
        for k in range(j+1,len(x['ptr'])):x['ptr'][k]-=1
    bad=clone(tri);remove(bad,0,1);bad['raw'][-1]=0;out.append(oracle('priority-raw-before-mirror',bad))
    bad=clone(tri);remove(bad,0,0);remove(bad,0,1);out.append(oracle('priority-mirror-before-same-column-diag',bad))
    bad=csc(3,[],values=[(2,1,ONE)]);remove(bad,0,0);out.append(oracle('priority-earlier-diag-before-later-mirror',bad))
    bad=clone(tri);remove(bad,1,1);out.append(oracle('priority-symmetry-before-perm-value',bad,[0,0,99]))
    out.append(oracle('priority-perm-first-range-before-later-duplicate',tri,[9,1,1]))
    out.append(oracle('priority-perm-first-duplicate-before-later-range',tri,[0,0,9]))
    out.append(oracle('priority-hard-cap-before-noncsc',dict(tri,kind='dense'),[0],limits={'resident':LIMITS['resident']+1,'work':LIMITS['work']+1}))
    out.extend([oracle('star-32-natural',star(32),recipe='star'),oracle('star-32-leaves-first',star(32),list(range(1,32))+[0],recipe='star'),oracle('star-32-one-short',star(32),recipe='star',max_fill=527),oracle('star-512-capped',star(512),compact=True,recipe='star',max_fill=100000),oracle('star-512-leaves-first',star(512),list(range(1,512))+[0],compact=True,recipe='star',max_fill=100000),oracle('star-774',star(774),compact=True,recipe='star'),oracle('star-775-hard-fill',star(775),compact=True,recipe='star'),oracle('star-800-hard-fill',star(800),compact=True,recipe='star'),oracle('diagonal-100k-natural',diagonal(100000),compact=True,recipe='diagonal'),oracle('diagonal-100k-rotated',diagonal(100000),list(range(1,100000))+[0],compact=True,recipe='diagonal')])
    # Expected exact fill counts, including hard resource failures only as
    # predicted by fill arithmetic; final actual work precedence awaits tariff.
    assert out[-10]['expected']['F']==528 and out[-9]['expected']['F']==63
    assert out[-7]['expected']['F']==131328 and out[-6]['expected']['F']==1023
    assert out[-5]['expected']['F']==299925 and out[-4]['expected']['F']==300700 and out[-3]['expected']['F']==320400
    assert out[-2]['expected']['F']==100000 and out[-2]['expected']['U']==0
    return dict(schema='sparse-01a-structural-r1',order_kind=ORDER_KIND,graph_selfcheck=graph_checks(),cases=out)
if __name__=='__main__':
    sys.stdout.buffer.write((json.dumps(cases(),sort_keys=True,separators=(',',':'))+'\n').encode())
