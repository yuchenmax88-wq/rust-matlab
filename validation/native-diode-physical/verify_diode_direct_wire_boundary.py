"""N2d9 frozen parent no-diode compatibility; N2d10 actual diode wire admission."""
import argparse,hashlib,json,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parent
def run(args,out,k):
 p=out/(k+'.ndjson');e=p.with_suffix('.stderr')
 with p.open('wb') as fo,e.open('wb') as fe:r=subprocess.run(args,stdout=fo,stderr=fe)
 p.with_suffix('.status').write_text(str(r.returncode)+'\n')
 return r.returncode,p,e.read_text()
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path);p.add_argument('--source',required=True,type=Path);p.add_argument('--logs',required=True,type=Path);a=p.parse_args()
 s=a.source.resolve();out=a.logs.resolve();out.mkdir(exist_ok=False,parents=True)
 sys.path.insert(0,str(s/'validation/native-vccs-physical'));import verify_vccs_full as v
 baseline=json.loads((ROOT/'parent-raw.json').read_text());cli=str(a.cli.resolve())
 for k,o in baseline.items():
  args=[str(s/x) if x.startswith('validation/') else x for x in o['args']]
  status,path,err=run([cli]+args+v.CAP,out,k)
  data=path.read_bytes()
  assert status==0 and not err,(k,err)
  assert hashlib.sha256(data).hexdigest()==o['sha256'] and len(data)==o['bytes'],k
  assert data==(ROOT/'parent-raw'/o['file']).read_bytes(),k
  last=json.loads(data.splitlines()[-1])
  assert last.get('work_spent')==o['logical_work'] and last.get('peak_resident_bytes')==o['peak'],k
 admitted=0
 for fmt,suf in [('binary','nvmna'),('text','txt')]:
  deck=s/'validation/native-vccs-physical/fixtures'/('diode.'+suf)
  for mode,selection in [('single',['--observe','0']),('all',['--observe-all']),('refined',['--observe-all','--physical-refinement'])]:
   for profile in ['default','original']+([] if mode=='single' else ['projected']):
    flags=[] if profile=='default' else ['--'+profile+'-defect']
    status,path,err=run([cli,'native-physics',str(deck),'--format',fmt]+selection+flags+v.CAP,out,'diode-'+fmt+'-'+mode+'-'+profile)
    assert status==0 and not err,(mode,profile,err)
    rows=[json.loads(t) for t in path.read_bytes().splitlines()]; assert rows[0]['diode_devices']==1 and rows[1]['physical']['diode']==dict(device_count=1,absorbed_w=0.,interval_work_j=None) and rows[-1]['accepted_prefix']==rows[-1]['emitted_prefix']==1
    admitted+=1
  for mode in ['native-physics-series','native-physics-refined-series']:
   status,path,err=run([cli,'workbench',mode,str(deck),'--format',fmt,'--observe-all','--series-index','0','--series-input-bytes','65536','--series-output-bytes','65536']+v.CAP,out,'diode-'+fmt+'-'+mode)
   assert status==0 and not err,(mode,err)
   rows=[json.loads(t) for t in path.read_bytes().splitlines()]; assert rows[0]['diode_devices']==1 and rows[0]['physical_scope']=='selected-va-only' and rows[-1]['complete_prefix']==1
   admitted+=1
 print(json.dumps({'actual_no_diode_raw_and_receipts_identical':len(baseline),'actual_wire_diode_admissions':admitted},indent=2))
if __name__=='__main__':main()
