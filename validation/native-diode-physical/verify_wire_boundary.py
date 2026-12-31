"""N2d10 actual raw diode wire: positive loss and separate resistor category."""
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
   e=err.read_text();assert r.returncode==0 and not e,e
   rows=[json.loads(t) for t in out.read_bytes().splitlines()]; assert rows[0]['diode_devices']==1 and rows[-1]['accepted_prefix']==rows[-1]['emitted_prefix']==1
   ph=rows[1]['physical']; d=ph['diode']; from decimal import Decimal, localcontext
   with localcontext() as c:
    c.prec=80; want=float((Decimal(1).exp()-1)/16)
   assert d['device_count']==1 and d['interval_work_j'] is None and abs(d['absorbed_w']-want)<=256*2**-52*want and ph['resistor_absorbed_w']==1. and abs(ph['source_delivered_w']-1.-want)<=256*2**-52*(1.+want)
   summary[label]=dict(status=r.returncode,stderr=e,stdout_sha256=hashlib.sha256(out.read_bytes()).hexdigest())
 (logs/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
 print('Actual diode-bearing raw admissions:',len(summary))
if __name__=='__main__':main()
