"""Independent authored file generator and rational reference (no product imports)."""
from pathlib import Path
from fractions import Fraction as Q
import json, hashlib
root=Path(__file__).parent
f=root/'fixtures';f.mkdir(exist_ok=True)
def deck(voltage=True):
    topo='V 0 gnd\nG 0 gnd\n' if voltage else 'G 0 gnd\nG 0 gnd\n'
    params='0 2 V\n1 1 S\n' if voltage else '0 1 S\n1 1 S\n'
    guess='2 V -2 A' if voltage else '0 V'
    n=2 if voltage else 1
    return f'NVMNATEXT5 1 2 2 3 6 2 {n} 0\n[topology]\n{topo}[parameters]\n{params}[programs]\n0 1 2\n[driven]\n1\n[knots]\n0 s 3 s\n[amplitudes]\n1 S 1 S\n1 1 2\n[driven]\n1\n[knots]\n0 s 2 s\n[amplitudes]\n-0 S -0 S\n2 1 2\n[driven]\n1\n[knots]\n2 s 3 s\n[amplitudes]\n1 S 1 S\n[targets]\n0 s 1 s 1 s 2 s 2 s 3 s\n[methods]\nInitial BE Event BE Event BE\n[transitions]\n2 1\n4 2\n[guess]\n{guess}\n[end]\n'
base=deck(False)
(f/'fixed_two_v.txt').write_text(deck(),encoding='ascii')
(f/'pure_g.txt').write_text(base,encoding='ascii')
(f/'positive_text5.txt').write_text(base.replace('-0 S -0 S','1 S 1 S'),encoding='ascii')
(f/'positive_text4.txt').write_text(base.replace('NVMNATEXT5','NVMNATEXT4').replace('-0 S -0 S','1 S 1 S'),encoding='ascii')
bad={
'old_marker':base.replace('NVMNATEXT5','NVMNATEXT4'),
'negative_base':base.replace('0 1 S','0 -1 S',1),
'negative_drive':base.replace('-0 S -0 S','-1 S -1 S',1),
'wrong_unit':base.replace('0 1 S','0 1 V',1),
'wrong_drive_unit':base.replace('-0 S -0 S','-0 A -0 S',1),
'nonfinite':base.replace('0 1 S','0 NaN S',1),
'bad_eof':base.replace('[end]\n',''),
'extra_eof':base+'unwanted\n',
'missing_row':base.replace('3 6 2 1','3 6 1 1',1).replace('4 2\n[guess]','[guess]'),
'extra_row':base.replace('3 6 2 1','3 6 3 1',1).replace('4 2\n[guess]','4 2\n5 0\n[guess]'),
'misaligned':base.replace('2 1\n4 2','3 1\n4 2'),
'same_program':base.replace('2 1\n4 2','2 0\n4 2'),
'unknown_transition':base.replace('2 1\n4 2','2 3\n4 2'),
'unknown_driven':base.replace('[driven]\n1','[driven]\n2',1),
'event_time':base.replace('0 s 1 s 1 s','0 s 1 s 1.5 s'),
'event_phase':base.replace('Initial BE Event BE Event BE','Initial Event Event BE Event BE'),
'initial_out':base.replace('3 6 2 1 0','3 6 2 1 3',1),
'overflow_counts':base.replace('NVMNATEXT5 1 2','NVMNATEXT5 18446744073709551615 2',1),
}
for k,v in bad.items(): (f/(k+'.txt')).write_text(v,encoding='ascii')
floating=base.replace('NVMNATEXT5 1 2 2','NVMNATEXT5 1 1 1').replace('G 0 gnd\nG 0 gnd\n','G 0 gnd\n').replace('0 1 S\n1 1 S\n','0 1 S\n').replace('[driven]\n1','[driven]\n0')
(f/'floating.txt').write_text(floating,encoding='ascii')
# Genuine connected graph: fixed chain + selected grounded conductances.
n=100000
with (f/'scale_100k.txt').open('w',encoding='ascii',newline='\n') as s:
    s.write(f'NVMNATEXT5 {n} {2*n} {2*n} 2 4 1 {n} 0\n[topology]\n')
    for i in range(n):s.write(f'G {i} {i+1 if i+1<n else "gnd"}\n')
    for i in range(n):s.write(f'G {i} gnd\n')
    s.write('[parameters]\n')
    for i in range(2*n):s.write(f'{i} 1 S\n')
    s.write('[programs]\n')
    for p,amp in [(0,'1'),(1,'-0')]:
        s.write(f'{p} {n} 2\n[driven]\n')
        for i in range(n,2*n):s.write(f'{i}\n')
        s.write('[knots]\n0 s 2 s\n[amplitudes]\n')
        for i in range(2*n):s.write(amp+' S\n')
    s.write('[targets]\n0 s 1 s 1 s 2 s\n[methods]\nInitial BE Event BE\n[transitions]\n2 1\n[guess]\n')
    for i in range(n):s.write('0 V\n')
    s.write('[end]\n')
# Fix V=2, solve KCL I=-GV, exact singleton row [1,0] and row0 [G,1].
g=[Q(1),Q(1),Q(0),Q(0),Q(1),Q(1)]
states=[[Q(2),-2*x] for x in g]
assert states==[[2,-2],[2,-2],[2,0],[2,0],[2,-2],[2,-2]]
ref={'fixed_two_v':{'states':states,'jacobians':[[[x,1],[1,0]] for x in g],'resistor_w':[4*x for x in g]},'pure_g':{'states':[[0]]*6,'jacobians':[[[1+x]] for x in g]},'floating':{'accepted_prefix':2,'failed_ordinal':2,'original_j':[[0]]},'scale':{'nodes':n,'devices':2*n,'open_counts':[0,0,n,n],'right_numeric_nnz':3*n-2,'reached_rows':n,'strict_rows':1,'samples':4*n,'file_bytes':(f/'scale_100k.txt').stat().st_size}}
(root/'reference.json').write_text(json.dumps(ref,default=str,indent=2)+'\n',encoding='ascii')
