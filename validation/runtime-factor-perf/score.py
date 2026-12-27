#!/usr/bin/env python3
"""Independent strict A04-01b raw evidence scorer. No timing retuning."""
import argparse, hashlib, json, math, struct
from fractions import Fraction as F
from functools import lru_cache
from pathlib import Path
MASK=(1<<64)-1; SEED=0x4E565F4130343031
TAGS={'refactor-reuse':(1,'R','F'),'reuse-matrix':(2,'F','M'),'warm-matrix':(3,'W','WM')}
ARMS=('R','F','M','W','WM')
def require(ok,msg):
    if not ok:raise ValueError(msg)
def sha(x):return hashlib.sha256(x).hexdigest()
def rat(x):return [x.numerator,x.denominator]
def rnext(x):
    x^=(x<<13)&MASK;x^=x>>7;x^=(x<<17)&MASK;return x&MASK
def seed(n,p,t):return SEED^(n<<32)^(p<<8)^t
def rathex(x):return f'{x:016x}'
def order(n,p,t):
    a=['AB']*16+['BA']*15;x=seed(n,p,t)
    for i in range(30,0,-1):
        x=rnext(x);j=x%(i+1);a[i],a[j]=a[j],a[i]
    return a
def ceil(a,b):return (a+b-1)//b
def readrows(path):
    lines=path.read_text().splitlines()
    rows=[json.loads(x) for x in lines]
    require(all(isinstance(x,dict) and x.get('schema')==1 for x in rows),f'bad schema {path}')
    return rows
@lru_cache(None)
def checksum(raw,groups):
    x=0xcbf29ce484222325
    for _ in range(groups):
        for b in raw:x=((x^b)*0x100000001b3)&MASK
    return rathex(x)
def f64(raw):
    require(len(raw)%8==0,'unaligned f64')
    return [x[0] for x in struct.iter_unpack('<d',raw)]
def exact_residual(m,files,raw):
    n,p=m['n'],m['p']
    A=f64(files['a.f64le']);B=f64(files['b.f64le']);X=f64(files['x-known.f64le']);out=f64(raw)
    require(len(A)==n*n and len(B)==len(X)==len(out)==n*p and all(math.isfinite(v) for v in out),'bad raw shape')
    # Actual raw f64 input numerators, independently verify known exact system.
    ai=[[int(A[i+j*n]*4096) for j in range(n)] for i in range(n)]
    require(all(F(ai[i][j],4096)==F(A[i+j*n]) for i in range(n) for j in range(n)),'A not exact dyadic fixture')
    delta=F(*m['delta']);anorm=F(*m['anorm'])
    # Q is inverse cyclic row permutation of A. Compute actual delta, norm,
    # and rational known residual from raw data, not trust producer medians.
    q=ai[-1:]+ai[:-1]
    require(delta==F(min(abs(q[i][i])-sum(abs(q[i][k]) for k in range(n) if k!=i) for i in range(n)),4096) and delta>0,'bad delta')
    require(anorm==F(max(sum(map(abs,row)) for row in ai),4096),'bad norm')
    eta_cap=F(64*n,1<<52);forward_cap=F(128*n,1<<52)*anorm/delta
    require(eta_cap==F(*m['eta_cap']) and forward_cap==F(*m['forward_cap']),'bad fixed tolerances')
    em=F(0);fm=F(0)
    for j in range(p):
        known=[int(x*8) for x in X[j*n:(j+1)*n]]
        require(all(F(z,8)==F(x) for z,x in zip(known,X[j*n:(j+1)*n])),'known X not exact')
        require(all(F(sum(ai[i][k]*known[k] for k in range(n)),32768)==F(B[i+j*n])for i in range(n)),'bad known RHS')
        ratios=[v.as_integer_ratio()for v in out[j*n:(j+1)*n]]
        D=max(d for _,d in ratios);wide=[x*(D//d)for x,d in ratios]
        residual=max(abs(F(sum(ai[i][k]*wide[k] for k in range(n)),4096*D)-F(B[i+j*n]))for i in range(n))
        xnorm=max(abs(F(x,d))for x,d in ratios);bnorm=max(abs(F(x))for x in B[j*n:(j+1)*n])
        knorm=F(max(map(abs,known)),8)
        err=max(abs(F(x,d)-F(y,8))for (x,d),y in zip(ratios,known))
        denominator=anorm*xnorm+bnorm
        eta=residual/denominator if denominator else F(0) if not residual else None
        forward=err/max(F(1),knorm)
        require(eta is not None and eta<=eta_cap and forward<=forward_cap and err<=residual/delta,f'exact residual/forward gate col {j}')
        em=max(em,eta);fm=max(fm,forward)
    return {'eta_max':rat(em),'forward_max':rat(fm),'eta_cap':rat(eta_cap),'forward_cap':rat(forward_cap)}
def check_row(m,raw,r,arm,groups,kind):
    n,p=m['n'],m['p']
    require(r['workload']==m['label'] and r['arm']==arm and r['N']==groups,'wrong workload/arm/N')
    warm=arm in ('W','WM');multi=arm in ('M','WM')
    if kind in ('factor-only','warm_setup'):nf,ns,nlanes=1,0,0
    else:nf=groups*(p if arm=='R' else 0 if warm else 1);ns=groups*(1 if multi else p);nlanes=groups*n*p
    fk=m['factor_quote'];sq=m['multi_quote'] if multi else m['single_quote']
    fc=m['factor_counts'];sc=m['multi_counts'] if multi else m['single_counts']
    require(r['factors']==nf and r['solves']==ns and r['lanes']==nlanes,'actual invocation/lanes')
    require(r['factor_counts']=={k:v*nf for k,v in fc.items()},'actual factor counters')
    require(r['solve_counts']=={k:v*ns for k,v in sc.items()},'actual solve counters')
    require(r['factor_work']==nf*fk['work'] and r['solve_work']==ns*sq['work'],'actual work sum')
    require(r['factor_peak']==(fk['resident_bytes'] if nf else 0) and r['solve_peak']==(sq['resident_bytes']if ns else 0),'actual numeric peak')
    require(r['factor_sha256']==m['factor_digest'] and r['expected_X_sha256']==m['files']['x-ordinary.f64le']['sha256'],'actual factor identity/frozen output digest')
    require(r['raw_checksum']==checksum(raw,groups if nlanes else 0),'actual complete raw checksum')
    times=[r[x]for x in ('factor_ns','solve_ns','drop_ns','total_ns','wall_ns')]
    require(all(isinstance(x,int)and x>=0 for x in times)and sum(times[:3])==times[3],'timer identity')
    if kind in ('warmup','fixed_warmup','correctness'):require(times==[0]*5,'untimed warmup/correctness')
    elif kind not in ('factor-only','warm_setup'):require(times[4]>=times[3],'outer wall smaller than included ops')
def data_check(d,entry):
    mraw=(d/'manifest.json').read_bytes();require(sha(mraw)==entry['manifest_sha256'],'manifest digest')
    m=json.loads(mraw);require(m['label']==entry['label'],'manifest name')
    require(sha((d/'contract.tsv').read_bytes())==m['contract_tsv_sha256']==entry['contract_tsv_sha256'],'contract digest')
    files={k:(d/k).read_bytes()for k in m['files']}
    for k,v in files.items():require({'bytes':len(v),'sha256':sha(v)}==m['files'][k],f'file digest {k}')
    return m,files
def correctness(m,files,folder):
    raw=files['x-ordinary.f64le'];rows=readrows(folder/'correctness.jsonl')
    require([r['arm']for r in rows if r['phase']=='correctness']==list(ARMS),'missing/order correctness arms')
    warm=[r for r in rows if r['phase']=='warm_setup']
    require(len(warm)==1 and len(rows)==6,'correctness factor setup count')
    check_row(m,raw,warm[0],'W',1,'warm_setup')
    out={}
    for row in rows:
        if row['phase']!='correctness':continue
        arm=row['arm'];check_row(m,raw,row,arm,1,'correctness')
        actual=(folder/'correctness'/f'{arm}.f64le').read_bytes()
        require(actual==raw,'actual raw X not equal frozen independent ordinary result')
        out[arm]=exact_residual(m,files,actual)
    return {'status':'GO','arms':out}
def p95(xs):return sorted(xs)[29]
def med31(xs):return sorted(xs)[15]
def bootstrap(ratios,seedval):
    x=seedval^0x9E3779B97F4A7C15;v=[]
    for _ in range(10_000):
        z=[]
        for _ in range(31):x=rnext(x);z.append(ratios[x%31])
        v.append(med31(z))
    v.sort();return v[249],v[9749]
def pairs(m,raw,rows,phase,tag,ab,n,orders):
    a,b=ab
    xs=[r for r in rows if r['phase']==phase]
    require(len(xs)==len(orders)*2,f'{phase} row count')
    out=[]
    for i,o in enumerate(orders):
        rr=xs[2*i:2*i+2];arms=[a,b]if o=='AB'else[b,a]
        require([r['arm']for r in rr]==arms and all(r['order']==o and r['pair']==i for r in rr),f'{phase} pair order/index')
        for r in rr:check_row(m,raw,r,r['arm'],n,phase)
        by={r['arm']:r['total_ns']for r in rr}
        out.append((by[a],by[b]))
    return out
def score(m,files,folder,comparison,environment_hold):
    raw=files['x-ordinary.f64le'];rows=readrows(folder/f'{comparison}.jsonl')
    n,p=m['n'],m['p'];tag,a,b=TAGS[comparison]
    require(all(r['workload']==m['label']and r['comparison']==comparison for r in rows),'mismatched row')
    allowed={'warm_setup','warmup','calibration','feasibility','fixed_warmup','measure'}
    require(all(r['phase']in allowed for r in rows),'unexpected row phase')
    warm=[r for r in rows if r['phase']=='warm_setup']
    require(len(warm)==int(a=='W'),'warm factor count')
    if warm:check_row(m,raw,warm[0],'W',1,'warm_setup')
    ord5=['AB','BA','AB','BA','AB']
    pairs(m,raw,rows,'warmup',tag,(a,b),1,ord5)
    cal=pairs(m,raw,rows,'calibration',tag,(a,b),1,ord5)
    ma,mb=(sorted(x[i]for x in cal)[2]for i in (0,1));fast=min(ma,mb);slow=max(ma,mb)
    fs=[r for r in rows if r['phase']=='feasibility'];require(len(fs)==1,'feasibility row')
    f=fs[0]
    if fast==0:
        require(f['status']=='HOLD_ZERO_TIMER'and not any(r['phase']in ('measure','fixed_warmup')for r in rows),'bad zero timing HOLD')
        return {'status':'HOLD_ZERO_TIMER','pilot_medians_ns':[ma,mb]}
    N=min(512,max(1,ceil(200_000_000,slow),ceil(20_000_000,fast)))
    require(f['N']==N and [f['median_A_pilot_ns'],f['median_B_pilot_ns']]==[ma,mb] and f['predicted_slow_ns']==N*slow and f['predicted_fast_ns']==N*fast,'calibration formula')
    feasible=N*slow<=3_000_000_000 and N*fast>=20_000_000
    if not feasible:
        require(f['status']=='HOLD_PRECISION_OR_COST'and not any(r['phase']in ('measure','fixed_warmup')for r in rows),'bad feasibility HOLD')
        return {'status':'HOLD_PRECISION_OR_COST','N':N,'pilot_medians_ns':[ma,mb]}
    require(f['status']=='GO','false feasibility')
    pairs(m,raw,rows,'fixed_warmup',tag,(a,b),N,ord5)
    expected_order=order(n,p,tag)
    data=pairs(m,raw,rows,'measure',tag,(a,b),N,expected_order)
    # Explicit global phase order: no cross-round trimming or accepted retry.
    require([r['phase']for r in rows]==(['warm_setup']if warm else [])+['warmup']*10+['calibration']*10+['feasibility']+['fixed_warmup']*10+['measure']*62,'logged phase ordering')
    if any(x==0 or y==0 for x,y in data):return {'status':'HOLD_ZERO_MEASURED','N':N,'raw_pairs_ns':data}
    ratios=[F(x,y)for x,y in data];ratio=med31(ratios)
    lo,hi=bootstrap(ratios,seed(n,p,tag))
    a95=p95([F(x,N)for x,y in data]);b95=p95([F(y,N)for x,y in data])
    am=med31([F(x,N)for x,y in data]);bm=med31([F(y,N)for x,y in data])
    floor=med31([x for x,y in data])>=20_000_000 and med31([y for x,y in data])>=20_000_000
    tail=b95<=F(105,100)*a95
    meets=ratio>=2 and lo>=F(3,2) and tail if tag==1 else ratio>=F(103,100)and lo>=F(103,100)and tail
    status='DESCRIPTIVE_SMALL'if n==32 else 'HOLD_ENVIRONMENT'if environment_hold else 'HOLD_PRECISION'if not floor else 'GO_SCOPED_GAIN'if meets else 'HOLD_GAIN'
    return {'status':status,'N':N,'pilot_medians_ns':[ma,mb],'raw_pairs_ns':data,'order':expected_order,'paired_ratio':rat(ratio),'ratio_decimal':float(ratio),'bootstrap95':[rat(lo),rat(hi)],'median_group_ns':[rat(am),rat(bm)],'p95_group_ns':[rat(a95),rat(b95)],'precision_floor':floor,'tail_guard':tail}
def factor_only(m,files,folder):
    raw=files['x-ordinary.f64le'];rows=readrows(folder/'factor-only.jsonl')
    require(len(rows)==31 and [r['pair']for r in rows]==list(range(31)) and all(r['comparison']=='factor-only'and r['phase']=='measure'for r in rows),'factor-only sample count')
    for r in rows:check_row(m,raw,r,'F',1,'factor-only')
    return {'median_ns':med31([r['total_ns']for r in rows]),'raw_ns':[r['total_ns']for r in rows]}
def cpu_group_rule(scores):
    # Same K all recorded arms, based solely on frozen calibration medians.
    med=[v for s in scores.values()for v in s.get('pilot_medians_ns',[]) if v>0]
    require(len(med)==6,'CPU group calibration unavailable')
    fast=min(med);slow=max(med);K=min(512,max(8,ceil(1_000_000_000,fast)))
    if K*slow>20_000_000_000:K=min(K,max(8,20_000_000_000//slow))
    return {'groups':K,'feasible':K*slow<=20_000_000_000,'predicted_fast_ns':K*fast,'predicted_slow_ns':K*slow}
def main():
    p=argparse.ArgumentParser();p.add_argument('--data',type=Path,required=True);p.add_argument('--results',type=Path,required=True);p.add_argument('--out',type=Path,required=True);p.add_argument('--environment-hold',default='');p.add_argument('--correctness-only',action='store_true');o=p.parse_args()
    idx=json.loads((o.data/'index.json').read_text())
    require([x['label']for x in idx['workloads']]==['n32-p1','n128-p8','n256-p16'],'unexpected workload set')
    report={'schema':1,'environment_hold_reason':o.environment_hold,'workloads':{}}
    for item in idx['workloads']:
        label=item['label'];m,files=data_check(o.data/label,item);folder=o.results/label
        entry={'correctness':correctness(m,files,folder)}
        if not o.correctness_only:
            entry['comparisons']={k:score(m,files,folder,k,o.environment_hold)for k in TAGS}
            entry['factor_only']=factor_only(m,files,folder)
            entry['cpu_group_rule']=cpu_group_rule(entry['comparisons'])
        report['workloads'][label]=entry
    require(not o.out.exists(),'refuse overwrite report')
    o.out.write_text(json.dumps(report,sort_keys=True,indent=2)+'\n')
    for label,entry in report['workloads'].items():
        print(label,entry['correctness']['status'],{k:(v['status'],v.get('ratio_decimal'))for k,v in entry.get('comparisons',{}).items()})
if __name__=='__main__':main()
