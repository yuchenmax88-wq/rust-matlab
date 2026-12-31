"""N2d9 frozen actual parent no-diode raw compatibility and explicit wire block."""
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
 refuses=0
 for fmt,suf in [('binary','nvmna'),('text','txt')]:
  deck=s/'validation/native-vccs-physical/fixtures'/('diode.'+suf)
  for mode,selection in [('single',['--observe','0']),('all',['--observe-all']),('refined',['--observe-all','--physical-refinement'])]:
   for profile in ['default','original']+([] if mode=='single' else ['projected']):
    flags=[] if profile=='default' else ['--'+profile+'-defect']
    status,path,err=run([cli,'native-physics',str(deck),'--format',fmt]+selection+flags+v.CAP,out,'diode-'+fmt+'-'+mode+'-'+profile)
    assert status==2 and path.stat().st_size==0 and 'stage=Source cause=Source accepted_prefix=0 emitted_prefix=0 response_bytes=0 reason=WireUnsupportedKind' in err,(mode,profile,err)
    refuses+=1
  for mode in ['native-physics-series','native-physics-refined-series']:
   status,path,err=run([cli,'workbench',mode,str(deck),'--format',fmt,'--observe-all','--series-index','0','--series-input-bytes','65536','--series-output-bytes','65536']+v.CAP,out,'diode-'+fmt+'-'+mode)
   assert status==2 and path.stat().st_size==0 and 'stage=Source cause=Source accepted_prefix=0 emitted_prefix=0 response_bytes=0 reason=WireUnsupportedKind' in err,(mode,err)
   refuses+=1
 print(json.dumps({'actual_no_diode_raw_and_receipts_identical':len(baseline),'actual_wire_diode_source_refusals_no_output':refuses},indent=2))
if __name__=='__main__':main()
