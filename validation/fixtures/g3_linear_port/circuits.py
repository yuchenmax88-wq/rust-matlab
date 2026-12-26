"""Source declarations for authored synthetic meshes. No numerical solver, no oracle import."""
from importlib.util import spec_from_file_location,module_from_spec
from pathlib import Path
spec=spec_from_file_location('graph_writer',Path(__file__).resolve().parent.parent/'g3_graph_ports/decks.py');graph_writer=module_from_spec(spec);spec.loader.exec_module(graph_writer)
def fixture(case='two-cap',n=32,fault=None,permute=False):
 vals={
 'two-cap':(['3.75','2.25','5.125'],[('C1','A','G','0.1875','-0.21875'),('C2','G','B','0.09375','-0.10625')],'C2','U','G','-0.3125','-0.2625','-1.125','0.35','0.15'),
 'two-coil':(['2.125','3.75','5.25'],[('L1','G','A','0.4375','-0.11875'),('L2','B','G','0.3125','-0.0875')],'L1','U','G','0.375','0.2125','-2.625','-0.65','-0.075'),
 'bridge-voltage':(['3.25','2.625','6.125','2.375'],[('C1','A','G','0.125','-0.21875'),('C2','G','B','0.21875','-0.14375'),('L1','B','A','0.34375','-0.10625'),('L2','B','Z','0.28125','-0.13125')],'C1','U','G','-0.3125','0.3375','1.75','-0.4','0.1125'),
 'bridge-current':(['2.875','3.5','6.75','1.875'],[('C1','G','A','0.15625','-0.13125'),('C2','B','G','0.1875','-0.19375'),('L1','A','B','0.40625','0.08125'),('L2','Z','B','0.3125','-0.14375')],'L2','G','U','0.3375','0.2375','2.375','0.625','-0.0625')}
 rr,stores,measure,sp,sn,start,target,k0,k1,ic=vals[case]
 if case=='two-cap':rp=[('U','A'),('A','B'),('B','G')]
 elif case=='two-coil':rp=[('U','N'),('N','A'),('N','B')]
 else:rp=[('U','A'),('A','B'),('B','G'),('Z','G')]
 if fault=='clamp':stores=[(id,'U','G',val,x) if id=='C1' else (id,a,b,val,x) for id,a,b,val,x in stores]
 if fault=='parallel-conflict':stores=stores+[('C3','A','G','0.125','0.75')]
 if fault=='cutset':stores=[(id,'G','Orphan',val,x) if id=='L1' else (id,a,b,val,x) for id,a,b,val,x in stores]
 if fault=='resource':
  for j in range(23):rp.append(('N'+str(j),'G'));rr=rr+['3.75']
 props=[];branches=[];nodes=set()
 def branch(op,id,a,b,terms):
  nodes.update((a,b));branches.append(' '.join([op,id,a,b,*[t for _,s,u in terms for t in (s,u)]]))
  for prop,s,u in terms:props.append((':'.join((id,a,b,prop)),s,u))
 branch('voltage','Vsrc',sp,sn,[('dc-voltage',start,'V')])
 for j,((a,b),r) in enumerate(zip(rp,rr,strict=True)):branch('resistor','R'+str(j),a,b,[('resistance',r,'ohm')])
 for id,a,b,v,x in stores:
  if id.startswith('C'):branch('capacitor',id,a,b,[('capacitance',v,'F'),('initial-voltage',x,'V')])
  else:branch('inductor',id,a,b,[('inductance',v,'H'),('initial-current',x,'A')])
 if fault=='second-source':branch('voltage','Extra','B','G',[('dc-voltage','0.15625','V')])
 if fault=='current-source':branch('current','Extra','A','B',[('dc-current','0.025','A')])
 if permute:branches.reverse()
 grid={8:'0.00390625',32:'0.0009765625',128:'0.000244140625'}[n]
 if fault=='resource':grid='0.000030517578125'
 node=sorted(nodes-{'G'})
 deck='ruat-physics 2\ntime '+grid+' s 0.25 s\nground G\n'+''.join('node '+x+'\n' for x in (reversed(node) if permute else node))+'\n'.join(branches)+'\n'
 props=[('clock:step',grid,'s'),('clock:end','0.25','s'),*props]
 db=graph_writer.HEAD
 m='ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\nground G\nnodes '+' '.join(node)+'\n'
 for j,(field,x,u) in enumerate(props):
  rid='phys'+str(j);rev=str(1+list(vals).index(case)) if j else str({8:1,32:2,128:3}[n])
  db+='\t'.join([rid,rev,x,u,'demo','Synthetic linear '+case,field+' constant in stated orientation'])+'\n';m+=field+' '+rid+'@'+rev+'\n'
 sense=next((id,a,b) for id,a,b,_,_ in stores if id==measure)
 qt='A' if measure.startswith('L') else 'V'
 ratio='' if qt=='V' else ' V/A A'
 g=f"""ruat-graph 1
time 0.03125 0.25
solver discrete
block sensor constant {qt} 0
block ref constant {qt} {target}
block err sum {qt} +-
block first gain V {k0}{ratio}
block saved delay {qt} 0.03125 {ic}
block second gain V {k1}{ratio}
block command sum V ++
block view scope V
wire ref err.0
wire sensor err.1
wire err first
wire err saved
wire saved second
wire first command.0
wire second command.1
wire command view
"""
 b=graph_writer.bindings(case,'RL' if qt=='A' else 'RC',' '.join(sense),'sensor',' '.join(['Vsrc',sp,sn]),'command',g)
 b=b.replace('bindings 6','bindings 7').replace('sampled-graph-ports','sampled-linear-graph-ports').replace('plant RC ','plant linear ').replace('plant RL ','plant linear ')
 return deck,db,m,g,b
