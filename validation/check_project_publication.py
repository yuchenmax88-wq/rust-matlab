"""Linux integration check: bounded, real per-child EFBIG; never fill a disk.
Usage: python3 validation/check_project_publication.py OLD_CLI NEW_CLI NEW_RESULTS_DIR
Existing targets are never used for fault injection outside a new temporary directory."""
import hashlib, json, resource, signal, subprocess, sys, tempfile
from pathlib import Path
old,new,art=[Path(v).resolve() for v in sys.argv[1:]]
root=Path(__file__).resolve().parents[1]
fixtures=root/'validation/fixtures'
u=fixtures/'g3_unified_engineering'
dec=fixtures/'g3_project_review_carry/intended'
def execute(cli,args,cap=None,raw=None):
    def limited():
        resource.setrlimit(resource.RLIMIT_FSIZE,(cap,cap))
        signal.signal(signal.SIGXFSZ,signal.SIG_IGN)
    r=subprocess.run([cli,*args],input=raw,stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                     preexec_fn=None if cap is None else limited,timeout=60)
    return r.returncode,r.stdout,r.stderr
def digest(raw):return hashlib.sha256(raw).hexdigest()
def members(p):
    if p.is_file():return {'@file':p.read_bytes()}
    return {c.name:c.read_bytes() for c in sorted(p.iterdir())} if p.is_dir() else {}
def remove_ours(p):
    if p.is_dir():
        for f in p.iterdir():f.unlink()
        p.rmdir()
    elif p.is_file():p.unlink()
def run(cli,mode,name,make,expected,outputs,late=None):
    p=t/mode/name
    args=make(p)
    rc,stdout,stderr=execute(cli,args)
    assert rc==expected,(name,rc,stdout[:250],stderr[:200])
    normal=members(p);assert set(normal)==set(outputs),(name,list(normal))
    normalinfo={'exit':rc,'stdout':digest(stdout),'outputs':{k:[len(b),digest(b)] for k,b in normal.items()}}
    frozen={}
    for label,cap in [('first',16)]+([('later',len(normal[outputs[0]]))] if late else []):
        if late and label=='later': assert len(normal[outputs[0]])<=cap<len(normal[late]),(name,[(k,len(v)) for k,v in normal.items()])
        remove_ours(p)
        before=set(p.parent.iterdir())
        rc,err,_=execute(cli,args,cap)
        assert rc==2 and not err.startswith(b'{"schema":1,"status":"ok"') and b'File too large' in err,(name,rc,err[:250])
        left=members(p)
        observed={'cap':cap,'target_exists':p.exists(),'entries':{k:len(v) for k,v in left.items()}}
        frozen[label]=observed
        if mode=='before': assert p.exists(),(name,observed);remove_ours(p)
        else: assert not p.exists() and set(p.parent.iterdir())==before,(name,observed)
        rc2,same,_=execute(cli,args)
        assert rc2==expected and same==stdout and members(p)==normal
    # Existing file, empty directory and nonempty directory are all reserved.
    remove_ours(p)
    for typ in ('file','empty','nonempty'):
        if typ=='file':p.write_bytes(b'original')
        else:p.mkdir()
        if typ=='nonempty':(p/'keep.bin').write_bytes(b'owned elsewhere')
        before=members(p);rc,err,_=execute(cli,args)
        assert rc==2 and p.exists() and members(p)==before and list(p.parent.glob('.ruat-*-stage-*'))==[],(name,typ)
        remove_ours(p)
    return normalinfo,frozen
art.mkdir()
with tempfile.TemporaryDirectory() as temp:
    t=Path(temp);(t/'before').mkdir();(t/'after').mkdir()
    graph=root/'projects/minimal.graph';ref=t/'external.csv';ref.write_text('time_s,y_V\n0,7\n0.1,7\n0.2,7\n0.3,7\n')
    meta=t/'external.meta';meta.write_text('ruat-reference 1\nsource Independent constant seven\nrevision deliberately-wrong-v1\nconditions Frozen three-times-two\ntolerance y 0 0\n')
    model=t/'graph.ruaw';assert execute(old,['workbench','pack',graph,model,'--reference',ref,'--evidence',meta])[0]==0
    # Short legacy equation: the second or third report, not the waveform, fails.
    simple=t/'small.ruat'
    # Reuse the checked sample's supported grammar, units and bindings.
    simple.write_text((root/'projects/rc.ruat').read_text().split('check ')[0].replace('step 1e-5 500','step 1e-5 1'))
    simple_locked=t/'small-locked.ruat';simple_locked.write_text((root/'projects/rc-locked.ruat').read_text().split('check ')[0].replace('step 1e-5 500','step 1e-5 1'))
    src=[simple,simple_locked,graph,model,u/'database.tsv',u/'model.ruat',dec/'pending.tsv',dec/'decisions.tsv']
    locked={p:p.read_bytes() for p in src}
    cases={
      'review.tsv':(lambda p:['db','review',dec/'pending.tsv',dec/'decisions.tsv',p,'--require-pin'],0,['@file'],None),
      'pack.ruat':(lambda p:['pack',u/'database.tsv',u/'model.ruat',p,'input=Supply@2','board=Filter@7'],0,['@file'],None),
      'graph-out':(lambda p:['graph',graph,p],3,['waveforms.csv','result.json'],'result.json'),
      'equation-out':(lambda p:['run',root/'data/catalog.tsv',simple,p],3,['waveforms.csv','report.html','result.json'],'report.html'),
      'locked-out':(lambda p:['project',simple_locked,p],3,['waveforms.csv','report.html','result.json'],'report.html'),
      'workbench-fail':(lambda p:['workbench','run',model,p],1,['waveforms.csv','result.json'],'result.json'),
    }
    summary={}
    for name,(cmd,rc,files,late) in cases.items():
        pos,was=run(old,'before',name,cmd,rc,files,late);now,ok=run(new,'after',name,cmd,rc,files,late)
        assert pos==now,(name,pos,now)
        summary[name]={'unchanged_success_or_numeric_fail':pos,'before_recovery':was,'after_recovery':ok}
    assert all(p.read_bytes()==raw for p,raw in locked.items())
    (art/'verification.json').write_text(json.dumps(summary,indent=2)+'\n')
    print('6 real ordinary CLI transactions; 10 bounded EFBIG failures/retries and 18 existing destination guards per build; same published bytes/status/diagnostic on valid numerical exports.')
