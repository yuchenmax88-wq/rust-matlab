"""Independent exact rank by Fraction elimination on small represented inputs.
Sufficient certificate outcome independently modeled by recomputed dense row
sets and Fraction upward sums, no product source or engine arithmetic.
Outputs static Rust fixture; no solver output is manufactured."""
from fractions import Fraction as F
from pathlib import Path
from collections import deque
import json,math,random,struct
D=Path(__file__).parent
tiny=math.ldexp(1.,-1074); large=float.fromhex('0x1.fffffffffffffp+1023'); half=math.ldexp(1.,-54)
def bits(x):return struct.unpack('>Q',struct.pack('>d',x))[0]
def rank(a):
    m=[list(map(F,row)) for row in a];n=len(m);r=0
    for j in range(n):
        i=next((k for k in range(r,n) if m[k][j]),None)
        if i is None:continue
        m[r],m[i]=m[i],m[r]
        for k in range(r+1,n):
            if m[k][j]:
                f=m[k][j]/m[r][j]
                for c in range(j,n):m[k][c]-=f*m[r][c]
        r+=1
    return r
def upadd(a,b):
    exact=F(a)+F(b)
    try:r=float(exact)
    except OverflowError:return math.inf
    if math.isinf(r):return r
    return math.nextafter(r,math.inf) if F(r)<exact else r
def model(a):
    n=len(a);C=set(range(n));R=set(range(n));cols=[[(i,a[i][j]) for i in range(n) if a[i][j]] for j in range(n)]
    slots=[0]
    for col in cols:slots.append(slots[-1]+len(col))
    cost=[64]+[8]*n;peeled=strict=reached=0;dominance=False
    def done(code,row=None,col=None,slot=None):
        return dict(code=code,row=row,col=col,slot=slot,peeled=peeled,remaining=n-peeled,strict=strict,reached=reached,dominance=dominance,work=sum(cost),actions=len(cost))
    for j,col in enumerate(cols):
        cost.append(4)
        if not col:return done('EmptyColumn',col=j)
        cost.extend([4]*len(col))
    degree=lambda i:sum(bool(a[i][j]) for j in C)
    q=deque()
    for i in range(n):
        cost.append(4)
        if degree(i)==0:return done('EmptyRow',row=i)
        if degree(i)==1:q.append(i)
    while q:
        i=q.popleft();cost.append(8)
        assert i in R and degree(i)==1
        j=next(j for j in C if a[i][j])
        R.remove(i);C.remove(j);cost.append(4)
        for k,(l,_) in enumerate(cols[j]):
            cost.append(8)
            if l not in R:continue
            d=degree(l)
            if not d:return done('ReducedEmptyRow',row=l,col=j,slot=slots[j]+k)
            if d==1:q.append(l)
        peeled+=1
    if not R:return done('Singleton')
    for i in range(n):
        cost.append(4)
        if (i in R)!=(i in C):return done('ActiveSetMismatch',row=i)
    dominance=True;cost.extend([2]*n);diag=[0.]*n;off=[0.]*n
    for j,col in enumerate(cols):
        cost.append(4)
        if j not in C:continue
        for k,(i,v) in enumerate(col):
            cost.append(8)
            if i not in R:continue
            if i==j:diag[i]=abs(v)
            else:
                off[i]=upadd(off[i],abs(v))
                if not math.isfinite(off[i]):return done('DominanceBoundOverflow',row=i,col=j,slot=slots[j]+k)
    q=deque();marks=set()
    for i in range(n):
        cost.append(4)
        if i not in R:continue
        if not diag[i]:return done('MissingDiagonal',row=i)
        if diag[i]<off[i]:return done('NotWeaklyDominant',row=i)
        if diag[i]>off[i]:
            q.append(i);marks.add(i);strict+=1;reached+=1
    while q:
        j=q.popleft();cost.append(4)
        for i,_ in cols[j]:
            cost.append(4)
            if i in R and i not in marks:
                marks.add(i);q.append(i);reached+=1
    for i in range(n):
        cost.append(4)
        if i in R and i not in marks:return done('UnreachableStrictRow',row=i)
    return done('WeaklyChainedDominant')
cases=[
('scalar_tiny',[[tiny]]),
('empty_column',[[1,0],[2,0]]),
('empty_row',[[1,2,3],[0,0,0],[4,5,6]]),
('reduced_empty',[[1,0,0],[2,0,0],[0,1,1]]),
('permuted_singleton',[[0,0,tiny],[-large,0,0],[0,-2,0]]),
('lower_triangular',[[1,0,0],[-2,1,0],[0,3,1]]),
('active_set_mismatch',[[0,1,0],[2,0,1],[1,0,2]]),
('missing_diagonal',[[0,1,1],[1,0,1],[1,1,0]]),
('not_dominant',[[1,2],[3,4]]),
('directed_wcdd',[[1,-1,0,0],[0,1,-1,0],[0,0,1,-1],[0,0,-.5,1]]),
('wrong_direction_nonsingular',[[1,1,0],[1,-1,0],[1,0,2]]),
('wrong_direction_singular',[[1,-1,0],[-1,1,0],[-1,0,2]]),
('floating_laplacian',[[1,-1],[-1,1]]),
('subnormal_wcdd',[[2*tiny,-tiny],[-tiny,tiny]]),
('max_wcdd',[[large,-large/2],[-large/2,large]]),
('outward_overflow',[[large,large,tiny],[1,1,0],[0,1,1]]),
('conservative_round_up',[[.5+2**-53,.5,half,half],[1,2,0,0],[1,0,2,0],[1,0,0,2]]),
('signed_offdiag_no_cancel',[[.5,1,-1],[1,2,0],[1,0,2]]),
('exact_dyadic_dominance',[[1,.5,-.5],[1,2,0],[1,0,-2]]),
('mixed_peel_wcdd',[[1,0,0],[1,2,-1],[0,-1,1]]),
('multiple_components',[[2,-1,0,0],[-1,1,0,0],[0,0,1,1],[0,0,1,-1]]),
('zero_matrix',[[0,0],[0,0]])
]
rng=random.Random(0xC5C0A11)
choices=[-4,-2,-1,-.5,0,0,0,.5,1,2,4]
for k in range(96):
    n=1+k%6
    cases.append((f'dyadic_{k:02}',[[rng.choice(choices) for _ in range(n)]for _ in range(n)]))
out=[]
for name,a in cases:
    a=[list(map(float,row)) for row in a];n=len(a);r=rank(a);m=model(a)
    if m['code'] in ('Singleton','WeaklyChainedDominant'):assert r==n,(name,r,m)
    if m['code'] in ('EmptyColumn','EmptyRow','ReducedEmptyRow'):assert r<n,(name,r,m)
    ptr=[0];rows=[];vals=[]
    for j in range(n):
        for i in range(n):
            if a[i][j]:
                rows.append(i);vals.append(bits(a[i][j]))
        ptr.append(len(rows))
    out.append(dict(name=name,n=n,rank=r,ptr=ptr,rows=rows,bits=vals,**m))
(D/'reference.json').write_text(json.dumps(out,indent=2)+'\n')
def option(x):return 'None' if x is None else f'Some({x})'
def slice_(v,hex_=False):return '&['+','.join(f'0x{x:016x}' if hex_ else str(x) for x in v)+']'
lines=['// Independent data generated by exact represented Fraction oracle.','const CASES: &[Case] = &[']
for c in out:
    fields=[f'name:"{c["name"]}"',f'n:{c["n"]}',f'rank:{c["rank"]}',f'ptr:{slice_(c["ptr"])}',f'rows:{slice_(c["rows"])}',f'bits:{slice_(c["bits"],True)}',f'code:"{c["code"]}"',f'row:{option(c["row"])}',f'col:{option(c["col"])}',f'slot:{option(c["slot"])}']
    fields.extend(f'{k}:{c[k]}' for k in ['peeled','remaining','strict','reached','work','actions'])
    fields.append('dominance:'+str(c['dominance']).lower())
    lines.append('Case{'+','.join(fields)+'},')
lines.append('];')
(D/'reference.rs').write_text('\n'.join(lines)+'\n')
from collections import Counter
print('Independent exact cases',len(out),Counter(c['code'] for c in out))
for c in out[:22]:print(c['name'],c['rank'],c['code'],c['peeled'],c['strict'],c['reached'],c['work'],c['actions'],c['row'],c['col'],c['slot'])
