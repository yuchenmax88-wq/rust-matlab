"""Direct-only stage: no diode-bearing raw host can emit incomplete physical energy."""
import argparse,hashlib,json,subprocess
from pathlib import Path
D=Path(__file__).resolve().parent
CAP=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576']
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path);p.add_argument('--logs',type=Path,required=True);a=p.parse_args()
 logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=False);summary={}
 for fmt,suffix in [('binary','nvmna'),('text','txt')]:
  for schema in (1,2,3):
   args=[str(a.cli.resolve()),'native-physics',str(D/'fixtures'/('forward.'+suffix)),'--format',fmt]
   args+=['--observe','0'] if schema==1 else ['--observe-all']
   if schema==3:args+=['--physical-refinement']
   label=f'{fmt}-v{schema}';out=logs/(label+'.ndjson');err=logs/(label+'.stderr')
   with out.open('wb') as f,err.open('wb') as g:r=subprocess.run(args+CAP,stdout=f,stderr=g)
   (logs/(label+'.status')).write_text(str(r.returncode)+'\n')
   e=err.read_text();assert r.returncode==2 and out.stat().st_size==0 and 'stage=Source cause=Source accepted_prefix=0 emitted_prefix=0 response_bytes=0 reason=WireUnsupportedKind' in e,e
   summary[label]=dict(status=r.returncode,stderr=e,stdout_sha256=hashlib.sha256(out.read_bytes()).hexdigest())
 (logs/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
 print('Actual direct-only raw diode refusals:',len(summary))
if __name__=='__main__':main()
