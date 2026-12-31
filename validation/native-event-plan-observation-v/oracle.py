from pathlib import Path
from fractions import Fraction as F
import json
p=Path(__file__).parent
def seg(end, threshold):
    return f'0.03125 s 0.125 s 0.125 s {end} s 0.001 V 0.001 A 0 1 4 4 1 V rising {threshold} V 0.0625 s 0'
def common(n):
    top=[f'I gnd {i}' for i in range(n)]+[f'R {i} gnd' for i in range(n)]
    top += [f'R {i+j} {i+j+2}' for i in range(0,n,4) for j in range(2)]
    top += [f'C {i} {i+1}' for i in range(0,n,2)]
    params=[f'{i} 99 A' for i in range(n)]+[f'{i} 1 ohm' for i in range(n,5*n//2)]+[f'{i} 1 F 1 V' for i in range(5*n//2,3*n)]
    def table(a,b):
        return '\n'.join(' '.join(f'{s+1-i%2} A' for i in range(n)) for s in(a,b))
    def guess(s):
        return ' '.join([f'{s+1-i%2} V' for i in range(n)]+['0 A']*(n//2))
    return f'NVMNATEXT3 {n} {3*n} {7*n//2} {n} 2 2 {3*n//2} 2\n[topology]\n'+'\n'.join(top)+'\n[parameters]\n'+'\n'.join(params)+'\n[driven]\n'+' '.join(map(str,range(n)))+'\n[left-knots]\n0 s 0.5 s\n[left-amplitudes]\n'+table(1,5)+'\n[right-knots]\n0 s 0.5 s\n[right-amplitudes]\n'+table(2,6)+'\n[initial-guess]\n'+guess(1)+'\n[event-guess]\n'+guess(3)+'\n[initial-segment]\n0 s '+seg('0.5','2')+'\n[transitions]\n0 R '+seg('0.5','4')+'\n1 L '+seg('0.5','5')+'\n[end]\n'
# Four-node original prereg fixture is carried byte-for-byte; 64-node exact q norm8 multichunk is independently authored.
(p/'fixtures'/'multichunk.txt').write_text(common(64))
# Genuine impossible V||C conflict isolated from actual crossing at node1.
(p/'fixtures'/'incompatible.txt').write_text('''NVMNATEXT3 2 5 6 2 2 2 4 2
[topology]
V 0 gnd
C 0 gnd
R 0 gnd
R 1 gnd
I gnd 1
[parameters]
0 1 V
1 1 F 1 V
2 1 ohm
3 1 ohm
4 1 A
[driven]
0 4
[left-knots]
0 s 0.5 s
[left-amplitudes]
1 V 1 A
1 V 5 A
[right-knots]
0 s 0.5 s
[right-amplitudes]
2 V 2 A
2 V 2 A
[initial-guess]
1 V 1 V -1 A 0 A
[event-guess]
1 V 2 V -1 A 0 A
[initial-segment]
0 s '''+seg('0.5','2')+'\n[transitions]\n0 R '+seg('0.5','3')+'\n1 L '+seg('0.5','4')+'\n[end]\n')
times=[F(0),F(1,16),F(1,8),F(1,8),F(3,16),F(1,4),F(1,4)]
side='LLLRRRL'
role=['initial','retained_midpoint','retained_fine','event','retained_midpoint','retained_fine','event']
lineage=[1,3,4,5,7,8,9]
pred=[None,1,3,4,5,7,8]
step=[0,1,2,3,4,5,6]
action=[None,0,0,1,2,2,3]
out=[]
for i,t in enumerate(times):
    S=(1 if side[i]=='L' else 2)+8*t
    P=2*((S+1)**2+S**2)
    out.append(dict(ordinal=i,action=action[i],time=str(t),side=side[i],role=role[i],lineage=lineage[i],predecessor=pred[i],step_index=step[i],committed=role[i] in ('initial','event'),x=[str(S+1),str(S),str(S+1),str(S),'0','0'],power=str(P),storage='1',interval_work=None if role[i] in ('initial','event') else str(P/16)))
(p/'reference.json').write_text(json.dumps(out,indent=2)+'\n')
