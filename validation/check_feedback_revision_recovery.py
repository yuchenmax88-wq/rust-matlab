"""Two valid, numerically identical authored circuits with different locked source revisions."""
from pathlib import Path
import json,subprocess,tempfile,sys,hashlib
exe,fixtures,out=(Path(v).resolve() for v in sys.argv[1:]);out.mkdir();pin=json.loads((fixtures/'references/pins.json').read_text())['linear']['result_id'];original=(fixtures/'originals/linear.ruaf').resolve()
def run(d,op,*args,code):
 r=subprocess.run([exe,'workbench','physical-project-'+op,*args],cwd=d,capture_output=True);assert r.returncode==code,(op,r.returncode,r.stderr[:160]);return r
def h(b):return hashlib.sha256(b).hexdigest()
with tempfile.TemporaryDirectory() as td:
 d=Path(td)
 for role in ['physical-database','native-physics','physical-bindings','native-controller','closed-loop-bindings','selection']:run(d,'feedback-extract',original,role,role,pin,code=3)
 # Native input syntax explicitly permits a database BOM and CRLF. Preserve both on recovery.
 raw=(d/'physical-database').read_bytes(); rows=raw.decode().splitlines(); idx=next(i for i,row in enumerate(rows) if row.startswith('field2\t4\t')); fields=rows[idx].split('\t');fields[1]='5';fields[5]='independent synthetic context B';fields[6]='identical setpoint; different conditions and approved byte spelling';rows[idx]='\t'.join(fields);new=b'\xef\xbb\xbf'+('\r\n'.join(rows)+'\r\n').encode();(d/'revised.tsv').write_bytes(new)
 lock=(d/'physical-bindings').read_bytes();assert lock.count(b' field2@4\n')==1;(d/'revised.map').write_bytes(lock.replace(b' field2@4\n',b' field2@5\n'))
 run(d,'pack-mixed','revised.tsv','native-physics','physical-bindings','bad-plant',code=2);assert not(d/'bad-plant').exists()
 run(d,'pack-mixed','revised.tsv','native-physics','revised.map','plant',code=0)
 run(d,'feedback-pack','plant','native-controller','closed-loop-bindings','source',code=0)
 run(d,'feedback-seal','source','selection','alternate',code=3)
 newpin=json.loads(run(d,'feedback-id','alternate',code=3).stdout)['identity'];assert newpin!=pin
 r=run(d,'feedback-extract','alternate','physical-database','rejected',pin,code=2);assert b'C19_PIN' in r.stderr and not (d/'rejected').exists()
 run(d,'feedback-extract','alternate','physical-database','recover',newpin,code=3);assert (d/'recover').read_bytes()==new
 run(d,'feedback-waves',original,'original-waves',pin,code=3);run(d,'feedback-waves','alternate','changed-waves',newpin,code=3);assert (d/'original-waves').read_bytes()==(d/'changed-waves').read_bytes()
 summary={'same_wave_sha':h((d/'changed-waves').read_bytes()),'first_id':pin,'second_id':newpin,'old_database_sha':h(raw),'new_stored_database_sha':h(new),'recovered_database_sha':h((d/'recover').read_bytes()),'distinct_revision':{'old':'field2@4','new':'field2@5'},'BOM_CRLF_preserved':True,'wrong_revision_refused_no_destination':True,'wrong_result_pin_refused_no_destination':True}
 (out/'recovered-database.tsv').write_bytes(new);(out/'revised-map').write_bytes((d/'revised.map').read_bytes());(out/'sealed-alternate.ruaf').write_bytes((d/'alternate').read_bytes());(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary))
