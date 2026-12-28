"""Independent explicit graph elimination and owner envelope. No E source."""
import json
def model(n,edges,p=None):
    p=list(range(n)) if p is None else p
    q={orig:idx for idx,orig in enumerate(p)}
    a=[set() for _ in range(n)]
    for i,j in edges:
        i,j=q[i],q[j];a[i].add(j);a[j].add(i)
    cols=[]; updates=0
    for k in range(n):
        tails=sorted(i for i in a[k] if i>k)
        cols.append([k]+tails)
        updates+=len(tails)*(len(tails)+1)//2
        # Clique fill, not elimination tree/reach implementation.
        for i in tails:
            for j in tails:
                if i!=j:a[i].add(j)
            a[i].discard(k)
        a[k].clear()
    f=sum(map(len,cols))
    lens=[n]*6+[n+1,f,n+1,2*(f-n)]
    stage_words=[4*n,2*n,n+1+f,n+1+2*(f-n)]
    # Live capacity across sequential stages and mandatory scratch releases.
    live=[4*n,3*n,5*n,6*n+1+f,4*n+1+f,5*n+2+f+2*(f-n),4*n+2+f+2*(f-n)]
    # Expand explicit sequence to avoid conflating one drop with two.
    live=[4*n,3*n,5*n,6*n+1+f,5*n+1+f,4*n+1+f,5*n+2+f+2*(f-n),4*n+2+f+2*(f-n)]
    source_ptr=8*(n+1);source_rows=8*(n+2*len(edges));source_values=source_rows
    # P Q LPtr LRows IncPtr IncPairs
    final_words=sum(lens[i] for i in [0,1,6,7,8,9])
    assert final_words==live[-1]
    return dict(n=n,edges=edges,p=p,F=f,U=updates,columns=cols,lengths=lens,stage_words=stage_words,live_words=live,peak_words=max(live),final_words=final_words,source_bytes=[source_ptr,source_rows,source_values],bytes_by_width={str(w):dict(peak_group=max(live)*w,retained_source_plan=source_ptr+source_rows+final_words*w,stage_requested=[x*w for x in stage_words]) for w in (4,8)})
cases={
 'single':model(1,[]),
 'diag7':model(7,[]),
 'band7':model(7,[(i,i+1) for i in range(6)]),
 'star_center8':model(8,[(0,i) for i in range(1,8)]),
 'star_leaves8':model(8,[(0,i) for i in range(1,8)],list(range(1,8))+[0]),
 'irregular9':model(9,[(0,1),(0,2),(0,4),(1,3),(2,3),(2,5),(3,4),(4,5),(6,7)]),
 'irregular9_reorder':model(9,[(0,1),(0,2),(0,4),(1,3),(2,3),(2,5),(3,4),(4,5),(6,7)],[8,6,7,3,1,0,5,2,4]),
}
# Avoid O(n) Python graph memory for supervised diagonal. Closed form.
for n in (1_000_000,10_000_000):
    f=n; lens=[n]*6+[n+1,f,n+1,0]
    live=[4*n,3*n,5*n,7*n+1,6*n+1,5*n+1,6*n+2,5*n+2]
    cases[f'diag{n}']={'n':n,'F':f,'U':0,'lengths':lens,'stage_words':[4*n,2*n,2*n+1,n+1],'live_words':live,'peak_words':max(live),'final_words':5*n+2,'source_bytes':[8*(n+1),8*n,8*n],'bytes_by_width':{str(w):{'peak_group':max(live)*w,'retained_source_plan':8*(n+1)+8*n+(5*n+2)*w,'stage_requested':[x*w for x in [4*n,2*n,2*n+1,n+1]]} for w in (4,8)}}
print(json.dumps(cases,sort_keys=True,indent=2))
