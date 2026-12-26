"""Authors the synthetic schematic and signed lock only; no oracle import."""
from pathlib import Path
from decimal import Decimal as D
from importlib.util import spec_from_file_location,module_from_spec
sp=spec_from_file_location('basebank',Path(__file__).resolve().parents[1]/'g3_multiport/circuits.py');base=module_from_spec(sp);sp.loader.exec_module(base)
NAMES=('two-rails','stacked-reverse')
def make(case=NAMES[0],n=32,variant='',fault=''):
 rev=case==NAMES[1];p,db,m,g,b=base.fixture('stacked' if rev else 'independent',n,variant,fault if fault in ('ic','source-conflict','clamp','resource') else None)
 def node(k):
  nonlocal p,m
  if 'node '+k+'\n' in p:return
  p=p.replace('ground G\n','ground G\nnode '+k+'\n')
  nodes=next(x for x in m.splitlines() if x.startswith('nodes '));m=m.replace(nodes,'nodes '+' '.join(sorted(nodes.split()[1:]+[k])))
 def record(k,v,u):
  nonlocal db,m
  ident=f'sw{db.count(chr(10))}';tag='2' if rev else '1';m+=k+' '+ident+'@'+tag+'\n';db+='\t'.join([ident,tag,str(v),u,'demo','Synthetic authored calendar '+case,k+' fixed predeclared input'])+'\n'
 def resistor(id,a,z,r):
  nonlocal p
  p+='resistor '+id+' '+a+' '+z+' '+r+' ohm\n';record(':'.join([id,a,z,'resistance']),r,'ohm')
 def sw(id,pair,start,times):
  nonlocal p
  a,z=pair;st=lambda x:'closed' if x else 'open';key=id+':'+a+':'+z+':';pr='schedule ' if times else '';line=f'switch {id} {a} {z} '+pr+st(start);record(key+'initial-closed',int(start),'1')
  for j,t in enumerate(times,1):
   t=D(t)/16384;start=not start;line+=f' {t} s '+st(start);record(key+f'event:{j}:time',t,'s');record(key+f'event:{j}:closed',int(start),'1')
  p+=line+'\n'
 b=b.replace('bindings 8','bindings 10').replace('sampled-linear-multiport','sampled-scheduled-multiport').replace('coincident-read-all-then-commit-all','merged-calendar-read-left-commit-right').replace('plant linear','plant scheduled-switches')
 if fault=='none':return p,db,m,g,b
 node('X');resistor('Rsh','A','X','2.75');node('Y');resistor('Rpar','A','Y','1.625')
 wa=[385,512,1536,2721,4096];wb=[512,934,1536,1792,4096]
 if fault=='calendar-budget':
  p=p.replace('0.0009765625 s 0.25','0.000030517578125 s 0.25');db=db.replace('field0\t1\t0.0009765625\ts','field0\t1\t0.000030517578125\ts');wa[0]=D('385.25')
 if fault=='too-close':wa[0]=D('511.99999999')
 if fault=='outside':wa[-1]=4097
 if fault=='too-many-events':wa=list(range(1,130))
 if fault=='unordered':wa[0]=513
 if fault=='same-switch-same-time':wa[0]=512
 if fault in ('late-clamp','prefix','no-clamp'):
  if fault=='prefix':wa=[385,512];wb=[512]
  else:wa=[385,512,1024];wb=[512,934]
  end='0.03125' if fault=='prefix' else '0.0625'
  p=p.replace(' 0.25 s\n',' '+end+' s\n');db=db.replace('field1\t1\t0.25\ts','field1\t1\t'+end+'\ts');g=g.replace('0.03125 0.25','0.03125 '+end)
 specs=[('W1',('G','X') if rev else ('X','G'),rev,wa),('W2',('Y','B') if rev else ('B','Y'),not rev,wb)]
 for spec in (specs[::-1] if variant in ('order','renamed') else specs):sw(*spec)
 if fault in ('late-clamp','no-clamp','prefix'):
  node('Z');resistor('Rtie','A','Z','3.125');sw('BadTie1',('A','Z'),False,[385]);sw('BadTie2',('Z','G'),True,[385,1024] if fault=='late-clamp' else [385])
 if fault in ('transfer','overlap'):
  node('Z');resistor('Rsel','Z','A','3.625')
  contacts=[('SelU',('Z','U'),True,[512,1536]),('SelW',('Z','W'),False,[512,1536])]
  if fault=='overlap':contacts[0]=('SelU',('Z','U'),True,[1536])
  for spec in (contacts[::-1] if variant=='order' else contacts):sw(*spec)
 if fault=='fixed':sw('Fixed',('A','G'),False,[])
 if fault in ('many-switches','eight'):
  for j in range(7 if fault=='many-switches' else 6):
   z='P'+str(j);node(z);resistor('Ra'+str(j),'A',z,'4.375');sw('Wa'+str(j),(z,'G'),False,[512])
 if fault=='diode':
  p+='diode D1 A G 0.00018 A 0.045 V max-iterations 64\n'
  for k,v,u in [('saturation-current','.00018','A'),('thermal-voltage','.045','V'),('max-newton-iterations','64','1')]:record('D1:A:G:'+k,v,u)
 return p,db,m,g,b
