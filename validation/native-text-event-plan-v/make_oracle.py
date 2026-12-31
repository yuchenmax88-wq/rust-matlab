from fractions import Fraction as F
from pathlib import Path
import json
p=Path(__file__).parent
top='''[topology]
I gnd 0
I gnd 1
I gnd 2
I gnd 3
R 0 gnd
R 1 gnd
R 2 gnd
R 3 gnd
R 0 2
R 1 3
C 0 1
C 2 3
[parameters]
0 99 A
1 99 A
2 99 A
3 99 A
4 1 ohm
5 1 ohm
6 1 ohm
7 1 ohm
8 1 ohm
9 1 ohm
10 1 F 1 V
11 1 F 1 V
[driven]
0 1 2 3
[left-knots]
0 s 0.5 s
[left-amplitudes]
2 A 1 A 2 A 1 A
6 A 5 A 6 A 5 A
[right-knots]
0 s 0.5 s
[right-amplitudes]
3 A 2 A 3 A 2 A
7 A 6 A 7 A 6 A
[initial-guess]
2 V 1 V 2 V 1 V 0 A 0 A
[event-guess]
4 V 3 V 4 V 3 V 0 A 0 A
[initial-segment]
'''
def segment(end, threshold):
    return f'0.03125 s 0.125 s 0.125 s {end} s 0.001 V 0.001 A 0 1 4 4 1 V rising {threshold} V 0.0625 s 0'
def make(rows, initial_end='0.5', initial_guard='2'):
    return f'NVMNATEXT3 4 12 14 4 2 2 6 {len(rows)}\n'+top+'0 s '+segment(initial_end,initial_guard)+'\n[transitions]\n'+''.join(f'{i} {side} '+segment(end,threshold)+'\n' for i,(side,end,threshold) in enumerate(rows))+'[end]\n'
valid=make([('R','0.5','4'),('L','0.5','5')])
fixtures={'two_events':valid,'empty':make([]),'pending':make([('R','0.125','4'),('L','0.5','5')]),'early_finished':make([('R','0.5','4'),('L','0.5','5')],'0.125','100'),
'bad_selector':valid.replace('0 R 0.03125','0 r 0.03125',1),
'bad_threshold_unit':valid.replace('rising 2 V','rising 2 A',1),
'bad_ordinal':valid.replace('1 L 0.03125','2 L 0.03125',1),
'bad_surplus':valid.replace('4 2 2 6 2\n','4 2 2 6 1\n',1),
'bad_eof':valid+'junk\n',
'bad_right_program':valid.replace('[right-knots]\n0 s 0.5 s','[right-knots]\n0 s 0 s'),
'bad_adjacent':valid.replace('0 R 0.03125','0 L 0.03125',1),
'bad_guess_unit':valid.replace('4 V 3 V 4 V 3 V 0 A 0 A','4 A 3 V 4 V 3 V 0 A 0 A',1)}
for name,s in fixtures.items(): (p/'fixtures'/f'{name}.txt').write_text(s)
def sample(t,side):
    S=(1 if side=='L' else 2)+8*t
    x=[S+1,S,S+1,S,F(0),F(0)]
    # ground shunt power, links equal-potential, both C 1V
    P=2*((S+1)**2+S**2)
    return {'t':str(t),'side':side,'x':list(map(str,x)),'source_w':str(P),'resistor_w':str(P),'capacitor_1j':'1','capacitor_power':'0'}
a=[sample(F(0),'L'),sample(F(1,16),'L'),sample(F(1,8),'L'), sample(F(1,8),'R'),sample(F(3,16),'R'),sample(F(1,4),'R'),sample(F(1,4),'L')]
assert a[3]['x']==a[6]['x']
(p/'reference.json').write_text(json.dumps(a,indent=2)+'\n')
