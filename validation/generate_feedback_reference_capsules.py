"""Author C20 independent references using only fixed independent original CSVs + public selection fixtures.
UU: python3 -B validation/generate_feedback_reference_capsules.py INDEPENDENT_CSV_DIRECTORY NEW_OUTPUT
"""
from pathlib import Path
from decimal import Decimal as D,localcontext
import binascii,csv,hashlib,io,json,sys
files={'linear':('three-reverse-32.csv','69aaccf767a333f543d3dd8a6ed7c5aca2349958601586a2932bc4029e5a6cd4','C14-80-digit-state-space','5abe732e92906f819cc3e7f2b0e21e5680f59627a0c67257261f427372a82d26'),
 'diode':('shunt-32.csv','ab5a350e32df7549571b4e451111f88535cdbafea1d6fce8f1598fd5b4855b3e','C15-54-digit-nonlinear-fixed-point','b6a9929f5ccae2e987873e374b14098579cd45ee1e7166dbc93088d19317d8f8'),
 'scheduled':('two-rails_32.csv','5f327d6397867d7443487861bccbbdc49efa02bec14799538a4d2a2d5218b973','C16-piecewise-state-space','395c3dafd1845da6a2389e12692ca4fd300299ab83455ce136df811e3455408e'),
 'switched':('switched-2x3_32.csv','36fc9a6bceec15d2a9fe4de7a7a5be44a7132529218a34163b93e006e51f20e8','C17-multirate-piecewise-state-space','8077669b1d80a1fecb6eebc411f3430c19810820a9c6991ae53b5de689a2df70')}
h=lambda b:hashlib.sha256(b).hexdigest()
def frame(fields):
 s=b'ruat-feedback-reference 1\n'
 for k,v in fields.items():s+=f'{k} {len(v)} {binascii.crc32(v):08x}\n'.encode()+v+b'\n'
 return s+b'end\n'
def generate(src,d):
 d.mkdir();root=Path(__file__).resolve().parent/'fixtures';summary={}
 for k,(name,sha,rev,result_pin) in files.items():
  raw=(src/name).read_bytes();assert h(raw)==sha
  view=(root/('g3_result_identity' if k in ('linear','scheduled') else 'g3_result_workspace')/(k+'.view')).read_bytes()
  channels=[(l.split()[0],l.split()[-1]) for l in view.decode().splitlines()[1:]]
  b=io.StringIO();w=csv.writer(b,lineterminator='\n');w.writerow(['time_s']+[f'{n}_{u}' for n,u in channels]);held=None
  with localcontext() as ctx:
   ctx.prec=80
   for r in csv.DictReader(io.StringIO(raw.decode())):
    q=lambda n:D(r[n])
    if k=='linear':
     x,y,i=map(q,['C1_V','C2_V','L1_A'])
     if q('tick'):held=y
     row=[q('time_s'),x,y,i,held,q('S1_V'),q('S2_V'),q('S3_V'),q('prior_S1_V'),q('right_source_W'),(D('.1875')*x*x+D('.25')*y*y)/2,D('.4375')*i*i/2]
    elif k=='diode':
     x,i=q('x_C1_V'),q('x_L1_A')
     if q('tick'):held=i
     row=[q('t'),x,i,q('u_0'),q('prior_0'),held,q('u_1'),q('right_source_W'),D('.1875')*x*x/2,D('.4375')*i*i/2,q('right_D1_W')]
    else:
     x,i=q('state_C1_V'),q('state_L1_A');row=[q('t'),x,i,q('command_S1_V'),q('before_S1_V'),q('input_L1_A'),q('command_S2_V'),q('right_source_W'),D('.1875')*x*x/2,D('.4375')*i*i/2,q('left_W1_A')]
    w.writerow(row)
  origin=f'ruat-reference-origin 1\noriginal-sha256 {sha}\nprojection ruat-synthetic-BE-channels/1:{k}\nresult-id {result_pin}\n'.encode()
  evidence=('ruat-reference 1\nsource Independent Decimal engineering model: '+name+'\nrevision '+rev+'\nconditions synthetic BE discrete trajectory; native left/right/held selection; fixed authoring revision\n'+''.join(f'tolerance {n} '+{'V':'2e-10','A':'3e-10','W':'4e-10','J':'3e-12'}[u]+' 0\n' for n,u in channels)).encode()
  capsule=frame({'origin':origin,'original-reference':raw,'selection':view,'evidence':evidence,'reference-waves':b.getvalue().encode()})
  (d/(k+'.ruaref')).write_bytes(capsule);summary[k]=dict(result_id=result_pin,reference_sha256=h(capsule),original_sha256=sha,revision=rev)
 (d/'pins.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary))
if __name__=='__main__':generate(Path(sys.argv[1]),Path(sys.argv[2]))
