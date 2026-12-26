"""Offline protocol checks. No write to the capture or command under test."""
import hashlib,json,pathlib,subprocess,tempfile,shutil
from pathlib import Path
r=Path(__file__).resolve().parent;e=r/'adapter/target/release/ruat-recording-ingress'
fixture=r/'studied/g305multi/rc'
g=(r/'authority/catalog-v2.tsv').read_bytes()
pin="83cc76e471e874769c9247759bee19d72c66eafd540b1ee4a8dfec5624757136"
def sha(b):return hashlib.sha256(b).hexdigest()
assert len(g)==1518 and sha(g)==pin
def state(p):return {str(f.relative_to(p)):sha(f.read_bytes()) for f in p.rglob('*') if f.is_file()}
with tempfile.TemporaryDirectory() as x:
 x=Path(x);a=x/'authority.tsv';case=x/'capture';shutil.copytree(fixture,case)
 def cli(*args):
  return subprocess.run([e,*args],timeout=5,capture_output=True,check=False)
 def refuse(args,receipt):
  before=state(case);c=cli(*args)
  assert c.returncode==2 and not c.stdout and before==state(case),receipt
  print('REFUSE:',receipt)
 def withcat(p):return ('--catalog',p,case,'rc','voltage','tokens')
 args=withcat(a);a.write_bytes(g)
 out=cli(*args);assert out.returncode==0 and out.stdout==(case/'voltage.csv').read_bytes()
 b=cli('--catalog',a,case,'rc','voltage','inspect')
 assert b'issuer=RUAT-synthetic-maintainer catalog_revision=2 catalog_sha256='+pin.encode() in b.stdout
 print('ACCEPT byte-identical catalog at a new path and immutable provenance in inspection')
 for label,data in {
  'wrong-schema':g.replace(b'CATALOG\t1',b'CATALOG\t3'),
  'other-issuer':g.replace(b'maintainer',b'submitter'),
  'older-revision':g.replace(b'revision\t2',b'revision\t1'),
  'future-revision':g.replace(b'revision\t2',b'revision\t3'),
  'dropped-case':g.split(b'case\trlc')[0],
  'extra-case':g+g.split(b'case\trlc')[1],
  'duplicate-case':g.replace(b'case\trlc\t3001',b'case\trc\t201'),
  'unauthorized-pin':g.replace(b'1087a',b'0087a'),
  'role-added':g+b'approved\n',
  'unknown-file-slot':g.replace(b'waveforms.csv',b'outputs.txt'),
  'over-cap':g+b' '*4097,
  'raw-record-manifest':(case/'record.json').read_bytes(),
 }.items():
  a.write_bytes(data);refuse(args,label)
 a.write_bytes(g)
 refuse((case,'rc','voltage','tokens'),'no-authority')
 refuse(('--catalog',x/'missing',case,'rc','voltage','tokens'),'absent-catalog')
 l=x/'symbolic';l.symlink_to(a);refuse(withcat(l),'symlink-catalog')
 # Self-consistent changed record and externally supplied list remain unapproved, independent of path.
 f=case/'voltage.csv';m=case/'record.json'
 v0=f.read_bytes();m0=m.read_bytes()
 v=v0.replace(b'0,0.5\n',b'0,0.6\n');assert v!=v0
 m1=m0.replace(sha(v0).encode(),sha(v).encode());assert m1!=m0
 f.write_bytes(v);m.write_bytes(m1)
 refuse(args,'changed-case-with-maintainer-catalog')
 a.write_bytes(g.replace(sha(v0).encode(),sha(v).encode()).replace(sha(m0).encode(),sha(m1).encode()))
 refuse(args,'self-consistent-case-and-catalog')
 a.write_bytes(g);f.write_bytes(v0);m.write_bytes(m0)
 (case/'catalog.tsv').write_bytes(g);refuse(args,'unexpected-in-project-catalog')
print('COMPLETE')
