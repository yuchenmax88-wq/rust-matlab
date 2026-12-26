"""Independent synthetic netlists and typed discrete controllers. No reference solver import."""
from decimal import Decimal
HEAD='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'
P={'independent':([1,1],[1,1]),'stacked':([-1,1],[-1,1]),'three':([1,-1,1],[1,1,-1]),'three-reverse':([-1,1,-1],[-1,-1,1])}
def fixture(name='independent',n=32,variant='',fault=None):
 ss,sd=P[name];k=len(ss);rs=['3.125','2.375','4.25','1.875'];sv=['-0.3125','0.375','0.125'];step={8:'0.00390625',32:'0.0009765625',128:'0.000244140625'}[n]
 if fault=='resource':step='0.000030517578125'
 src=[('U','G'),('W','U' if name=='stacked' else 'G')] if k==2 else [('U','G'),('Q','G'),('W','G')]
 st=[('C1','A','G','0.1875','-0.225'),('L1','B','W','0.4375','0.0875')] if k==2 else [('C1','A','G','0.1875','-0.225'),('C2','B','G','0.25','0.13125'),('L1','B','Z','0.4375','0.0875')]
 R=[('U','A'),('A','B'),('A','G')] if k==2 else [('U','A'),('A','B'),('Z','W'),('B','Q')]
 if fault=='source-conflict':src[1]=src[0][::-1]
 if fault=='clamp':src[1]=('A','G')
 if fault=='ic':st.append(('Cextra','A','G','0.2','0.5'))
 if fault=='resource':
  for j in range(20):R.append(('N'+str(j),'G'));rs.append('2.5')
 def pair(a,b,sg):return (a,b) if sg==1 else (b,a)
 def atom(a,x):return str(Decimal(x)*a)
 terms=[('clock:step',step,'s'),('clock:end','0.25','s')];parts=[];nodes=set();srcs=[];stores=[]
 def part(op,id,a,b,pr):
  nodes.update([a,b]);parts.append(' '.join([op,id,a,b,*[x for _,v,u in pr for x in (v,u)]]))
  for key,v,u in pr:terms.append((':'.join([id,a,b,key]),v,u))
 for j,((a,b),sg) in enumerate(zip(src,sd)):
  a,b=pair(a,b,sg);id='S'+str(j+1);part('voltage',id,a,b,[('dc-voltage',sv[j],'V')]);srcs.append(' '.join((id,a,b)))
 for j,((a,b),r) in enumerate(zip(R,rs)):part('resistor','R'+str(j),a,b,[('resistance',r,'ohm')])
 for j,(id,a,b,v,ic) in enumerate(st):
  sg=ss[j] if j<k else 1;a,b=pair(a,b,sg);cap=id.startswith('C');qt='V' if cap else 'A'
  part('capacitor' if cap else 'inductor',id,a,b,[('capacitance' if cap else 'inductance',v,'F' if cap else 'H'),('initial-voltage' if cap else 'initial-current',atom(sg,ic),qt)])
  if j<k:stores.append(('capacitor-voltage' if cap else 'inductor-current',' '.join([id,a,b])))
 if fault=='extra':part('voltage','Spare','ZZ','G',[('dc-voltage','0.1','V')]);part('resistor','Tail','ZZ','A',[('resistance','1','ohm')])
 nodes=sorted(nodes-{'G'});p='ruat-physics 2\ntime '+step+' s 0.25 s\nground G\n'+''.join('node '+i+'\n' for i in nodes)+'\n'.join(parts)+'\n'
 db=HEAD;lock='ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\nground G\nnodes '+' '.join(nodes)+'\n'
 for j,(f,x,u) in enumerate(terms):
  id='field'+str(j);v=str(1+list(P).index(name));db+='\t'.join([id,v,x,u,'demo','Synthetic '+name,f])+'\n';lock+=f+' '+id+'@'+v+'\n'
 pin=['cap','coil'] if k==2 else ['cap','nextCap','coil']
 outs=['alpha','beta','gamma'][:k]
 b={p:('constant V 0' if p!='coil' else 'constant A 0') for p in pin};b.update(lag='delay V 0.03125 -0.1625')
 gains=['-0.625','1.125','0.375','0.3125','-0.875','-0.4375','0.6875'];keys=['cap','coil','lag','cap','coil','nextCap','coil'];bias=['0.3375','-0.21875','0.15625'];groups=[[0,1,2],[3,4],[5,6]][:k];w=[('cap','lag')]
 for j,q in enumerate(groups):
  t='ref'+str(j);b[t]='constant V '+bias[j];b[outs[j]]='sum V '+'+'*(len(q)+1);w.append((t,outs[j]+'.0'))
  for i,g in enumerate(q):
   t='gain'+str(g);b[t]='gain V '+gains[g]+(' V/A A' if keys[g]=='coil' else '');w.extend([(keys[g],t),(t,outs[j]+'.'+str(i+1))])
  t='view'+str(j);b[t]='scope V';w.append((outs[j],t))
 ren=variant=='renamed';m={v:('b'+str(70-i) if ren else v) for i,v in enumerate(b)}
 def rename(x):
  v,d,r=x.partition('.');return m[v]+d+r
 br=['block '+m[id]+' '+spec for id,spec in b.items()];wr=['wire '+rename(a)+' '+rename(z) for a,z in w]
 if ren:br.reverse();wr.reverse()
 graph='ruat-graph 1\ntime 0.03125 0.25\nsolver discrete\n'+'\n'.join(br+wr)+'\n'
 prefix='ruat-feedback-bindings 8\nprofile sampled-linear-multiport\nsolver native-unified-dense-be-zoh-1\nclock coincident-read-all-then-commit-all\nexternal-observation read-only\nplant linear multiport\n'
 sp=['sense '+qt+' '+phys+' -> '+m[x] for (qt,phys),x in zip(stores,pin)];ap=['drive '+m[o]+' -> '+s for o,s in zip(outs,srcs)]
 ports=sp+ap
 if variant in ('renamed','order'):ports=ap[::-1]+sp[::-1]
 lk=prefix+'\n'.join(ports)+'\nperiod tick@1\n';db2=HEAD+'tick\t1\t0.03125\ts\tdemo\tSynthetic '+name+'\trole=clock.period; Shared clock\n'
 for j,(id,text) in enumerate(b.items()):
  if id in pin:continue
  op,u,*args=text.split();rid='p'+str(j)
  if op=='gain':q=('gain',args[1] if len(args)>1 else '1',args[0])
  elif op=='constant':q=('value',u,args[0])
  elif op=='delay':q=('initial',u,args[-1])
  else:continue
  field,unit,val=q;key=m[id]+'.'+field;lk+='parameter '+key+' '+rid+'@1\n';db2+='\t'.join([rid,'1',val,unit,'demo','Synthetic '+name,'role='+key+'; Fixed signed parameter'])+'\n'
 lk+='observe previous '+m['lag']+'\n[controller-database]\n'+db2
 return p,db,lock,graph,lk
