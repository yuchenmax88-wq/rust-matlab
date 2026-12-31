"""Replay actual exact final N2d9 raw/fee/peak/payload all modes/default aliases."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent
CAP=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576']
p=argparse.ArgumentParser();p.add_argument('cli',type=Path);p.add_argument('--source',required=True,type=Path);p.add_argument('--logs',required=True,type=Path);a=p.parse_args()
out=a.logs.resolve();out.mkdir(exist_ok=False,parents=True)
base=json.loads((ROOT/'parent-raw.json').read_text())
for k,c in base.items():
 args=[str(a.source.resolve()/v) if v.startswith('validation/') else v for v in c['args']]
 r=subprocess.run([str(a.cli.resolve())]+args+CAP,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 (out/(k+'.ndjson')).write_bytes(r.stdout);(out/(k+'.stderr')).write_bytes(r.stderr);(out/(k+'.status')).write_text(str(r.returncode)+'\n')
 assert r.returncode==c['status'] and r.stderr==(ROOT/'parent-raw'/(k+'.stderr')).read_bytes(),k
 assert len(r.stdout)==c['bytes'] and hashlib.sha256(r.stdout).hexdigest()==c['sha256'],k
 assert r.stdout==(ROOT/'parent-raw'/(k+'.ndjson')).read_bytes(),k
print(json.dumps({'no_diode_actual_byte_exact_with_raw_receipts':len(base)},indent=2))
