"""Black-box synthetic physical project gate: independent CRC framing, exact legacy CLI and ideal RC oracle."""
import csv, hashlib, io, json, math, shutil, subprocess, sys, tempfile, zlib
from pathlib import Path
root=Path(__file__).resolve().parent.parent
cli=Path(sys.argv[1]).resolve()
previous=Path(sys.argv[2]).resolve() if len(sys.argv)>2 else cli
case=root/'validation/fixtures/locked_native_rc'
def run(exe,*a,code):
    r=subprocess.run([exe,*a],capture_output=True,timeout=25)
    assert r.returncode==code,(a,code,r.returncode,r.stdout[:500],r.stderr[:500])
    return r.stdout
def H(b):return hashlib.sha256(b).hexdigest()
def frame(lock,deck,pins):
    return b'ruat-workbench-physics 1\n'+b''.join(kind+b' '+str(len(payload)).encode()+b' '+f'{zlib.crc32(payload):08x}'.encode()+b'\n'+payload+b'\n' for kind,payload in [(b'locked-workbench',lock),(b'native-physics',deck),(b'branch-bindings',pins)])+b'end\n'
def rows(b):return list(csv.DictReader(io.StringIO(b.decode())))
def files(p):return {q.name:q.read_bytes() for q in p.iterdir()}
def main():
    with tempfile.TemporaryDirectory() as tmp:
        d=Path(tmp); source=d/'sources';source.mkdir();moved=d/'new location';moved.mkdir()
        old=source/'eq.ruaw'; deck=source/'circuit.physics'; binds=source/'branches.lock'; package=d/'model.ruap'
        eq=root/'projects/rc-locked.ruat';shutil.copyfile(case/'circuit.physics',deck);shutil.copyfile(case/'branches.lock',binds)
        run(previous,'workbench','pack',eq,old,code=0)
        a,b,c=old.read_bytes(),deck.read_bytes(),binds.read_bytes()
        old_inspect=run(previous,'workbench','inspect',old,code=0)
        def wb(op,*args,code=0):return run(cli,'workbench','physical-project-'+op,*args,code=code)
        want=frame(a,b,c)
        before={p:(H(p.read_bytes()),p.stat().st_mtime_ns) for p in [old,deck,binds]}
        wb('migrate',old,deck,binds,package);assert package.read_bytes()==want
        cert=json.loads(wb('inspect',package))
        assert cert['executed'] is False and cert['external_record_input'] is False and cert['numerical_status']=='unchecked' and cert['bound_branches']==3
        assert { (x['record'],x['review'],x['source'],x['conditions']) for x in cert['locked_inputs']['items']}=={(k,'demo','ideal-demo-v1','ideal linear model') for k in ['V5@1','C1u@1','R1k@1']}
        old_print=run(cli,'workbench','inspect',old,code=0);assert old_print==old_inspect
        migrated=moved/'copy.ruap';wb('save-as',package,migrated)
        assert migrated.read_bytes()==want
        saved=moved/'restored-v1.ruaw';wb('unpack-lock',migrated,saved);assert saved.read_bytes()==a
        assert before=={p:(H(p.read_bytes()),p.stat().st_mtime_ns) for p in [old,deck,binds]}
        direct=d/'baseline';run(previous,'physics',deck,direct,code=3)
        source.rename(d/'not-the-original-path');package.unlink()
        # Neither collection nor CLI operations follow implicit record, approval or settings files.
        stale=moved/'copy.ruobs';stale.write_bytes(b'RUAT-OBSERVATION-WORKSPACE\t999\napproved\ttrue\ninject\ttrue\n')
        output=moved/'calc';summary=wb('run',migrated,output,code=3);direct_bytes=files(direct)
        assert set(direct_bytes)=={'waveforms.csv','audit.csv','result.json'} and files(output)==direct_bytes
        assert summary.rstrip()==direct_bytes['result.json'].rstrip() and json.loads(summary)['status']=='unchecked'
        wave=rows(direct_bytes['waveforms.csv']);audit=[x for x in rows(direct_bytes['audit.csv']) if [x[k] for k in ('kind','label','from','to')]==['branch','C','N2','G']]
        assert len(wave)==len(audit)==501;ev=ei=0.
        for i,(w,r) in enumerate(zip(wave,audit,strict=True)):
            t=float(w['time_s']);assert t==min(i*.00001,.005) and r['time_s']==w['time_s']
            vv=5*(-math.expm1(-t/.001));ii=.005*math.exp(-t/.001)
            assert r['voltage_V']==w['Vc_V'] and r['current_A']==w['IC_A']
            ev=max(ev,abs(float(w['Vc_V'])-vv));ei=max(ei,abs(float(w['IC_A'])-ii))
        assert ev<=2e-8 and ei<=2e-11,(ev,ei)
        print(f'501 ideal RC points, V max abs error {ev:.4g} V (limit 2e-8); I {ei:.4g} A (limit 2e-11).')
        print('Old locked workbench inspect byte-identical SHA256',H(old_print),'; original v1 bytes recovered unchanged.')
        print('After relocation (no original sources; invalid neighboring observation ignored) native result triple byte-for-byte equals direct baseline physics:',{name:H(buf) for name,buf in direct_bytes.items()})
        no=d/'must-not-exist';empty=d/'bad.ruap'; count=0
        def bad(payload):
            nonlocal count
            empty.write_bytes(payload);wb('run',empty,no,code=2);assert not no.exists();count+=1
        for payload in [b'',a,b,c,stale.read_bytes(),want[:-1],want+b'approved true\n',want.replace(b'physics 1\n',b'physics 2\n',1),want.replace(b'locked-workbench ',b'unknown-asset ',1),want.replace(b'native-physics ',b'locked-workbench ',1),want.replace(b'1 kohm',b'2 kohm',1),want.replace(b'1 kohm',b'1 kOhm',1),want.replace(str(len(a)).encode(),b'0',1),b'z'*(400*1024)]:
            bad(payload)
        for z in [b.replace(b'1 kohm',b'2 kohm'),b.replace(b'5 V',b'8 V'),b.replace(b'ruat-physics 1',b'ruat-physics 2'),b+b'unknown 1\n',stale.read_bytes()]:bad(frame(a,z,c))
        for z in [c.replace(b'R1k@1',b'R1k@2'),c.replace(b'C N2 G',b'C G N2'),c.replace(b'capacitance C',b'voltage C'),c.replace(b'Vin V5@1',b'R R1k@1'),c.replace(b'C N2 G capacitance C C1u@1\n',b''),c+c.splitlines(True)[-1],c+b'review approved\n']:bad(frame(a,b,z))
        for z in [b'ruat-workbench 2\nend\n',b,stale.read_bytes()]:bad(frame(z,b,c))
        for action,out in [('migrate',migrated),('save-as',saved),('unpack-lock',saved)]:
            if action=='migrate':wb(action,saved,case/'circuit.physics',case/'branches.lock',out,code=2)
            else:wb(action,migrated,out,code=2)
            count+=1
        wb('run',migrated,output,code=2);count+=1
        # Old/generic executable never treats the new asset as an old v1 model.
        run(previous,'workbench','run',migrated,no,code=2);count+=1;assert not no.exists()
        assert files(output)==direct_bytes and migrated.read_bytes()==want and saved.read_bytes()==a
        assert not list(d.rglob('.ruat-stage-*')) and not list(d.rglob('.ruat-physics-stage-*'))
        print(count,'refusals: unsupported frame/role, invalid/recomputed lock facts, misplaced external data and collisions; no new outputs, partial stage or overwritten files.')
if __name__=='__main__':main()
