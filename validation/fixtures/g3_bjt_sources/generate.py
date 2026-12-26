"""Author finite synthetic engineering inputs; independent Ebers–Moll + bracketed base KCL oracle.
Generate the numeric oracle using only mpmath; no simulator or candidate is opened.
"""
import csv, hashlib, io, json, sys
from pathlib import Path
from decimal import Decimal
D=Path(__file__).resolve().parent
BASE={'C':'.85','E':'.1','S':'.75'}
FIRST=('Q','C','B','E','1e-12','.026','.985','.60',64)
SECOND=('Q2','C','B','E','2e-13','.028','.96','.35',48)
CASES=['forward','saturation','reverse-pins','cutoff','common-mode','parallel','sweep']
def config(case):
    v=BASE.copy(); dev=[FIRST]
    if case=='saturation':v['C']='.17'
    if case=='reverse-pins':dev=[('Q','E','B','C',*FIRST[4:])]
    if case=='cutoff':v['S']='.05'
    if case=='common-mode':v={k:str(Decimal(x)+Decimal('.375')) for k,x in v.items()}
    if case=='parallel':dev.append(SECOND)
    return v,dev
def files(case,perm=False):
    v,ds=config(case);n=128 if case=='sweep' else 4
    deck=['ruat-physics 2',f'time {Decimal(1)/(256*n)} s 0.00390625 s','ground Z','node B','node C','node E','node S']
    rows=[];maps=['ruat-mixed-bindings 2','profile native-oriented-scalars','solver native-unified-default','ground Z','nodes B C E S']
    def pin(field,id,val,unit):rows.append([id, '1',str(val),unit,'demo','analytic-NPN-bias','synthetic SI; currents enter C/B/E']);maps.append(f'{field} {id}@1')
    pin('clock:step','step',str(Decimal(1)/(256*n)),'s');pin('clock:end','end','.00390625','s')
    parts=[]
    for node in ['C','E','S']:
        if node=='S' and case=='sweep':
            parts+=['voltage-sine Bias S Z .75 V .12 V 128 Hz -90 deg']
            for role,x,u in [('offset','.75','V'),('peak','.12','V'),('frequency','128','Hz'),('phase','-90','deg')]:pin('Bias:S:Z:voltage-sine:'+role,'bias'+role,x,u)
        else:
            parts+=[f'voltage V{node} {node} Z {v[node]} V'];pin(f'V{node}:{node}:Z:dc-voltage','rail'+node,v[node],'V')
    parts+=['resistor RB S B 10000 ohm'];pin('RB:S:B:resistance','rb','10000','ohm')
    for label,c,b,e,iss,vt,af,ar,lim in ds:
        budget='' if label=='Q' else f' max-iterations {lim}'
        parts+=[f'bjt-npn {label} {c} {b} {e} {iss} A {vt} V {af} 1 {ar} 1'+budget]
        for role,id,x,u in [('saturation-current','is',iss,'A'),('thermal-voltage','vt',vt,'V'),('alpha-forward','af',af,'1'),('alpha-reverse','ar',ar,'1'),('max-newton-iterations','budget',lim,'1')]:
            pin(f'{label}:{c}:{b}:{e}:npn:{role}',label+id,x,u)
    deck+=list(reversed(parts)) if perm else parts
    db='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'+''.join('\t'.join(r)+'\n' for r in rows)
    return db,'\n'.join(deck)+'\n','\n'.join(maps)+'\n'
def reference(case,mp,prec):
    mp.mp.dps=prec;M=mp.mpf;vals,ds=config(case);rails={k:M(x) for k,x in vals.items()}
    n=128 if case=='sweep' else 4;RB=M(10000);step=1/M(256*n)
    def one(i):
        t=i*step;s=M('.75')+M('.12')*mp.sin(2*mp.pi*128*t-mp.pi/2) if case=='sweep' else rails['S']
        def pins(d,b):
            _,c,_,e,iss,vt,af,ar,_=d
            f=M(iss)*mp.expm1((b-rails[e])/M(vt));r=M(iss)*mp.expm1((b-rails[c])/M(vt))
            ic=f-r/M(ar);ie=r-f/M(af);ib=-ic-ie
            p=(rails[c]-rails[e])*ic+(b-rails[e])*ib
            return ic,ib,ie,p
        def fun(b):return (b-s)/RB+sum(pins(d,b)[1] for d in ds)
        lo=M(-1);hi=M(2);assert fun(lo)<0<fun(hi)
        for _ in range(int(prec*3.4)+4):
            mid=(lo+hi)/2
            if fun(mid)>0:hi=mid
            else:lo=mid
        b=(lo+hi)/2;out={'t':t,**{'V'+k:v for k,v in {'B':b,'S':s,'E':rails['E'],'C':rails['C']}.items()},'I_RB':(s-b)/RB}
        railCurr={'C':M(0),'E':M(0),'S':-out['I_RB']};qb=M(0)
        for d in ds:
            nm,c,_,e=d[:4];ic,ib,ie,p=pins(d,b);railCurr[c]-=ic;railCurr[e]-=ie;qb+=p
            out.update({nm+'_'+k:x for k,x in [('IC',ic),('IB',ib),('IE',ie),('P',p),('VCE',rails[c]-rails[e]),('VBE',b-rails[e])]})
        out['P_bjt']=qb;out['P_resistor']=out['I_RB']**2*RB
        out['P_source_delivered']=-sum({'C':rails['C'],'E':rails['E'],'S':s}[k]*v for k,v in railCurr.items())
        for k,val in railCurr.items():out['I_rail'+k]=val
        assert abs(out['P_source_delivered']-out['P_bjt']-out['P_resistor'])<10**(-prec//2)
        return out
    return [one(i) for i in range(n+1)]
if __name__=='__main__':
    import mpmath as mp
    output={};directory=D
    for case in CASES:
        first=reference(case,mp,52);second=reference(case,mp,77)
        assert max(abs(a[k]-b[k]) for a,b in zip(first,second) for k in a)<mp.mpf('1e-45')
        output[case]=[{k:mp.nstr(v,48) for k,v in r.items()} for r in second]
    (directory/'reference.json').write_text(json.dumps(output,sort_keys=True,separators=(',',':'))+'\n')
    for name,raw in zip(['bias.tsv','bias.physics','bias.lock'],files('forward')):(directory/name).write_text(raw)
