"""Native data-only round trip including numeric edge bits; synthetic temporary files only.
Usage: python3 validation/check_workspace_csv_publication.py C28_CLI C29_CLI NEW_EVIDENCE_JSON
Uses the unmodified C28 parser as a separate reader. Linux for per-child EFBIG checks.
"""
import hashlib, json, math, resource, shutil, signal, struct, subprocess, sys, tempfile
from pathlib import Path

old, new, evidence = (Path(v).resolve() for v in sys.argv[1:])
limit = 4 * 1024 * 1024
digest = lambda b: hashlib.sha256(b).hexdigest()
bits = lambda f: struct.pack('>d', f)
claims = {}

def run(tool, args, want=0, fsize=None, raw=None):
    def limited():
        resource.setrlimit(resource.RLIMIT_FSIZE, (fsize, fsize))
        signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
    p = subprocess.run([tool, *args], capture_output=True, input=raw, timeout=90,
                       preexec_fn=limited if fsize is not None else None)
    assert p.returncode == want, (args, p.returncode, (p.stdout+p.stderr)[:180])
    return p.stdout

def read_bits(text, name, r, c):
    f = next(x.split('\t') for x in text.splitlines() if x.startswith('var\t'+name+'\t'))
    assert tuple(map(int, f[2:4])) == (r,c)
    return b''.join(bits(float(x)) for x in f[4].split(','))

def run_case(label, r, c, re, im=None, component_limits=(), native_calc=False):
    d = t / label; d.mkdir()
    src, edit = d/'before.ruws', d/'edit.m'
    inp = [re] if im is None else [re,im]
    token = 'var' if im is None else 'complex'
    src.write_text(('ruat-workspace 1\n' if im is None else 'ruat-workspace 2\n')+
        f'{token}\tx\t{r}\t{c}\t'+'\t'.join(','.join(map(repr,v)) for v in inp)+
        '\nhistory\tnever_evaluate=missing_input;\n')
    edit.write_text('x=x;\n'); (d/'import.m').write_text('data=data;\n')
    orig_sha = digest(src.read_bytes())
    if native_calc: edit.write_text('x=1e-300*ones(1,16000);\n')
    def cmd(dest): return ['calc',edit,dest] if native_calc else ['resume',src,edit,dest]
    a, b = d/'old', d/'new'
    old_json, new_json = run(old,cmd(a)),run(new,cmd(b))
    assert old_json == new_json and (a/'workspace.json').read_bytes() == (b/'workspace.json').read_bytes()
    assert (a/'workspace.ruws').read_bytes() == (b/'workspace.ruws').read_bytes() and run(old,['resume',b/'workspace.ruws']) == new_json
    summary=[]
    for j,values in enumerate(inp):
        member='000_x.csv' if j==0 else '000_x_imag.csv'
        raw=(a/member).read_bytes(); saved=(b/member).read_bytes(); old_size=len(raw)
        if component_limits: assert old_size==component_limits[j], (label,old_size)
        assert len(saved)<=limit
        expected=b''.join(bits(v) for v in values)
        if old_size<=limit: assert raw==saved
        else:
            olderr=run(old,['calc',d/'import.m',d/'unreachable',a/member],2)
            assert b'input too large' in olderr and not (d/'unreachable').exists()
            newerr=run(new,['calc',d/'import.m',d/'unreachable',a/member],2)
            assert b'input too large' in newerr and not (d/'unreachable').exists()
        rows=saved.decode('ascii').splitlines(); assert len(rows)==r
        assert all(len(row.split(','))==c for row in rows)
        assert b''.join(bits(float(x)) for row in rows for x in row.split(','))==expected
        again=d/f'back-{j}'; run(old,['calc',d/'import.m',again,b/member])
        assert read_bits((again/'workspace.ruws').read_text(),'data',r,c)==expected
        assert run(old,['resume',again/'workspace.ruws'])==run(new,['resume',again/'workspace.ruws'])
        summary.append({'name':member,'old_B':old_size,'now_B':len(saved),'n_binary64':r*c,'bits_sha256':digest(expected),'csv_sha256':digest(saved)})
        shutil.rmtree(again)
    assert digest(src.read_bytes())==orig_sha
    claims[label]=summary
    shutil.rmtree(a);shutil.rmtree(b)

with tempfile.TemporaryDirectory() as td:
    t=Path(td)
    run_case('script-16000',1,16000,[1.e-300]*16000,component_limits=[4848000],native_calc=True)
    common=[1.e-300]*13842+[0.]*89
    run_case('exact-cap',1,len(common),common,component_limits=[limit])
    more=list(common);more[-1]=-0.
    run_case('one-byte-over',1,len(more),more,component_limits=[limit+1])
    pattern=[-0.,0.,5.e-324,-5.e-324,sys.float_info.max,-sys.float_info.max,sys.float_info.min,-sys.float_info.min,math.nextafter(1.,2.),-1.25e-300]
    run_case('complex-maximum',100,1000,pattern*10000,list(reversed(pattern))*10000)
    run_case('ordinary',2,3,[-0.,0.,1.25,3.75,-2.,1e-8],[1.,2.,3.,4.,5.,6.])
    # Same original graph envelope in upstream C28; an edited saved cell, a second reopened
    # script and the old reader of exported raw CSV, never re-evaluating historical code.
    p=t/'one.ruaw'; graph=Path(__file__).resolve().parents[1]/'projects/minimal.graph'
    ws=t/'script-16000/before.ruws'
    run(new,['workbench','pack',graph,p,'--workspace',ws])
    src=p.read_bytes(); digest_before=digest(src)
    q=t/'edited.ruaw'
    run(new,['workbench','session-workspace-save',q,'cell x 1 2 -0'],raw=src)
    record=json.loads(run(new,['workbench','session-workspace','show x 1 1 1 3'],raw=q.read_bytes()))
    assert record['result']['real']==['1e-300','-0','1e-300']
    edit=t/'a.m';edit.write_text('x=x;\n')
    newout=t/'published';run(new,['resume',q,edit,newout])
    reopened=t/'again';ins=t/'read.m';ins.write_text('data=data;\n')
    run(old,['calc',ins,reopened,newout/'000_x.csv'])
    assert read_bits((reopened/'workspace.ruws').read_text(),'data',1,16000)==(bits(1e-300)+bits(-0.)+bits(1e-300)*15998)
    snapshot=(newout/'workspace.ruws').read_bytes()
    assert b'history\tnever_evaluate=missing_input;' in snapshot and b'var\tnever_evaluate\t' not in snapshot
    assert p.read_bytes()==src
    claims['project']={'source':digest_before,'edited':digest(q.read_bytes()),'workspace':digest(snapshot)}
    # Source and existing target untouched; partial staging must not survive.
    fault=t/'retry';initial=set(t.iterdir())
    for cap in (128,(newout/'000_x.csv').stat().st_size):
        err=run(new,['resume',q,edit,fault],2,cap)
        assert b'File too large' in err and set(t.iterdir())==initial
    run(new,['resume',q,edit,fault])
    assert (fault/'workspace.ruws').read_bytes()==snapshot
    existing={f.name:digest(f.read_bytes()) for f in fault.iterdir()}
    assert b'new output directory' in run(new,['resume',q,edit,fault],2)
    assert {f.name:digest(f.read_bytes()) for f in fault.iterdir()}==existing
    assert run(new,['workbench','session-workspace-save',p,'cell x 1 2 -0'],2,raw=src)
    assert run(new,['workbench','session-workspace-save',t/'refused.ruaw','cell x 1 2 nan'],2,raw=src)
    assert not (t/'refused.ruaw').exists() and p.read_bytes()==src
    for name,text in [('nan','NaN'),('inf','inf'),('ragged','1,2\n3'),('count',','.join(['1']*100001)),('underflow','1e-10000')]:
        csv=t/'bad.csv';csv.write_text(text+'\n'); refused=t/'refused';run(new,['calc',ins,refused,csv],2);assert not refused.exists()
    claims['negative']=['128B EFBIG first component','later workspace JSON EFBIG','same-name retry','existing results untouched','existing source refused','nonfinite edit','NaN','Inf','ragged','100001 values','underflow','external >4MiB unchanged']
evidence.write_text(json.dumps(claims,indent=2)+'\n')
print('CSV/workspace/engineering save-roundtrip and ordinary write/input refusals verified.')
