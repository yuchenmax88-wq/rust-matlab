import re
from circuits import fixture as base
def make(mode,variant=''):
 p,db,l,g,b=base('three',32)
 def ins(text,line):return text.replace('period tick@1',line+'\nperiod tick@1')
 def param(b,field,x,u):
  return b.replace('observe previous','parameter '+field+' qSpecial@1\nobserve previous')+'\t'.join(['qSpecial','1',x,u,'demo','Synthetic dimensional boundary','role='+field+'; Constant test condition'])+'\n'
 if mode=='2x3':
  b=b.replace('sense capacitor-voltage C2 G B -> nextCap\n','');b=param(b,'nextCap.value','0','V')
 elif mode=='3x2':
  p=p.replace('node W\n','').replace('voltage S3 G W 0.125 V\n','').replace('resistor R2 Z W','resistor R2 Z G')
  l=l.replace('nodes A B Q U W Z','nodes A B Q U Z').replace('S3:G:W:dc-voltage field4@3\n','').replace('R2:Z:W:resistance','R2:Z:G:resistance')
  db=''.join(x for x in db.splitlines(keepends=True) if not x.startswith('field4\t')).replace('R2:Z:W:resistance','R2:Z:G:resistance')
  b=b.replace('drive gamma -> S3 G W\n','').replace('drive beta -> S2','drive joint -> S2')
  g=g.replace('wire cap lag','block joint sum V ++\nblock jointView scope V\nwire beta joint.0\nwire gamma joint.1\nwire joint jointView\nwire cap lag')
 else:
  p=p.replace('node A\n','node E\nnode X\nnode A\n')+'voltage S4 X G -0.25 V\nresistor Rextra X E 2.25 ohm\ncapacitor C3 E G 0.3125 F 0.1875 V\n'
  l=l.replace('nodes A B Q U W Z','nodes A B E Q U W X Z')
  for i,(field,x,u) in enumerate([('S4:X:G:dc-voltage','-0.25','V'),('Rextra:X:E:resistance','2.25','ohm'),('C3:E:G:capacitance','0.3125','F'),('C3:E:G:initial-voltage','0.1875','V')]):
   r='add'+str(i);l+=field+' '+r+'@1\n';db+='\t'.join([r,'1',x,u,'demo','Synthetic fourth loop',field])+'\n'
  g=g.replace('wire cap lag','block newSense constant V 0\nblock newGain gain V -0.75\nblock delta sum V ++\nblock newView scope V\nwire newSense newGain\nwire alpha delta.0\nwire newGain delta.1\nwire delta newView\nwire cap lag')
  b=ins(b,'sense capacitor-voltage C3 E G -> newSense\ndrive delta -> S4 X G');b=param(b,'newGain.gain','-0.75','1')
 if variant:
  lines=b.splitlines();i=lines.index('plant linear multiport')+1;j=lines.index('period tick@1');b='\n'.join(lines[:i]+lines[i:j][::-1]+lines[j:])+'\n'
  if variant=='renamed':
   gs=g.splitlines();ops=[x.split()[1] for x in gs if x.startswith('block ')];alias={x:'port'+str(99-j) for j,x in enumerate(ops)};rx=re.compile(r'\b('+'|'.join(alias)+r')\b')
   replace=lambda v:rx.sub(lambda m:alias[m[0]],v)
   g=replace('\n'.join(gs[:3]+[x for x in gs if x.startswith('block ')][::-1]+[x for x in gs if x.startswith('wire ')][::-1])+'\n');b=replace(b)
 return p,db,l,g,b
