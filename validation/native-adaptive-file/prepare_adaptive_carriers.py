"""Frozen NVMNA002 binary and NVMNATEXT2 six-section direct adaptive inputs.
No fixed Targets/Methods, only actual model + driven program + initial guess.
64-byte binary header retains reserved zero word, no fixed schedule data.
"""
from pathlib import Path
import struct, json
P=Path(__file__).resolve().parent
NA=2**64-1
def rec(k,a,b):return [k,a,b,NA,NA]
def rl(knots,drive,initial,diode=False):
 rs=[rec(1,0,1),rec(0,0,1),rec(5,0,1)];ps=[(99.,),(1.,),(1.,1.)]
 if diode:rs.append(rec(6,0,1));ps.append((0.0625,1.))
 return dict(n=1,rs=rs,ps=ps,ord=[0],knots=knots,amp=drive,guess=initial)
def cases():
 return {
 'pulse':(rl([0,.5,1,2],[1,5,1,1],[1,-2,1]),[0,2,.125,2,2,.125,.75,0,100,8]),
 'ramp_reject':(rl([0,1,3],[1,5,5.5],[1,-2,1]),[0,3,.125,1,1,.125,.5,0,100,8]),
 'prefix_estimator_minstep':(rl([0,.5,1],[1,1,5],[1,-2,1]),[0,1,.5,.5,.5,.125,.25,0,100,8]),
 'prefix_short_knot':(rl([0,.5,.5625,1],[1,1,1,1],[1,-2,1]),[0,1,.125,.5,1,.125,.25,0,100,8]),
 'diode_pulse':(rl([0,.5,1,2],[.25,.5,.25,.25],[.25,-1.2677515885429838,1],True),[0,2,.125,2,2,.125,.0625,0,100,8]),
 'lower_rc':(dict(n=1,rs=[rec(2,1,0),rec(0,0,1),rec(4,0,1)],ps=[(99.,),(1.,),(1.,0.)],ord=[0],knots=[0,1],amp=[5,1],guess=[0,5]),[0,1,.125,1,1,2,2,0,100,8]),
 }
def head(m):return [m['n'],len(m['rs']),sum(map(len,m['ps'])),len(m['ord']),len(m['knots']),len(m['guess'])]
def binary(m):
 return (b'NVMNA002'+struct.pack('<7Q',*head(m)[:5],0,head(m)[5])+b''.join(struct.pack('<5Q',*r) for r in m['rs'])+b''.join(struct.pack('<%dd'%len(p),*p) for p in m['ps'])+struct.pack('<%dQ'%len(m['ord']),*m['ord'])+b''.join(struct.pack('<%dd'%len(m[k]),*m[k]) for k in ('knots','amp','guess')))
def text(m):
 units={0:['ohm'],1:['V'],2:['A'],4:['F','V'],5:['H','A'],6:['A','V']}
 names={0:'R',1:'V',2:'I',4:'C',5:'L',6:'D'}
 t=lambda n:'gnd' if n==m['n'] else str(n)
 s=['NVMNATEXT2 '+' '.join(map(str,head(m))),'[topology]']
 for k,a,b,_,_ in m['rs']:s.append(f'{names[k]} {t(a)} {t(b)}')
 s.append('[parameters]')
 for i,(r,p) in enumerate(zip(m['rs'],m['ps'])):s.append(str(i)+' '+' '.join(f'{float(v)} {u}' for v,u in zip(p,units[r[0]])))
 s.extend(['[driven]',*map(str,m['ord']),'[knots]'])
 s.extend(f'{float(v)} s' for v in m['knots']);s.append('[amplitudes]')
 s.extend(f'{float(v)} {units[m["rs"][m["ord"][i%len(m["ord"]) ]][0]][0]}' for i,v in enumerate(m['amp']))
 s.append('[guess]');s.extend(f'{float(v)} {"V" if i<m["n"] else "A"}' for i,v in enumerate(m['guess']));s.append('[end]')
 return '\n'.join(s)+'\n'
def main():
 d=P/'fixtures';d.mkdir(exist_ok=True);flags={}
 for name,(m,pol) in cases().items():
  (d/(name+'.nvmna')).write_bytes(binary(m));(d/(name+'.txt')).write_text(text(m));flags[name]=dict(zip(['initial_time','end_time','minimum_h','initial_h','maximum_h','absolute_v','absolute_a','relative','max_total_attempts','max_consecutive_rejections'],pol))
 (P/'policies.json').write_text(json.dumps(flags,indent=2)+'\n')
 b=(d/'pulse.nvmna').read_bytes();t=(d/'pulse.txt').read_text()
 def patchq(off,n):return b[:off]+struct.pack('<Q',n)+b[off+8:]
 for k,v in {'wrong_magic':b'NVMNA001'+b[8:],'truncated_header':b[:63],'truncated_guess':b[:-1],'trailing':b+b'X','count_overflow':patchq(16,NA),'zero_knots':patchq(40,0),'reserved_nonzero':patchq(48,1),'wrong_guess_count':patchq(56,2),'nonfinite_guess':b[:-8]+struct.pack('<Q',0x7ff8000000000000)}.items():(d/('bad_'+k+'.nvmna')).write_bytes(v)
 for k,v in {'wrong_magic':t.replace('NVMNATEXT2','NVMNATEXT1'),'wrong_unit':t.replace('1.0 H','1.0 F'),'wrong_initial_storage_unit':t.replace('1.0 H 1.0 A','1.0 H 1.0 V'),'wrong_guess_unit':t.replace('-2.0 A','-2.0 V'),'wrong_knot_unit':t.replace('0.5 s','0.5 A'),'nonfinite':t.replace('1.0 V','NaN V',1),'duplicate_section':t.replace('[guess]','[amplitudes]\n[guess]'),'old_schedule':t.replace('[guess]','[targets]\n0 s\n[methods]\nInitial\n[guess]'),'missing_end':t.replace('[end]\n',''),'trailing':t+'junk\n','wrong_counts':t.replace('NVMNATEXT2 1 3 4 1 4 3','NVMNATEXT2 1 3 4 1 4 2')}.items():(d/('bad_'+k+'.txt')).write_text(v)
 print('proposal carriers',len(list(d.iterdir())))
if __name__=='__main__':main()
