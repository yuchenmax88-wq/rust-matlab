"""Independent Fraction oracle for the exact discrete V/R/L fixture."""
import json
from fractions import Fraction as Q

def trial(target, guard_index, threshold):
    h=Q(target)
    ts=[Q(0),h/2,h]
    xs=[[Q(1),Q(-2),Q(1)]]
    for t in ts[1:]:
        v=1+8*t
        i=xs[-1][2]+h/2*v
        xs.append([v,-v-i,i])
    v=1+8*h
    i=1+h*v
    coarse=[v,-v-i,i]
    crossing=next((i for i in range(2) if xs[i][guard_index]<Q(threshold)<=xs[i+1][guard_index]),None)
    return dict(times=ts, states=xs, coarse=coarse,error=abs(coarse[2]-xs[-1][2]),crossing=crossing,width=h/2)

cases={
    'V1':[trial('1/8',0,'2')],
    'V2':[trial('1/8',0,'3/2'),trial('1/16',0,'3/2')],
    'V3':[trial('1/2',2,'27/16'),trial('1/4',2,'27/16')],
}
assert cases['V1'][0]['crossing']==1
assert cases['V2'][0]['crossing']==0 and cases['V2'][1]['crossing']==1
assert cases['V2'][0]['states'][1][2]==Q(140,128)
assert cases['V2'][1]['states'][2][2]==Q(139,128)
assert cases['V3'][0]['crossing']==0 and cases['V3'][1]['crossing'] is None
def enc(x):
    if isinstance(x,Q): return str(x)
    if isinstance(x,list): return [enc(y) for y in x]
    if isinstance(x,dict): return {k:enc(y) for k,y in x.items()}
    return x
print(json.dumps(enc(cases),indent=2,sort_keys=True))
