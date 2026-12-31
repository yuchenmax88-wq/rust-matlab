"""Actual explicit combined CLI profile, unchanged independent physical oracle.
Original full-demand and bounded parent adapters remain untouched."""
import argparse,hashlib,json,struct,subprocess,sys,re
from pathlib import Path
D=Path(__file__).resolve().parent
POLICY='exact-original-projected-defect-refinement'
OLD={
 ('unequal','binary'):'4619f72cd9f5eac2a3208c0e1ca1c4e12aa0ac619684dd8b12ed19805e0de61d',
 ('unequal','text'):'ec1c59a9b78186a40d85f82a12fe1ee260b9a4e628e874cc4cd29ecf2ca52c9e',
 ('absorption','binary'):'5814dedcfc09246a14a7b2588a1ef8e13ddb09f0c4b5340d2399d62d887ccef9',
 ('absorption','text'):'589830967642d7f43e86b1c2ab3175b28eb759207aaf9a6fd248ebe7e4465870',
}
def run(cmd,out):
 with out.open('wb') as f,out.with_suffix('.stderr').open('wb') as e:r=subprocess.run(cmd,stdout=f,stderr=e)
 out.with_suffix('.status').write_text(str(r.returncode)+'\n')
 return r.returncode,out.with_suffix('.stderr').read_text()
def sha(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def score_zero_diode(path):
 rows=[json.loads(t) for t in path.read_text().splitlines()]
 assert rows[0]['kind']=='header' and rows[0]['diode_devices']==1
 states=[row for row in rows if row['kind'] in ('state_begin','accepted')]
 assert len(states)==1 and states[0]['physical']['diode']==dict(device_count=1,absorbed_w=0.,interval_work_j=None)
 assert states[0]['physical']['source_delivered_w']==states[0]['physical']['resistor_absorbed_w']==states[0]['physical']['power_balance_w']==0.
 assert rows[-1]['kind']=='end' and rows[-1]['accepted_prefix']==rows[-1]['emitted_prefix']==1
 return dict(states=1,diode_devices=1,absorbed_w=0.)
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path);p.add_argument('--validation',type=Path,required=True);p.add_argument('--logs',type=Path,required=True);p.add_argument('--scale',choices=['none','range','all'],default='none');a=p.parse_args()
 sys.path.insert(0,str(a.validation.resolve()));import verify_vccs_full as old
 cli=a.cli.resolve();logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=True);summary={}
 cases=old.models()
 def cmd(deck,fmt,projected,refined=False,large=False,sel='all'):
  return [str(cli),'native-physics',str(deck),'--format',fmt]+(['--projected-defect'] if projected else ['--original-defect'])+(['--physical-refinement'] if refined else [])+(['--observe-all'] if sel=='all' else ['--observe-range',sel])+(old.LARGE if large else old.CAP)
 def check_policy(path,refined=False):
  with path.open('rb') as f:
   h=json.loads(next(f));assert h['schema']==(3 if refined else 2) and h['kind']=='header' and h['policy']['direction_profile']==POLICY
   for raw in f:
    o=json.loads(raw);assert o['schema']==h['schema'];assert o['kind']!='physical_refinement'
    if refined and o['kind']=='state_begin':assert o['repair_expected'] is False
    if refined and o['kind']=='end':assert o['repair_expected'] is False and o['repair_emitted'] is False
  return h
 def score_refined(path,name,m):
  # Original numerical scorer accepts schema2; no invented raw or receipt.
  # Independent direct schema3 numeric checks on actual records, not modified wire.
  n=m['n'];xs=old.spec()[name];i=0;pos=None;k=0;count=0;offset=0;footer=False
  for raw in path.open('rb'):
   o=json.loads(raw);assert raw.endswith(b'\n') and not footer and o['schema']==3
   kind=o['kind']
   if kind=='header':assert offset==0 and (o['nodes'],o['devices'],o['unknowns'],o['targets'],o['observe_start'],o['observe_count'])==(n,len(m['rec']),len(m['guess']),len(xs),0,len(m['guess']))
   elif kind=='state_begin':
    assert pos is None and (o['ordinal'],o['lineage'],o['method_tag'],o['predecessor'])==(k,k+1,m['tags'][k],None if k==0 else k)
    assert old.raw_bits(m['targets'][k])==o['time_bits']==old.raw_bits(o['time'])
    p=o['physical'];assert all(0<=p[f]<=64*2**-52 for f in ('max_kcl_relative','max_voltage_source_relative','max_storage_relative'))
    for field,want in xs[k]['physical'].items():
     if field=='energy':
      if want is None:assert p[field] is None
      else:
       for f,x in want.items():
        if f=='kind':assert p[field][f]==x
        else:old.close(p[field][f],x)
       assert abs(p[field]['energy_balance_j'])<=p[field]['energy_allowance_j']
     else:old.close(p[field],want)
    assert o['repair_expected'] is False;pos=0
   elif kind=='observations':
    assert pos is not None and o['ordinal']==k and o['first_index']==pos and o['count']==min(32,len(m['guess'])-pos)
    for v in o['values']:
     assert v['index']==pos and v['unit']==('V' if pos<n else 'A') and old.raw_bits(v['value'])==v['bits'];old.close(v['value'],xs[k]['x'][pos]);pos+=1;count+=1
   elif kind=='state_end':
    assert pos==len(m['guess']) and o['ordinal']==k and o['observe_count']==pos;pos=None;k+=1
   elif kind=='end':
    assert pos is None and k==len(xs) and o['accepted_prefix']==o['emitted_prefix']==k and o['response_before_end']==offset and not o['verified_external'] and not o['lte'];footer=True
   else:raise AssertionError(kind)
   offset+=len(raw)
  assert footer and k==len(xs) and count==k*len(m['guess'])
  return dict(states=k,observations=count,bytes=offset,sha256=sha(path))
 for name,m in cases.items():
  for fmt,suf in [('binary','nvmna'),('text','txt')]:
   deck=a.validation/'fixtures'/(name+'.'+suf)
   if (name,fmt) in OLD:
    out=logs/(name+'-'+fmt+'-old.ndjson');st,err=run(cmd(deck,fmt,False),out)
    assert st==2 and 'reason=Defect' in err and 'accepted_prefix=2 emitted_prefix=2' in err and sha(out)==OLD[name,fmt],err
    summary[name+'-'+fmt+'-old']=dict(status='original_known_refusal',prefix=2,sha256=sha(out))
   # Full original mandatory success. Strict host actually uses new explicit profile.
   out=logs/(name+'-'+fmt+'-projected.ndjson');st,err=run(cmd(deck,fmt,True),out)
   if name=='diode':
    assert st==0 and not err,err;summary[name+'-'+fmt]=score_zero_diode(out)
   elif name=='invalid_sense':
    assert st==2 and 'reason=Sense' in err and not out.stat().st_size,err;summary[name+'-'+fmt]=dict(refusal=err)
   else:
    assert st==0 and not err,(name,fmt,err);check_policy(out);summary[name+'-'+fmt]=old.score(out,name,m)
    if name in ('unequal','absorption'):
     # Same existing refined host; actual complete state and evidence-free
     # physical path because strict profile already passed. No hidden guess.
     out=logs/(name+'-'+fmt+'-projected-refined.ndjson');st,err=run(cmd(deck,fmt,True,True),out);assert st==0 and not err,(name,fmt,err);check_policy(out,True);summary[name+'-'+fmt+'-refined']=score_refined(out,name,m)
 missing=logs/'missing.nvmna';assert not missing.exists()
 for i,flags in enumerate([['--projected-defect','--projected-defect','--observe-all'],['--projected-defect','--observe','0'],['--projected-defect'],['--projected-defect','--observe-range','0:0'],['--projected-defect','--observe-all','--observe-range','0:1']]):
  out=logs/f'options-{i}.ndjson';st,err=run([str(cli),'native-physics',str(missing)]+flags+old.CAP,out);assert st==2 and not out.stat().st_size and err=='native-physics stage=Options cause=InvalidOptions accepted_prefix=0 emitted_prefix=0 response_bytes=0\n',(flags,err)
 for mode in ['native-physics-series','native-physics-refined-series']:
  out=logs/(mode+'-conflict.ndjson');st,err=run([str(cli),'workbench',mode,str(missing),'--projected-defect','--observe-all','--series-index','0','--series-input-bytes','65536','--series-output-bytes','65536']+old.CAP,out);assert st==2 and not out.stat().st_size and err==mode+' cause=InvalidOptions offset=0 received_bytes=0 committed_bytes=0 complete_prefix=0 projected_bytes=0 producer=none\n',err
 if a.scale!='none':
  m=old.scalemodel();deck=logs/'wide100k.nvmna';old.write_binary(deck,m);sel='all' if a.scale=='all' else '99999:4'
  out=logs/'wide100k-projected.ndjson';st,err=run(cmd(deck,'binary',True,False,True,sel),out);assert st==0 and not err,err;check_policy(out);summary['wide100k']=old.score(out,'scale',m,True,sel)
 (logs/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print('actual full projected profile CLI scope:',json.dumps(summary,indent=2))
if __name__=='__main__':main()
