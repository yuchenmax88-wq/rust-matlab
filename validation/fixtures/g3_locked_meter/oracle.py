"""Generate synthetic source inputs and references independently of RUAT."""
from fractions import Fraction as Q
from pathlib import Path
import csv,sys
O=Path(sys.argv[1]);O.mkdir()
H='id\trevision\tvalue\tunit\treview\tsource\tconditions\treviewer\tevidence\n'
base=Q(2)**30;h=Q(1,1024)
db=H+'Meter\t4\t1073741824\tJ\treviewed\tSynthetic integrator offset\tvirtual energy meter\tExample\tdeclared offset\n'
model='ruat 1\nstep 0.0009765625 1024\nuse offset base\nuse P drive\nstate E 1073741824 J\nrate E = P\nlet change = E-offset\ntrace E J\ntrace change J\ntrace P W\n'
for rev,p in [(7,Q(1,2**14)),(8,Q(3,2**14))]:
    name='rev'+str(rev)
    db+=f'Drive\t{rev}\t{float(p if rev==7 else p*1000)}\t{"W" if rev==7 else "mW"}\tpending\tSynthetic revision {rev}\tconstant drive setting {rev}\t\t\n'
    for tag,expected in [('',p),('.false',0 if rev==7 else Q(1,4096))]:
        (O/(name+tag+'.model')).write_text(model+f'check change 1024 {float(expected)} 0\n')
    with (O/(name+'.ref')).open('w') as f:
        w=csv.writer(f,lineterminator='\n');w.writerow(['time_s','E_J','change_J','P_W'])
        for i in range(1025):
            t=i*h;e=float(base+t*p);w.writerow([float(t),e,e-float(base),float(p)])
(O/'db').write_text(db)
(O/'evidence').write_text('ruat-reference 1\nsource independent Fraction exact constant power integral rounded to binary64 state\nrevision C32-meter-1\nconditions baseline 2^30 J; energy state observation round then subtract; no physical data\ntolerance E 0 0\ntolerance change 0 0\ntolerance P 0 0\n')
