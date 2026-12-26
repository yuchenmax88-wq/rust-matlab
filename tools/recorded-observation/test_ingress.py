from pathlib import Path
import hashlib,json,shutil,subprocess,sys,tempfile
root=Path(__file__).resolve().parent
binary=root/'adapter/target/release/ruat-recording-ingress' if len(sys.argv)==1 else Path(sys.argv[1]).resolve()
fixture=root/'studied/g305multi'
sha=lambda b:hashlib.sha256(b).hexdigest()
def state(p):
    return {str(f.relative_to(p)):(('link',str(f.readlink())) if f.is_symlink() else sha(f.read_bytes())) for f in p.rglob('*') if f.is_file() or f.is_symlink()}
def run(*cmd):
    return subprocess.run([binary,'--catalog',root/'authority/catalog-v2.tsv',*cmd],capture_output=True,timeout=5,check=False)
for family,count in [('rc',201),('rlc',3001)]:
    p=fixture/family
    before=state(p)
    for q in ['voltage','current']:
        r=run(p,family,q,'tokens')
        assert r.returncode==0 and not r.stderr and r.stdout==(p/(q+'.csv')).read_bytes()
        assert len(r.stdout.splitlines())-1==count
        text=run(p,family,q,'inspect')
        assert text.returncode==0 and b'role=external-display-only review=pending status=unchecked branch=C from=N2 to=G' in text.stdout
        print(family,q,count,sha(r.stdout))
    assert state(p)==before
cases=0
def check_refuse(p,case,q):
    before=state(p)
    r=run(p,case,q,'tokens')
    assert r.returncode==2 and not r.stdout and before==state(p)
mutations=['as-other-profile','source','target','manifest-byte','role','review','orientation','forged-payload-hashes','hijack-current-by-voltage','other-trace','raw-result','raw-audit','raw-wave','extra','missing','subdir-symlink','file-symlink','overlong','rewritten-json','other-version','parent-dir-symlink']
for m in mutations:
    with tempfile.TemporaryDirectory() as tmp:
        t=Path(tmp);p=t/'case';shutil.copytree(fixture/'rc',p)
        manifest=p/'record.json'
        d=json.loads(manifest.read_bytes());case='rc'
        if m=='as-other-profile': case='rlc'
        elif m in ('source','target','manifest-byte','other-trace','raw-result','raw-audit','raw-wave'):
            f=p/{'source':'source.physics','target':'target.ruaw','manifest-byte':'record.json','other-trace':'current.csv','raw-result':'raw/result.json','raw-audit':'raw/audit.csv','raw-wave':'raw/waveforms.csv'}[m]
            data=bytearray(f.read_bytes());data[-3]^=1;f.write_bytes(data)
        elif m=='hijack-current-by-voltage':shutil.copyfile(p/'voltage.csv',p/'current.csv')
        elif m=='role':d['role']='run-on-open';manifest.write_text(json.dumps(d))
        elif m=='review':d['review']='approved';manifest.write_text(json.dumps(d))
        elif m=='orientation':d['channels']['voltage']['from']='G';manifest.write_text(json.dumps(d))
        elif m=='forged-payload-hashes':
            f=p/'voltage.csv';data=f.read_bytes().replace(b'0,0.5\n',b'0,0.6\n');assert data!=f.read_bytes()
            f.write_bytes(data);old=d['channels']['voltage']['sha256'].encode()
            manifest.write_bytes(manifest.read_bytes().replace(old,sha(data).encode())) # exactly equal record length
        elif m=='extra':(p/'extra.txt').write_text('not in snapshot')
        elif m=='missing':(p/'current.csv').unlink()
        elif m=='subdir-symlink':(p/'raw').rename(t/'raw');(p/'raw').symlink_to(t/'raw',target_is_directory=True)
        elif m=='file-symlink':(p/'target.ruaw').unlink();(p/'target.ruaw').symlink_to(fixture/'rc/target.ruaw')
        elif m=='overlong':
            f=p/'raw/waveforms.csv'
            with f.open('ab') as out:out.write(b'x' * 1000)
        elif m=='rewritten-json':manifest.write_text(json.dumps(d,sort_keys=False))
        elif m=='other-version':manifest.write_bytes(manifest.read_bytes().replace(b'multi-proposal',b'other-proposal'))
        elif m=='parent-dir-symlink':(t/'alias').symlink_to(p,target_is_directory=True);p=t/'alias'
        for q in ['voltage','current']:
            check_refuse(p,case,q);cases+=1
print(len(mutations),'mutation groups,',cases,'refusals with no stdout or record changes')
