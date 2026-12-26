"""Actual native worker + independent bounded receiver. No WinForms process is invoked.

Usage: python3 check_desktop_science_transport.py CLI INPUT_DIR OUTPUT_DIR
Inputs: files under inputs/ in the C27 evidence bundle. Synthetic data only.
"""
from pathlib import Path
import hashlib, json, subprocess, sys, tempfile
cli, inputs, out = [Path(x).resolve() for x in sys.argv[1:]]
out.mkdir()
H=lambda x: hashlib.sha256(x).hexdigest()
def run(*args, data=None, rc=0):
    r=subprocess.run([cli,'workbench',*args],input=data,capture_output=True,timeout=50)
    assert r.returncode==rc,(args,r.returncode,r.stdout[:160],r.stderr[:100])
    return r.stdout
def two(b):
    h,p=b.split(b'\n\n',1); lines=h.splitlines()
    a,n=(int(line.split()[1]) for line in lines[1:3])
    assert len(p)==a+n
    return lines[0],p[:a],p[a:]
def desktop(pkt):
    # Independent receiver: the input protocol, not engine project parsing.
    head,body=pkt.split(b'\n\n',1); lines=head.decode('ascii').splitlines()
    assert len(lines)==11 and lines[0]=='ruat-science-stage 2'
    ns=[]
    for (name,cap,lo),line in zip([('project',16<<20,1),('preview',8<<20,1),('version',2,1),('capture-start',192,1),('capture',(2<<20)+512,1),('engineering',16<<20,0),('covered',16<<20,0),('selected',16<<20,0)],lines[1:],strict=False):
        key,v=line.split(' '); assert key==name and len(v)<=8 and v.isascii() and v.isdecimal() and str(int(v))==v
        v=int(v);assert lo<=v<=cap;ns.append(v)
    assert lines[9:]==['external not-supplied','identity not-verified']
    n,p,v,s,c,e,r,t=ns;assert s+c+e==n and n+p==len(body) and r<=t and ((r==t==0) if v==1 else (r>0 and e>0))
    raw=body[:n];preview=body[n:];assert preview.decode('utf8').startswith('{"schema":1,"operation":"science-legacy","status":"computed",')
    return ns,raw,raw[s:s+c],raw[s+c:],preview
cases={};refused={};wire_errors={}
with tempfile.TemporaryDirectory() as tmp:
    d=Path(tmp); csv=d/'温度 数据.csv'; csv.write_bytes((inputs/'synthetic.csv').read_bytes())
    for idx,name in enumerate(('capture','old','intended','other','two','noncanonical')):
        n0=('intended' if name=='noncanonical' else name)
        archive=(inputs/(n0+'.rusp')).read_bytes()
        expect,cap,eng=two(archive)
        if name=='noncanonical':
            # Real source CSV lexical variation + valid noncanonical engineering
            # frame padding. Recompute only documented frame lengths, never a
            # model value or receipt. UTF-8 and CRLF must survive unchanged.
            ch,cp=cap.split(b'\n\n',1); li=ch.splitlines(); hi=int(li[-2].split()[1]); selected=cp[hi:]
            old=b'45,20,22,25,27'; new=b'45,+020.000,22,25,27'; assert selected.count(old)==1
            selected=selected.replace(old,new);li[-1]=('selected '+str(len(selected))).encode()
            cap=b'\n'.join(li)+b'\n\n'+cp[:hi]+selected
            hl,subhead,tail=eng.split(b'\n',2); role,ln=subhead.split(); eng=hl+b'\n'+role+b' '+ln.rjust(8,b'0')+b'\n'+tail
            archive=expect+f'\nscience {len(cap)}\nengineering {len(eng)}\n\n'.encode()+cap+eng
        path=d/(name+' 只读.rusp');path.write_bytes(archive)
        outer=run('science-project-open',path)
        if name!='noncanonical':
            assert H(outer)==json.loads((inputs/'before.json').read_text())[name]['sha']
        _,ar,preview=two(outer);assert ar==archive
        packet=run('science-project-open',path,'--desktop-frame')
        ns,raw,actual_cap,actual_eng,actual_preview=desktop(packet)
        assert raw==archive and actual_cap==cap and actual_eng==eng and actual_preview==preview
        assert ns[2]==(1 if idx<2 else 2) and ns[6:]==([[0,0],[0,0],[1,2],[1,2],[2,2],[1,2]][idx])
        assert path.read_bytes()==archive and run('science-project-preview',data=raw)==preview
        if name!='noncanonical':
            attach=[]
            if eng:
                a=d/'自带.ruaw';a.write_bytes(eng);attach=['--engineering',a]
            assert run('science-project-stage',csv,'10','68','+08:00','degC','--include-original-selection','--gap','6','--range','0','100',*attach,'--desktop-frame')==packet
        copy=d/(name+'-copy.rusp')
        ack=run('science-project-save',copy,'--confirm-original-selection',data=raw)
        assert ack==('{"schema":1,"status":"saved","format":"ruat-science-project %s"}\n'%ns[2]).encode() and copy.read_bytes()==archive
        err=run('science-project-save',copy,'--confirm-original-selection',data=raw,rc=2);assert b'already exists' in err and copy.read_bytes()==archive
        if eng:
            direct=run('session-source-framed',data=eng);assert run('session-source-framed',data=actual_eng)==direct
        else: direct=b''
        if ns[2]==2:
            holder=d/'actual.ruaw';holder.write_bytes(eng); wanted={'intended':'held-intended.json','other':'held-other.json','two':'held-two.json','noncanonical':'held-intended.json'}[name]
            meta=json.loads(run('review-check',holder,inputs/wanted));assert meta['covered_records']==ns[6] and meta['selected_records']==ns[7] and meta['reviewer_identity_verified'] is False
            invalid=inputs/('held-other.json' if wanted!='held-other.json' else 'held-intended.json')
            assert b'C25_REVIEW_EXTERNAL' in run('review-check',holder,invalid,rc=2)
        cases[name]={'version':ns[2],'project_sha':H(raw),'capture_sha':H(actual_cap),'engineering_sha':H(actual_eng),'preview_sha':H(preview),'model_view_sha':H(direct),'range':ns[3:6],'coverage':ns[6:],'frame_sha':H(packet)}
        (out/(name+'.frame')).write_bytes(packet)
    assert cases['noncanonical']['capture_sha']!=cases['intended']['capture_sha'] and cases['noncanonical']['engineering_sha']!=cases['intended']['engineering_sha']
    assert cases['noncanonical']['preview_sha']==cases['intended']['preview_sha'] and cases['noncanonical']['model_view_sha']==cases['intended']['model_view_sha']
    for p in sorted(inputs.glob('bad-*.rusp')):
        before=p.read_bytes(); err=run('science-project-open',p,'--desktop-frame',rc=2)
        assert json.loads(err)['status']=='error' and b'ruat-science-stage' not in err and p.read_bytes()==before
        refused[p.name]=json.loads(err)['message']
    over=d/'oversize.rusp'
    with over.open('wb') as f:f.truncate((16<<20)+1)
    refused['oversize']=json.loads(run('science-project-open',over,'--desktop-frame',rc=2))['message'];assert 'LIMIT' in refused['oversize']
    for extra in (['--desktop-frame','--desktop-frame'],['--desktop-frame-3'],['--desktop-frame','--ignore-receipt']):
        refused[' '.join(extra)]=json.loads(run('science-project-open',path,*extra,rc=2))['message']
    p=(out/'intended.frame').read_bytes()
    head,body=p.split(b'\n\n',1)
    mutations={'legacy-frame':p.replace(b'ruat-science-stage 2',b'ruat-science-stage 1',1),'unknown-frame':p.replace(b'stage 2',b'stage 3',1),'oversize':p.replace(b'project 2603',b'project 16777217',1),'wrong-version':p.replace(b'version 2',b'version 3',1),'wrong-start':p.replace(b'capture-start 54',b'capture-start 55',1),'negative':p.replace(b'capture-start 54',b'capture-start -1',1),'leading-zero':p.replace(b'covered 1',b'covered 01',1),'excess-cover':p.replace(b'covered 1',b'covered 3',1),'empty-cover':p.replace(b'covered 1',b'covered 0',1),'v1-with-evidence':p.replace(b'version 2',b'version 1',1),'false-expected':p.replace(b'external not-supplied',b'external matched',1),'false-identity':p.replace(b'identity not-verified',b'identity verified',1),'trailing':p+b'x','truncated':p[:-1], 'bad-preview':head+b'\n\n'+body.replace(b'"operation":"science-legacy"',b'"operation":"no-science-yet"',1)}
    for k,v in mutations.items():
        assert v!=p
        try:desktop(v)
        except (AssertionError,ValueError,UnicodeError):wire_errors[k]='reference receiver refused'
        else:raise AssertionError(k)
        (out/('wire-bad-'+k+'.frame')).write_bytes(v)
(out/'summary.json').write_text(json.dumps({'cases':cases,'native_rejections':refused,'invalid_frames_reference_receiver':wire_errors,'windows_compiled':False,'winforms_executed':False},indent=2)+'\n')
print(len(cases),'real worker pipelines;',len(refused),'native archive/option refusals;',len(wire_errors),'invalid IPC packets correctly refused by independent (non-C#) receiver')
