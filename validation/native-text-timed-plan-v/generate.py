from pathlib import Path
from fractions import Fraction as F
import json
D=Path(__file__).parent/'fixtures'
D.mkdir(exist_ok=True)
TAGS=['Initial','BE','Event','BE','Event','BE','BDF2','Event']; TIMES=[0,1,1,2,2,3,4,4]
def program(i,ords,knots,values):
 return f'{i} {len(ords)} {len(knots)}\n[driven]\n'+ ' '.join(map(str,ords))+'\n[knots]\n'+' '.join(f'{t} s' for t in knots)+'\n[amplitudes]\n'+'\n'.join(' '.join(f'{v} {u}' for v,u in zip(row,['A' if o<4 else 'S' for o in ords])) for row in values)+'\n'
def a(i):return program(i,list(range(4)),[0,4],[[2,1,2,1],[6,5,6,5]])
def b(i):return program(i,list(range(8)),[0,2,4],[[1.5,1,1.5,1]+[.5]*4,[2.5,2,2.5,2]+[.5]*4,[3.5,3,3.5,3]+[.5]*4])
def d(i):return program(i,[4],[0],[[2]])
topo='[topology]\n'+''.join(f'I gnd {k}\n' for k in range(4))+''.join(f'G {k} gnd\n' for k in range(4))+'G 0 2\nG 1 3\nC 0 1\nC 2 3\n[parameters]\n'+''.join(f'{k} 99 A\n' for k in range(4))+''.join(f'{k} 1 S\n' for k in range(4,10))+'10 1 F 1 V\n11 1 F 1 V\n'
def make(programs,initial,times,methods,transitions):
 return f'NVMNATEXT4 4 12 14 {len(programs)} {len(times)} {len(transitions)} 6 {initial}\n'+topo+'[programs]\n'+''.join(programs)+'[targets]\n'+' '.join(f'{t} s' for t in times)+'\n[methods]\n'+' '.join(methods)+'\n[transitions]\n'+''.join(f'{k} {i}\n' for k,i in transitions)+'[guess]\n2 V 1 V 2 V 1 V 0 A 0 A\n[end]\n'
full=make([b(0),a(1),a(2),d(3)],1,TIMES,TAGS,[(2,0),(4,1),(7,2)])
(D/'four_programs.txt').write_text(full)
(D/'one_program.txt').write_text(make([a(0)],0,[0,1,2],['Initial','BE','BDF2'],[]))
(D/'large_rows.txt').write_text(make([b(0),a(1),a(2),d(3)],1,TIMES+list(range(5,99997)),TAGS+['BE']*(100000-8),[(2,0),(4,1),(7,2)]))
assert len(TIMES+list(range(5,99997)))==100000
bad='''NVMNATEXT4 1 3 4 2 3 1 3 0
[topology]
V 0 gnd
C 0 gnd
G 0 gnd
[parameters]
0 1 V
1 1 F 1 V
2 1 S
[programs]
0 2 2
[driven]
0 2
[knots]
0 s 1 s
[amplitudes]
1 V 1 S 1 V 1 S
1 2 2
[driven]
0 2
[knots]
0 s 1 s
[amplitudes]
2 V 2 S 2 V 2 S
[targets]
0 s 1 s 1 s
[methods]
Initial BE Event
[transitions]
2 1
[guess]
1 V -1 A 0 A
[end]
'''
(D/'incompatible.txt').write_text(bad)
mut={
'p0':full.replace('4 12 14 4 8','4 12 14 0 8',1),
'initial_out':full.replace('8 3 6 1\n','8 3 6 4\n',1),
'wrong_program_ordinal':full.replace('[programs]\n0 8 3','[programs]\n1 8 3',1),
'd0':full.replace('0 8 3\n[driven]','0 0 3\n[driven]',1),
'k0':full.replace('0 8 3\n[driven]','0 8 0\n[driven]',1),
'large_dk':full.replace('0 8 3\n[driven]','0 18446744073709551615 2\n[driven]',1),
'wrong_g_unit':full.replace('4 1 S\n','4 1 A\n',1),
'zero_g':full.replace('4 1 S\n','4 0 S\n',1),
'negative_g_drive':full.replace('0.5 S','-0.5 S',1),
'wrong_g_drive_unit':full.replace('0.5 S','0.5 A',1),
'unsupported_ordinal':full.replace('0 1 2 3 4 5 6 7\n[knots]','0 1 2 3 4 5 6 10\n[knots]',1).replace('0.5 S\n','0.5 V\n',3),
'unknown_transition':full.replace('2 0\n4 1','2 4\n4 1',1),
'event_time':full.replace('0 s 1 s 1 s 2 s','0 s 1 s 1.5 s 2 s',1),
'missing_row':full.replace('8 3 6 1\n','8 2 6 1\n',1).replace('7 2\n[guess]','[guess]',1),
'extra_row':full.replace('8 3 6 1\n','8 4 6 1\n',1).replace('7 2\n[guess]','7 2\n8 0\n[guess]',1),
'misaligned':full.replace('2 0\n4 1','3 0\n4 1',1),
'alias':full.replace('2 0\n4 1','2 1\n4 1',1),
'bad_eof':full.replace('[end]','[end_wrong]',1),
'extra_eof':full+'junk\n',
'short':full[:-10],
'old_magic':full.replace('NVMNATEXT4','NVMNATEXT3',1),
}
for name,text in mut.items(): (D/(name+'.txt')).write_text(text)
# Independent exact state from common-mode Kirchhoff equations, not product output.
S=[1,2,3,4,3,4,5,5]; G=[1,1,F(1,2),F(1,2),1,1,1,1]; P=[1,1,0,0,1,1,1,2]; rows=[]
for k,(s,g,p) in enumerate(zip(S,G,P)):
 a,b=F(s+1),F(s); assert a-b==1
 current=[g*a,g*b,g*a,g*b];power=2*g*(a*a+b*b)
 rows.append({'ordinal':k,'time':TIMES[k],'method':TAGS[k],'program_index':p,'values':list(map(str,[a,b,a,b,0,0])),'drive_I':list(map(str,current)),'G':str(g),'power_W':str(power),'capacitor_stored_j':'1'})
(Path(__file__).parent/'reference.json').write_text(json.dumps({'rows':rows,'program_shapes':[[8,3],[4,2],[4,2],[1,1]],'large_rows':100000,'actual_scale_pulls':4},indent=2)+'\n')
