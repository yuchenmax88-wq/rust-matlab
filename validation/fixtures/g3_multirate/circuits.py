"""Sealed synthetic cases. Does not read the reference model."""
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
from decimal import Decimal as D
sp=spec_from_file_location('native_case',Path(__file__).resolve().parents[1]/'g3_scheduled_bank/circuits.py');old=module_from_spec(sp);sp.loader.exec_module(old)
NAMES=('switched-2x3','stacked-3x2')
def make(case=NAMES[0],n=32,variant='',fault=''):
 switched=case==NAMES[0];rates=list((2,3,3,2,3) if switched else (3,1,2,3,2));phys=fault if fault in ('too-close','resource','ic','overlap','late-clamp','many-switches','diode') else ''
 if switched:
  p,db,m,g,b=old.make('two-rails',n,variant,phys)
  if phys not in ('late-clamp',):
   for sw,old_state,new_state in [('W1','closed','open'),('W2','open','closed')]:
    line=next(s for s in p.splitlines() if s.startswith('switch '+sw+' '));a,z=line.split()[2:4];key=sw+':'+a+':'+z+':event:';line2=line.replace('0.25 s '+old_state,'0.1875 s '+old_state+' 0.25 s '+new_state);assert line2!=line;p=p.replace(line,line2)
    row=next(s for s in db.splitlines() if key+'5:time' in s);db=db.replace(row,row.replace('\t0.25\ts','\t0.1875\ts'))
    for role,unit,val in [('time','s','0.25'),('closed','1',str(int(new_state=='closed')))]:
     r=sw+role;m+=key+'6:'+role+' '+r+'@1\n';db+='\t'.join([r,'1',val,unit,'demo','Synthetic common endpoint',key+'6:'+role+' authored'])+'\n'
 else:p,db,m,g,b=old.base.fixture('stacked',n,variant,phys or None)
 ids=[next(line for line in b.splitlines() if line.startswith('sense ') and (' C1 ' if j==0 else ' L1 ') in line).split()[-1] for j in range(2)]
 outs=[next(line for line in b.splitlines() if line.startswith('drive ') and (' S1 ' if j==0 else ' S2 ') in line).split()[1] for j in range(2)]
 lag=next(s for s in g.splitlines() if s.startswith('block ') and ' delay ' in s).split()[1]
 if fault=='limit64':rates[2]=64;rates[4]=64
 if fault=='near-period':rates[0]=D('2.00000000000000044408920985')
 if fault=='noninteger':rates[0]=D('1.25')
 if fault=='excess':rates[1]=65
 if fault=='same':rates=[2]*5
 hs=['capHold','coilHold','leftAct','rightAct'] if variant!='renamed' else ['q52','q51','q50','q49']
 periods=[str(D(z)/32) for z in rates]
 w=[];start=g.index('wire ');s=g[:start];rest=g[start:].splitlines()
 for a,u,v in zip(hs,['V','A','V','V'],periods):s+='block '+a+' hold '+u+' '+v+'\n'
 for line in rest:
  st,src,dst=line.split()
  if src in ids:src=hs[ids.index(src)]
  if src in outs:src=hs[2+outs.index(src)]
  w.append('wire '+src+' '+dst)
 for src,dst in zip(ids+outs,hs):w.append('wire '+src+' '+dst)
 if variant=='renamed':w=w[::-1]
 g=s+'\n'.join(w)+'\n';g=g.replace('block '+lag+' delay V 0.03125','block '+lag+' delay V '+periods[-1])
 for j,o in enumerate(outs):b=b.replace('drive '+o+' ->','drive '+hs[2+j]+' ->')
 b=b[b.index('multiport\n',b.index('plant '))+len('multiport\n'):]
 # Preserve prior manifest order independent of label placement.
 base='ruat-feedback-bindings 11\nprofile sampled-native-multirate\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\nplant timed-holds multiport\n'
 b=base+b
 for j,(i,v) in enumerate(zip(hs+[lag],periods)):
  rid='clock'+str(j);role=i+'.period';b=b.replace('[controller-database]',f'parameter {role} {rid}@1\n[controller-database]')+'\t'.join([rid,'1',v,'s','demo','Synthetic per-port storage rates','role='+role+'; zero-phase commensurate local tick'])+'\n'
 if fault=='second-memory':
  ph='0.0625';g=g.replace('block alpha sum V ++++','block alpha sum V +++++').replace('wire capHold lag','block Ki gain V/s 0.625 V/A/s A\nblock Acc discrete_integrator V '+ph+' -0.1875\nwire coilHold Ki\nwire Ki Acc\nwire Acc alpha.4\nwire capHold lag')
  for key,id,val,unit in [('Ki.gain','secondk','0.625','V/A/s'),('Acc.period','secondp',ph,'s'),('Acc.initial','secondd','-0.1875','V')]:
   b=b.replace('[controller-database]',f'parameter {key} {id}@1\n[controller-database]')+'\t'.join([id,'1',val,unit,'demo','Synthetic second state','role='+key+'; signed accumulator local rate'])+'\n'
  b=b.replace('[controller-database]','observe integ Acc\n[controller-database]')
 if fault=='phase':g=g.replace('block '+hs[0]+' hold V '+periods[0],'block '+hs[0]+' hold V '+periods[0]+' phase 0.001')
 if fault=='skip-input':g=g.replace('wire '+hs[0]+' '+lag,'wire '+ids[0]+' '+lag)
 if fault=='skip-output':b=b.replace('drive '+hs[2]+' ->','drive '+outs[0]+' ->');g=g.replace('wire '+hs[2]+' view0','wire '+outs[0]+' view0').replace('block '+hs[2]+' hold V '+periods[2]+'\n','').replace('wire '+outs[0]+' '+hs[2]+'\n','');b='\n'.join(z for z in b.split('\n') if not z.startswith('parameter '+hs[2]+'.period ') and not z.startswith('clock2\t'))
 if fault=='cycle':g=g.replace('wire ref0 alpha.0','wire leftAct alpha.0')
 return p,db,m,g,b
