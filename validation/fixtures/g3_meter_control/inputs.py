"""Finite synthetic input family only. No solver and no candidate imports."""
from decimal import Decimal
from pathlib import Path
CASES=['shared','reverse-meter','split-reference','reverse-output','standalone']
def files(c,n=1024,perm=False):
    dt=Decimal(1)/(256*n);rev={256:3,512:2,1024:1}[n]
    deck=['ruat-physics 2',f'time {dt} s 0.00390625 s','ground Z',*['node '+k for k in ['K','S','W','X','Y']]]
    a,b=('Z','X') if c=='reverse-meter' else ('X','Z')
    f,g=('Y','Z') if c=='reverse-output' else ('Z','Y');p,q=('Z','W') if c=='reverse-output' else ('W','Z')
    inp='M2' if c=='split-reference' else 'M';sa,sb=('K','Z') if inp=='M2' else (a,b)
    map_=['ruat-mixed-bindings 3','profile native-oriented-with-meters','solver native-unified-default','ground Z','nodes K S W X Y',f'current-meter M {a} {b}','current-meter M2 K Z'];rows=['id\trevision\tvalue\tunit\treview\tsource\tconditions']
    def pin(key,id,val,unit,rev=1):map_.append(f'{key} {id}@{rev}');rows.append(f'{id}\t{rev}\t{val}\t{unit}\tdemo\tclosed-form-meter-RC\tIdeal through-meter; signed synthetic terminals')
    pin('clock:step','step',dt,'s',rev);pin('clock:end','end','.00390625','s')
    dev=['voltage-sine VS S Z .5 V .75 V 125 Hz -90 deg','resistor Feed S X 200 ohm',f'current-sensor M {a} {b}','current Pump Z K 0.002 A','current-sensor M2 K Z','resistor Rw W Z 600 ohm','resistor Ry Y Z 400 ohm','capacitor Cy Y Z .000025 F .09 V']
    for z in [('VS:S:Z:voltage-sine:offset','offset','.5','V'),('VS:S:Z:voltage-sine:peak','peak','.75','V'),('VS:S:Z:voltage-sine:frequency','rate',125,'Hz'),('VS:S:Z:voltage-sine:phase','phase',-90,'deg'),('Feed:S:X:resistance','feed',200,'ohm'),('Pump:Z:K:dc-current','ii','.002','A'),('Rw:W:Z:resistance','rw',600,'ohm'),('Ry:Y:Z:resistance','ry',400,'ohm'),('Cy:Y:Z:capacitance','cy','.000025','F'),('Cy:Y:Z:initial-voltage','ic','.09','V')]:pin(*z)
    if c!='standalone':
        dev+=[f'current-controlled-current F {f} {g} {inp} -1.25 1',f'current-controlled-voltage H {p} {q} M -300 ohm']
        pin(f'F:{f}:{g}:meter:{inp}:{sa}:{sb}:current-gain','gain','-1.25','1')
        pin(f'H:{p}:{q}:meter:M:{a}:{b}:transresistance','trans','-300','V/A')
    deck+=list(reversed(dev)) if perm else dev
    return tuple('\n'.join(s)+'\n' for s in [rows,deck,map_])
if __name__=='__main__':
    root=Path(__file__).resolve().parent
    for path,obj in zip(['meter.tsv','meter.physics','meter.lock'],files('shared')):(root/path).write_text(obj)
