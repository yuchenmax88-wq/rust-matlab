"""Independent lexical projection of genuine parent recorded output, not a solver or forged receipt."""
import argparse,hashlib,json,re,struct,subprocess,sys
from pathlib import Path
D=Path(__file__).resolve().parent
class RawDecimal(str):pass
def sha(data):return hashlib.sha256(data).hexdigest()
def wire(x):
 if isinstance(x,RawDecimal):return str(x)
 if isinstance(x,dict):return '{'+','.join(json.dumps(k)+':'+wire(v) for k,v in x.items())+'}'
 if isinstance(x,list):return '['+','.join(wire(v) for v in x)+']'
 return json.dumps(x,separators=(',',':'),ensure_ascii=True)
def line(x):return (wire(x)+'\n').encode()
def fbits(x):return struct.pack('>d',float(x)).hex()
def unique(items):
 d=dict(items);assert len(d)==len(items);return d
def parse(raw):return json.loads(raw,parse_float=RawDecimal,object_pairs_hook=unique)
SCOPE='native-workbench-selected-refined-series-v2'
STRICT='native-workbench-selected-series-v1'
def projection(raw,index,refined):
 schema=2 if refined else 1;scope=SCOPE if refined else STRICT
 h=None;active=None;selected=None;repair=None;count=0;complete=0;out=[];offset=0;boundary={};footer=False
 for rawline in raw.splitlines(keepends=True):
  assert rawline.endswith(b'\n');o=parse(rawline);k=o['kind'];n=len(rawline);assert not footer
  assert o['schema']==(3 if refined else 2)
  if k=='header':
   assert h is None;h=o;assert h['observe_start']<=index<h['observe_start']+h['observe_count']
   q={'schema':schema,'kind':'series_header','scope':scope}
   if refined:q.update(raw_schema=3,physical_refinement='one-full-strict-descent')
   q.update(index=index,unit='V' if index<h['nodes'] else 'A',targets=h['targets'],observe_start=h['observe_start'],observe_count=h['observe_count'])
   out.append(line(q));boundary['header']=[offset,offset+n]
  elif k=='state_begin':
   assert active is None and o['ordinal']==complete and fbits(o['time'])==o['time_bits'];active=o;selected=None;repair=None
  elif k=='physical_refinement':
   assert refined and active['repair_expected'] and o['ordinal']==complete and repair is None
   repair=dict(o['witness']);repair.update(first_x_owner=o['first_x_owner'],final_x_owner=o['final_x_owner'],eligibility_authorized=o['eligibility_work']['authorized'])
   assert repair=={'record':1,'branch_row':1,'signed_lower_bits':'3cb0000000000000','signed_upper_bits':'3cb0000000000000','defect_upper_bits':'3cb0000000000000','local_scale_bits':'3cc8000000000000','threshold_bits':'39e8000000000000','first_x_owner':[15,9],'final_x_owner':[18,10],'eligibility_authorized':64}
  elif k=='observations':
   assert active is not None and o['ordinal']==complete
   for row in o['values']:
    if row['index']==index:
     assert selected is None and fbits(row['value'])==row['bits'];selected=row
  elif k=='state_end':
   assert selected is not None and active is not None and o['ordinal']==complete
   assert selected['unit']==('V' if index<h['nodes'] else 'A')
   if refined:assert (repair is not None)==active['repair_expected']
   q={'schema':schema,'kind':'point','ordinal':complete,'time_bits':active['time_bits'],'time':active['time'],'index':index,'unit':selected['unit'],'value_bits':selected['bits'],'value':selected['value']}
   if refined:q['physical_refinement']=repair
   out.append(line(q));count+=repair is not None;complete+=1;active=None;selected=None;repair=None
  elif k=='end':
   assert active is None and complete==h['targets']==o['accepted_prefix']==o['emitted_prefix'];assert o['response_before_end']==offset
   q={'schema':schema,'kind':'series_end','scope':scope,'complete_prefix':complete,'accepted_prefix':o['accepted_prefix'],'producer_emitted_prefix':o['emitted_prefix'],'producer_response_bytes':offset+n,'consumer_received_bytes':offset+n,'consumer_committed_bytes':offset+n,'projected_before_end':sum(map(len,out))}
   if refined:q['completed_repairs']=count
   out.append(line(q));footer=True;boundary['end']=[offset,offset+n]
  else:raise AssertionError(k)
  if o.get('ordinal')==8:boundary[k]=[offset,offset+n]
  offset+=n
 assert active is None and h is not None
 return out,dict(complete=complete,repairs=count,footer=footer,raw_bytes=offset,raw_sha256=sha(raw),projected_sha256=sha(b''.join(out)),line_bytes=list(map(len,out)),boundary=boundary)
# The exact historical streams are still evaluated with the explicit
# original comparator. For these fixtures the actual N2d6b projected
# profile was already exercised: RC18 retains its genuine strict refusal
# and its refined repair. Default selection should reproduce that outcome.
def expected_projected(raw):
 lines=raw.splitlines(keepends=True)
 old=b'"direction_profile":"exact-original-defect-refinement"'
 new=b'"direction_profile":"exact-original-projected-defect-refinement"'
 assert lines and lines[0].count(old)==1
 delta=len(new)-len(old);lines[0]=lines[0].replace(old,new)
 last=parse(lines[-1])
 if last['kind']=='end':
  # Existing exact historical bytes stay the oracle, only real response
  # accounting follows the ten-byte longer truthful policy label.
  last['response_before_end']+=delta
  last['payload_before_end']+=delta
  lines[-1]=line(last)
 return b''.join(lines)

def cases():
 for fmt in ('binary','text'):
  for sel in ('all','0:1','1:1'):
   for idx in ([0,1] if sel=='all' else [int(sel[0])]):
    yield ('rc-'+fmt+'-'+sel.replace(':','_')+'-'+str(idx),'rc',fmt,sel,idx,True,'refined-'+fmt+'-'+sel.replace(':','_'),18)
  for kind,n in [('ramp',6),('ratio',2),('exterior',3)]:
   for idx in (0,1):yield (kind+'-'+fmt+'-'+str(idx),kind,fmt,'all',idx,True,kind+'-'+fmt,n)
  for idx in (0,1):yield ('strict-'+fmt+'-'+str(idx),'rc',fmt,'all',idx,False,'strict-'+fmt,8)
 for idx in (99999,100000):yield ('scale-range-'+str(idx),'scale','binary','99999:2',idx,True,'scale-99999_2',5)
def prepare(rawdir):
 result={}
 for label,kind,fmt,sel,idx,refined,base,n in cases():
  raw=(rawdir/(base+'.ndjson')).read_bytes();_,r=projection(raw,idx,refined);assert r['complete']==n
  err=(rawdir/(base+'.stderr')).read_text();status=int((rawdir/(base+'.status')).read_text())
  result[label]=dict(kind=kind,fmt=fmt,sel=sel,index=idx,refined=refined,raw_prefix=base,n=n,native_status=status,native_stderr=err,**r)
 return result
def consumer(prefix,code,offset,received,committed,complete,projected,producer):
 return f'{prefix} cause={code} offset={offset} received_bytes={received} committed_bytes={committed} complete_prefix={complete} projected_bytes={projected} producer={producer}\n'
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path,nargs='?');p.add_argument('--logs',type=Path);p.add_argument('--validation',type=Path);p.add_argument('--disabled-cli',type=Path);p.add_argument('--prepare',type=Path);p.add_argument('--scale',choices=['none','range'],default='range');a=p.parse_args()
 if a.prepare:
  print(json.dumps(prepare(a.prepare),indent=2));return
 assert a.cli and a.logs and a.validation
 sys.path.insert(0,str(a.validation.resolve()));import verify_cli as rawv
 cli=a.cli.resolve();logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=True);ref=json.loads((D/'reference.json').read_text())
 rawpaths={};scores={};projected={};actual={}
 decknames={'rc':'nonmonotonic_rc','ramp':'rc_ramp','ratio':'ratio_refusal','exterior':'exterior_refusal'}
 if a.scale!='none':
  scale=logs/'connected100k.nvmna';assert json.loads(subprocess.check_output([sys.executable,'-B',str(a.validation/'generate_scale.py'),str(scale)]))==rawv.SCALE
 def command(c,deck,in_cap=1<<20,out_cap=1<<20,extension=None,exe=cli):
  cmd='native-physics-refined-series' if c['refined'] else 'native-physics-series'
  sel=['--observe-all'] if c['sel']=='all' else ['--observe-range',c['sel']]
  return [str(exe),'workbench',cmd,str(deck),'--format',c['fmt']]+sel+['--series-index',str(c['index']),'--series-input-bytes',str(in_cap),'--series-output-bytes',str(out_cap)]+(rawv.LARGE if c['kind']=='scale' else rawv.CAP)+(extension or [])
 for label,c in ref.items():
  if c['kind']=='scale' and a.scale=='none':continue
  deck=scale if c['kind']=='scale' else rawv.FIX/(decknames[c['kind']]+('.nvmna' if c['fmt']=='binary' else '.txt'))
  base=c['raw_prefix']
  if base not in rawpaths:
   old_q=logs/(base+'.original.ndjson');cmd=rawv.args(cli,deck,c['fmt'],c['sel'],c['refined'],c['kind']=='scale')
   old_status,old_err=rawv.run(cmd,old_q)
   assert (old_status,old_err)==(c['native_status'],c['native_stderr']),(label,old_status,old_err)
   old_raw=old_q.read_bytes();assert sha(old_raw)==c['raw_sha256'],label
   _,old_m=projection(old_raw,c['index'],c['refined'])
   assert all(c[k]==v for k,v in old_m.items()),(label,old_m)
   q=logs/(base+'.raw.ndjson');assert cmd.count('--original-defect')==1;cmd.remove('--original-defect')
   status,err=rawv.run(cmd,q)
   expected=expected_projected(old_raw)
   # Preserve exact failure diagnostic and charge the longer real header.
   expected_err=old_err.replace('response_bytes='+str(len(old_raw)), 'response_bytes='+str(len(expected))) if old_err else ''
   assert (status,err)==(old_status,expected_err),(label,status,err)
   assert q.read_bytes()==expected,label
   if c['refined']:
    # Prior independent Fraction/physical oracle; range RC must use actual all-state base.
    allbase='refined-'+c['fmt']+'-all';prior=scores.get(allbase) if c['kind']=='rc' and c['sel']!='all' else None
    state,_=rawv.score(q,c['kind'],c['fmt'],c['sel'],deck.stat().st_size,c['n'],prior);scores[base]=state
   rawpaths[base]=q
  _,historical=projection((logs/(base+'.original.ndjson')).read_bytes(),c['index'],c['refined'])
  assert all(c[k]==v for k,v in historical.items()),(label,historical)
  lines,m=projection(rawpaths[base].read_bytes(),c['index'],c['refined'])
  assert (m['complete'],m['repairs'],m['footer'])==(c['complete'],c['repairs'],c['footer']),(label,m)
  out=logs/(label+'.ndjson');status,err=rawv.run(command(c,deck),out)
  current_err=c['native_stderr'].replace('response_bytes='+str(c['raw_bytes']), 'response_bytes='+str(m['raw_bytes'])) if c['native_stderr'] else ''
  assert (status,err)==(c['native_status'],current_err),(label,status,err)
  assert out.read_bytes()==b''.join(lines),label
  projected[label]=({**c,**m},deck,lines);actual[label]=m
 c,deck,L=projected['rc-binary-all-0'];b=c['boundary'];prefix='native-physics-refined-series';oldprefix='native-physics-series'
 prior=sum(map(len,L[:9]));after=sum(map(len,L[:10]));before_end=sum(map(len,L[:-1]));full=sum(map(len,L))
 def captest(label,input_cap,output_cap,want_lines,code,offset,received,complete,charged,producer,frame,rawcharged,active,obs,repair_emitted):
  out=logs/(label+'.ndjson');status,err=rawv.run(command(c,deck,input_cap,output_cap),out);parts=err.splitlines(keepends=True)
  assert status==2 and out.read_bytes()==b''.join(want_lines),(label,status,err)
  assert parts[-1]==consumer(prefix,code,offset,received,offset,complete,charged,producer),(label,err)
  if producer=='ok':assert len(parts)==1
  else:
   assert len(parts)==2;(native,)=parts[:-1];z=rawv.diagnostic(native)
   assert z['cause']=='OutputIo' and z['stage']==('OutputEnd' if frame=='end' else 'OutputState')
   assert z['frame']==frame and int(z['response_bytes'])==rawcharged,(label,native)
   assert (int(z['accepted_prefix']),int(z['emitted_prefix']))==((18,18) if frame=='end' else (active+1,active))
   assert z['active_ordinal']==('none' if frame=='end' else str(active))
   assert z['observations_emitted']==str(obs) and z['repair_emitted']==str(repair_emitted).lower()
   assert z['repair_expected']==str(active==8).lower() and z['state_begin_emitted']==str(frame not in ('state_begin','end')).lower()
   if frame!='end':assert z['frame_ordinal']==str(active)
  actual[label]={'complete':complete,'error':code,'native':producer,'offset':offset,'received':received,'charged':charged}
 # Actual native writer passes one complete raw line; denied fragment adds no received bytes; native charged raw bytes before calling sink.
 captest('raw-evidence-one-short',b['physical_refinement'][1]-1,full,L[:9],'InputLimit',b['physical_refinement'][0],b['physical_refinement'][0],8,prior,'error','physical_refinement',b['physical_refinement'][1],8,0,False)
 captest('raw-state-end-one-short',b['state_end'][1]-1,full,L[:9],'InputLimit',b['state_end'][0],b['state_end'][0],8,prior,'error','state_end',b['state_end'][1],8,2,True)
 # At exact StateEnd cap, next accepted state begin attempted; obtain next raw frame end from genuine parent.
 actualraw=rawpaths[c['raw_prefix']].read_bytes();nextend=b['state_end'][1]+len(actualraw[b['state_end'][1]:].splitlines(keepends=True)[0])
 captest('raw-exact-repair-complete',b['state_end'][1],full,L[:10],'InputLimit',b['state_end'][1],b['state_end'][1],9,after,'error','state_begin',nextend,9,0,False)
 captest('projected-repair-one-short',1<<20,after-1,L[:9],'OutputLimit',b['state_end'][0],b['state_end'][1],8,prior,'error','state_end',b['state_end'][1],8,2,True)
 captest('raw-footer-one-short',b['end'][1]-1,full,L[:-1],'InputLimit',b['end'][0],b['end'][0],18,before_end,'error','end',b['end'][1],None,0,False)
 captest('projected-end-one-short',1<<20,full-1,L[:-1],'OutputLimit',b['end'][1],b['end'][1],18,before_end,'ok',None,0,None,0,False)
 missing=logs/'missing.nvmna';assert not missing.exists()
 for label,ext,inp,outp,strict in [('redundant',['--physical-refinement'],1,1,False),('single-observe',['--observe','0'],1,1,False),('selection-conflict',['--observe-range','0:1'],1,1,False),('zero-input',[],0,1,False),('zero-output',[],1,0,False),('old-conflict',['--physical-refinement'],1,1,True)]:
  cc={**c,'refined':not strict};q=logs/(label+'.ndjson');status,err=rawv.run(command(cc,missing,inp,outp,ext),q)
  assert status==2 and not q.stat().st_size and err==consumer(oldprefix if strict else prefix,'InvalidOptions',0,0,0,0,0,'none'),(label,err)
  actual[label]='InvalidOptions'
 # The actual topology is discovered by genuine producer header, never guessed in option parser.
 cc={**c,'index':2};q=logs/'selected-outside.ndjson';status,err=rawv.run(command(cc,deck),q);parts=err.splitlines(keepends=True)
 assert status==2 and not q.stat().st_size and len(parts)==2 and parts[-1]==consumer(prefix,'Selection',0,b['header'][1],0,0,0,'error'),err
 z=rawv.diagnostic(parts[0]);assert z['cause']=='OutputIo' and z['stage']=='OutputHeader' and z['frame']=='header' and int(z['response_bytes'])==b['header'][1]
 actual['selected-outside']='Selection'
 if a.disabled_cli:
  q=logs/'disabled.ndjson';status,err=rawv.run(command(c,missing,exe=a.disabled_cli.resolve()),q);assert status==2 and not q.stat().st_size and err==prefix+' disabled\n';actual['disabled']='disabled'
 (logs/'summary.json').write_text(json.dumps(actual,indent=2)+'\n');print('actual independent series cases',len(actual),'passed')
if __name__=='__main__':main()
