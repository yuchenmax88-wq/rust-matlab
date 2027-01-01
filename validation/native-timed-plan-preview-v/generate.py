"""Author genuine Text4 input and independent exact Fraction reference only.
Does not produce any NDJSON solver output."""
from pathlib import Path
from fractions import Fraction as F
import json
D=Path(__file__).parent
knots=[0,8,16,24,32]
triangle=[0,8,0,8,0]
def u(t):
    for i in range(len(knots)-1):
        lo,hi=knots[i:i+2]
        if lo<=t<=hi:
            return F(triangle[i]) + F(t-lo,hi-lo)*(triangle[i+1]-triangle[i])
    raise ValueError(t)
def math(t,p):
    g=F(1,2) if p else F(1)
    a,b=u(t)+2+p,u(t)+1+p
    assert a-b==1
    x=[a,b,a,b,F(0),F(0)]
    drive=[g*a,g*b,g*a,g*b]
    power=2*g*(a*a+b*b)
    # Actual physical topology: both identical-potential cross links have zero
    # current; each C branch fixed differential 1V, each stores 1/2 J.
    return x,drive,g,power
def decimal(v):
    assert v.denominator in (1,2)
    return str(v.numerator) if v.denominator==1 else format(float(v),'.1f')
def program(p):
    d=8 if p else 4
    s=f'{p} {d} {len(knots)}\n[driven]\n'+' '.join(map(str,range(d)))+'\n[knots]\n'+' '.join(f'{t} s' for t in knots)+'\n[amplitudes]\n'
    for t in knots:
        _,drive,g,_=math(t,p)
        s+=' '.join(decimal(v)+' A' for v in drive)
        if p:s+=' '+' '.join(decimal(g)+' S' for _ in range(4))
        s+='\n'
    return s
rows=[(0,'Initial',0)]
for t in range(1,25):
    rows.extend(((t,'BE',(t-1)%2),(t,'Event',t%2)))
assert len(rows)==49
topology='[topology]\n'+''.join(f'I gnd {k}\n' for k in range(4))+''.join(f'G {k} gnd\n' for k in range(4))+'G 0 2\nG 1 3\nC 0 1\nC 2 3\n[parameters]\n'+''.join(f'{k} 99 A\n' for k in range(4))+''.join(f'{k} 1 S\n' for k in range(4,10))+'10 1 F 1 V\n11 1 F 1 V\n'
deck='NVMNATEXT4 4 12 14 2 49 24 6 0\n'+topology+'[programs]\n'+program(0)+program(1)+'[targets]\n'+' '.join(f'{t} s' for t,_,_ in rows)+'\n[methods]\n'+' '.join(m for _,m,_ in rows)+'\n[transitions]\n'+''.join(f'{i} {p}\n' for i,(_,m,p) in enumerate(rows) if m=='Event')+'[guess]\n2 V 1 V 2 V 1 V 0 A 0 A\n[end]\n'
(D/'twentyfour_timed_events.txt').write_text(deck)
ref=[]
for ordinal,(time,method,p) in enumerate(rows):
    x,drive,g,power=math(time,p)
    before=ordinal-1 if method=='Event' else None
    ref.append(dict(ordinal=ordinal,time=time,method=method,program=p,h=1 if method=='BE' else None,values=list(map(str,x)),drive=list(map(str,drive)),g=str(g),power=str(power),stored_capacitor_j='1',before=before))
(D/'reference.json').write_text(json.dumps({'knots':knots,'triangle':triangle,'rows':ref},indent=2)+'\n')
