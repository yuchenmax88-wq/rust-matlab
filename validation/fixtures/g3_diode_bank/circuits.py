"""Netlist and scalar-record author. Does not import numerical reference."""
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
sp=spec_from_file_location('source_deck',Path(__file__).resolve().parents[1]/'g3_multiport/circuits.py');base=module_from_spec(sp);sp.loader.exec_module(base)
P={'shunt':('independent',[('G','A','0.00018','0.045')]),
'rail':('stacked',[('A','U','0.00011','0.06875'),('A','G','0.0002','0.0625')]),
'bridge':('three',[('A','B','0.00012','0.05625'),('B','Q','0.000015625','0.06875')]),
'bridge-reverse':('three-reverse',[('B','A','0.00009375','0.0625'),('Q','B','0.00003125','0.075')])}
def make(name='shunt',n=32,variant='',fault=None):
 parent,cards=P[name]
 p,db,l,g,b=base.fixture(parent,n,variant,fault if fault in ('resource','ic','source-conflict','clamp','extra') else None)
 b=b.replace('bindings 8','bindings 9').replace('sampled-linear-multiport','sampled-shockley-multiport').replace('plant linear multiport','plant shockley multiport')
 if fault in ('near-forward','near-reverse','outside-forward','outside-reverse'):
  start={'near-forward':'1.995','near-reverse':'-9.975','outside-forward':'2.1','outside-reverse':'-10.1'}[fault]
  p=p.replace('voltage S1 U G -0.3125 V','voltage S1 U G '+start+' V');db=db.replace('field2\t1\t-0.3125\tV','field2\t1\t'+start+'\tV')
  cards=[('U','G','1e-18','0.05')]
 if fault=='none':cards=[]
 if fault=='too-many':cards=cards*9
 if fault=='eight':cards=[('U','G','0.00002','0.075')]*8
 if fault in ('switch','bjt'):
  if fault=='switch':line='switch X1 A G open';facts=[('X1:A:G:initial-closed','0','1')]
  else:
   line='bjt-npn X1 U A G 1e-8 A 0.055 V 0.95 1 0.3 1'
   facts=[('X1:U:A:G:npn:'+r,x,u) for r,x,u in [('saturation-current','1e-8','A'),('thermal-voltage','0.055','V'),('alpha-forward','0.95','1'),('alpha-reverse','0.3','1'),('max-newton-iterations','64','1')]]
  p+=line+'\n'
  for j,(key,x,u) in enumerate(facts):
   rid='bad'+str(j);l+=key+' '+rid+'@1\n';db+='\t'.join([rid,'1',x,u,'demo','Synthetic refusal',key])+'\n'
 for j,(an,ca,Is,Vt) in enumerate(cards):
  it='1' if fault=='iterations' else '64';id='D'+str(j+1);p+='diode '+id+' '+an+' '+ca+' '+Is+' A '+Vt+' V max-iterations '+it+'\n'
  for i,(role,x,u) in enumerate([('saturation-current',Is,'A'),('thermal-voltage',Vt,'V'),('max-newton-iterations',it,'1')]):
   key=':'.join([id,an,ca,role]);rev='jd'+str(j)+'p'+str(i);rid=str(1+list(P).index(name));l+=key+' '+rev+'@'+rid+'\n'
   db+='\t'.join([rev,rid,x,u,'demo','Synthetic junction '+name,key+' fixed isothermal model'])+'\n'
 return p,db,l,g,b

def delayed_domain_fault(end):
 """Isochronous pair: identical through T, expose out-of-domain command only at 2T."""
 p,db,lock,g,b=make(fault='near-forward')
 # Restore an admissible startup; direct D1 on source S1, +0.4V upper domain.
 p=p.replace('1.995 V','-0.3125 V').replace('1e-18 A 0.05 V','1e-18 A 0.01 V').replace('0.25 s\n',''+end+' s\n')
 db=db.replace('field2\t1\t1.995\tV','field2\t1\t-0.3125\tV').replace('jd0p1\t1\t0.05\tV','jd0p1\t1\t0.01\tV').replace('field1\t1\t0.25\ts','field1\t1\t'+end+'\ts')
 g=g.replace('time 0.03125 0.25','time 0.03125 '+end).replace('block ref0 constant V 0.3375','block ref0 constant V -0.95').replace('block gain2 gain V 0.375','block gain2 gain V -6').replace('wire cap lag','block lag2 delay V 0.03125 -0.1625\nwire lag lag2\nwire cap lag').replace('wire lag gain2','wire lag2 gain2')
 b=b.replace('\t0.3375\tV','\t-0.95\tV').replace('\t0.375\t1','\t-6\t1').replace('observe previous lag','parameter lag2.initial newparam@1\nobserve previous lag')+'newparam\t1\t-0.1625\tV\tdemo\tSynthetic delayed domain\trole=lag2.initial; Same initial sample as first delay\n'
 return p,db,lock,g,b
