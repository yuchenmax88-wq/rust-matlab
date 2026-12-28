#!/usr/bin/env python3
"""Pure synthetic structural oracle for *proposed* S2 context schema.
No production import, metering or runtime outcomes. Explicit graph union/clique
elimination for small graphs; analytic streaming only for large diagonal.
"""
from hashlib import sha256
from itertools import combinations
import struct,json,sys,random
D_PATTERN=b"nv-context-sparse-pattern-v1\0"
D_PLAN=b"nv-context-sparse-llt-plan-v1\0"
ONE=0x3ff0000000000000
NEG=0xbff0000000000000
TWO=0x4000000000000000
def stream_words(xs,width):
    # xs is an iterator/sequence; at most 8192 words collected.
    from itertools import islice
    it=iter(xs);fmt='I' if width==4 else 'Q'
    while z:=list(islice(it,8192)):
        yield struct.pack('<'+str(len(z))+fmt,*z)
def word_fact(xs,width,aggregate=None,exact=False):
    h=sha256();count=0
    for z in stream_words(xs,width):
        h.update(z);count+=len(z)//width
        if aggregate is not None:aggregate.update(z)
    ret={'length':count,'sha256':h.hexdigest()}
    if exact:ret['words']=list(xs)
    return ret
def pattern(n,M,ptr,rows):
    h=sha256(D_PATTERN+struct.pack('<QQ',n,M))
    p=word_fact(ptr,8,h);r=word_fact(rows,8,h)
    return h.digest(),p,r
def plan_header(n,M,F,U,width,provided,pdigest):
    return D_PLAN+bytes([width,int(provided)])+struct.pack('<QQQ',n,M,F)+U.to_bytes(16,'little')+pdigest
def csc(n,edges,diag=None,mods=()):
    # Source canonical columns from explicit mathematical graph, no adjacency
    # compression, and values do not enter structure digest.
    cols=[{}for _ in range(n)]
    for j in (range(n) if diag is None else diag):cols[j][j]=ONE
    for u,v in edges:
        assert 0<=u<v<n
        cols[u][v]=NEG;cols[v][u]=NEG
    for col,row,word in mods:
        if word is None:cols[col].pop(row,None)
        else:cols[col][row]=word
    ptr=[0];ri=[];values=[]
    for col in cols:
        for i,w in sorted(col.items()):ri.append(i);values.append(w)
        ptr.append(len(ri))
    return n,ptr,ri,values
def semantic_structure(n,ptr,rows):
    cols=[set(rows[ptr[j]:ptr[j+1]])for j in range(n)]
    for j in range(n):
        for slot in range(ptr[j],ptr[j+1]):
            i=rows[slot]
            if i!=j and j not in cols[i]:
                return None,dict(kind='PatternAsymmetry',column=j,row=i,slot=slot)
        if j not in cols[j]:
            # Logical absent diagonal; row was not visited, no fabricated slot.
            return None,dict(kind='MissingDiagonal',column=j,logical_diagonal=j)
    return cols,None
def permutation(n,provided):
    p=list(range(n)) if provided is None else list(provided)
    if len(p)!=n:return None,None,dict(kind='PermutationLength',need=n,actual=len(p))
    q=[None]*n
    for k,x in enumerate(p):
        if not 0<=x<n:return None,None,dict(kind='PermutationRange',index=k,old=x)
        if q[x] is not None:return None,None,dict(kind='PermutationDuplicate',index=k,old=x,previous=q[x])
        q[x]=k
    return p,q,None
def eliminate(cols,p,q):
    # Independent graph edge set, not production ancestor/reach traversal.
    n=len(cols)
    edges={tuple(sorted((q[j],q[i]))) for j,neigh in enumerate(cols) for i in neigh if i!=j}
    L=[]
    for j in range(n):
        adjacent=sorted(b for a,b in edges if a==j)
        assert all(k>j for k in adjacent)
        L.append([j]+adjacent)
        edges={e for e in edges if e[0]!=j}
        edges.update(combinations(adjacent,2))
    return L
def arrays(L,p,q,width):
    n=len(L);sent=(1<<(width*8))-1
    parent=[col[1] if len(col)>1 else sent for col in L]
    lp=[0];lr=[]
    for col in L:lr.extend(col);lp.append(len(lr))
    # Independent incidence by scanning all earlier L columns for each row.
    ip=[0];pairs=[]
    for i in range(n):
        for j in range(i):
            if i in L[j]:
                pairs.extend((j,lp[j]+L[j].index(i)))
        ip.append(len(pairs)//2)
    F=len(lr);U=sum(len(col)*(len(col)-1)//2 for col in L)
    assert len(pairs)==2*(F-n)
    assert sum(len(x) for x in (p,q,lp,lr,ip,pairs))==2*n+2+3*F
    return F,U,{'p':p,'q':q,'etree':parent,'Lptr':lp,'Lrows':lr,'incptr':ip,'pairs':pairs}
def small(label,x,provided=None):
    n,ptr,rows,values=x;M=len(rows);source=dict(n=n,M=M,ptr=ptr,rows=rows,values_raw=values,provided=provided)
    pd,pf,rf=pattern(n,M,ptr,rows)
    out=dict(label=label,source=source,pattern_sha256=pd.hex(),pattern_arrays={'ptr':pf,'rows':rf})
    if n==0:out['semantic_refusal']=dict(kind='Shape');return out
    cols,e=semantic_structure(n,ptr,rows)
    # Fixtures deliberately avoid mixing structural and permutation invalidity.
    p,q,pe=permutation(n,provided)
    assert not(e and pe)
    if e or pe:out['semantic_refusal']=e or pe;return out
    L=eliminate(cols,p,q);out['expected']={}
    for width in (4,8):
        F,U,a=arrays(L,p,q,width)
        h=sha256(plan_header(n,M,F,U,width,provided is not None,pd))
        facts={}
        for k in ('p','q','Lptr','Lrows','incptr','pairs'):
            facts[k]=word_fact(a[k],width,h,True)
        facts['etree']=word_fact(a['etree'],width,exact=True)
        out['expected'][str(width)]=dict(F=F,O=F-n,U=U,plan_sha256=h.hexdigest(),arrays=facts)
    assert out['expected']['4']['F']==out['expected']['8']['F']
    return out
def cases():
    yield small('diagonal_n1',csc(1,[]))
    yield small('diagonal_n7_rotate',csc(7,[]),[2,3,4,5,6,0,1])
    yield small('diagonal_n7_reverse',csc(7,[]),[6,5,4,3,2,1,0])
    # Natural/provided identity structural data equal, digest order byte differs.
    x=csc(7,[(0,1),(1,2),(2,3),(3,4),(4,5),(5,6)])
    yield small('tri_n7_natural',x)
    yield small('tri_n7_identity',x,list(range(7)))
    yield small('tri_n7_noninvolutory',x,[2,5,0,6,1,4,3])
    for b in (1,4):
        n=31;edges=[(i,j)for i in range(n)for j in range(i+1,min(n,i+b+1))]
        yield small(f'band{b}_n31',csc(n,edges))
    star=csc(12,[(0,j)for j in range(1,12)])
    yield small('star_center_first',star)
    yield small('star_center_last',star,[*range(1,12),0])
    yield small('star_center_middle',star,[2,4,6,0,1,3,5,7,8,9,10,11])
    edges=[(0,1),(1,2),(2,3),(0,3),(1,4),(4,5),(2,5),(6,7),(7,8)]
    irregular=csc(10,edges)
    yield small('irregular_components',irregular)
    yield small('irregular_permuted',irregular,[3,8,0,4,1,9,5,7,2,6])
    unequal=csc(10,edges,mods=[(0,1,TWO),(5,2,ONE)])
    yield small('irregular_unequal_mirror_values',unequal)
    # Same M and n distinct pattern.
    yield small('same_count_different_pattern',csc(10,[(0,2),(1,2),(2,3),(0,3),(1,4),(4,5),(2,5),(6,7),(7,8)]))
    rng=random.Random(0x52554154)
    for i in range(12):
        n=5+i%4;edges=[(a,b)for a,b in combinations(range(n),2)if rng.randrange(5)<2]
        p=list(range(n));rng.shuffle(p)
        yield small(f'generated_graph_{i:02}',csc(n,edges),p)
    yield small('empty_shape',csc(0,[]))
    yield small('missing_diag',csc(4,[(0,1)],diag=[0,2,3]))
    yield small('missing_mirror',csc(4,[(0,1),(1,2)],mods=[(1,0,None)]))
    # First column missing diag AND unmatched mirror: mirror checked before end.
    yield small('mirror_before_diag_same_column',csc(4,[(0,1)],diag=[1,2,3],mods=[(1,0,None)]))
    # Earlier missing diagonal beats later unmatched mirror.
    yield small('earlier_diag_before_later_mirror',csc(4,[(1,2)],diag=[1,2,3],mods=[(2,1,None)]))
    yield small('perm_length',csc(4,[]),[0,1,2])
    yield small('perm_range',csc(4,[]),[2,4,1,0])
    yield small('perm_duplicate',csc(4,[]),[2,1,2,0])
    yield small('perm_duplicate_before_later_range',csc(4,[]),[0,0,8,2])
def diagonal(n):
    pd,pf,rf=pattern(n,n,range(n+1),range(n))
    out=dict(label=f'diagonal_{n}',recipe={'n':n,'ptr':'range(n+1)','rows':'range(n)','values_raw':'repeat(2.0,n)','order':'Natural'},pattern_sha256=pd.hex(),source_arrays={'ptr':pf,'rows':rf,'raw':word_fact((TWO for _ in range(n)),8)},expected={})
    for w in (4,8):
        h=sha256(plan_header(n,n,n,0,w,False,pd));sent=(1<<(8*w))-1
        facts={}
        for k,seq in [('p',range(n)),('q',range(n)),('Lptr',range(n+1)),('Lrows',range(n)),('incptr',(0 for _ in range(n+1))),('pairs',())]:
            facts[k]=word_fact(seq,w,h)
        facts['etree']=word_fact((sent for _ in range(n)),w)
        out['expected'][str(w)]=dict(F=n,O=0,U=0,plan_sha256=h.hexdigest(),arrays=facts)
    return out
def main():
    smalls=list(cases())
    assert next(x for x in smalls if x['label']=='irregular_components')['expected']==next(x for x in smalls if x['label']=='irregular_unequal_mirror_values')['expected']
    for x in smalls:
        if 'expected' in x:
            assert x['expected']['4']['plan_sha256']!=x['expected']['8']['plan_sha256']
    big=[diagonal(n)for n in (100001,1000000,10000000)]
    analytic_stars=[dict(n=n,M=3*n-2,center_first_F=n*(n+1)//2,center_first_U=n*(n+1)*(n-1)//6,center_last_F=2*n-1,center_last_U=n-1)for n in (100001,1000000,10000000)]
    out=dict(scope="S2 design pure structural outputs only; proposed digest schema, no context/resource API expectations",small=smalls,large_diagonal=big,analytic_star_math=analytic_stars)
    print(f"small {len(smalls)} semantic success {sum('expected' in x for x in smalls)} refusal {sum('semantic_refusal' in x for x in smalls)} large {len(big)} widths 2",file=sys.stderr)
    sys.stdout.buffer.write((json.dumps(out,sort_keys=True,separators=(',',':'))+'\n').encode('ascii'))
if __name__=='__main__':main()
