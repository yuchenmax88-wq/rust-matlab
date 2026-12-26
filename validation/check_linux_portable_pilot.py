#!/usr/bin/env python3
"""Private Linux x86-64 package smoke gate; builds nothing and publishes nothing.
Inputs must be same-source compiled ruat, companion, offline page and source tree.
A successful check proves relocation on this Linux host, not cross-platform ABI support.
"""
import csv
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory
from check_distribution_notices import verify_source, verify_html, BUNDLE_PATH

source, cli, companion, html, output = [Path(s).resolve() for s in sys.argv[1:]]
assert not output.exists(), "use a new package output"
assert cli.name == 'ruat' and companion.name == 'ruat-workbench-observation'
assert html.name == 'RUAT.html' and source.joinpath('LICENSE').is_file()
assert all(p.is_file() and not p.is_symlink() for p in (cli, companion, html))
release_notice=verify_source(source)
verify_html(html, release_notice)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def copy(src, dest):
    assert src.is_file() and not src.is_symlink(), src
    dest.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(src,dest); dest.chmod(0o755 if src in (cli,companion) else 0o644)
def run(exe,args,status,cwd,env):
    r=subprocess.run([str(exe),*map(str,args)],cwd=cwd,env=env,capture_output=True,timeout=45)
    assert r.returncode==status,(args,r.returncode,r.stdout[:200],r.stderr[:200])
    return r.stdout
def build(package,root):
    stage=root/'RUAT Linux 私有候选'; stage.mkdir()
    for src in (cli,companion,html,source/'LICENSE'):copy(src,stage/src.name)
    copy(source/BUNDLE_PATH,stage/BUNDLE_PATH)
    for path in ('projects/minimal.graph','validation/fixtures/g2_mixed_m2/g2.physics',
                 'tools/recorded-observation/authority/catalog-v2.tsv',
                 'tools/recorded-observation/view/tests/links/voltage.link',
                 'tools/recorded-observation/view/tests/links/matched-rc.ruaw'):
        copy(source/path,stage/path)
    rec=source/'tools/recorded-observation/studied/g305multi/rc'
    for src in sorted(rec.rglob('*')):
        if src.is_file():copy(src,stage/src.relative_to(source))
    vend=source/'tools/recorded-observation/vendor'
    for d in sorted(vend.iterdir()):
        if d.is_dir():
            licenses=[x for x in sorted(d.iterdir()) if x.is_file() and x.name.upper().startswith(('LICENSE','COPYING','NOTICE','COPYRIGHT'))]
            assert licenses,d
            for p in licenses:copy(p,stage/'licenses'/d.name/p.name)
    (stage/'NOTICE.txt').write_text('Private candidate for Linux x86-64 testing only. Not a released or signed distribution.\n'
        'The main CLI is built from RUAT source with the bounded NPN expm1 derivative. License profile: RUAT-DISTRIBUTION-LICENSES 1, complete notices at licenses/RUAT-DISTRIBUTION-LICENSES-v1.txt. Root MIT remains unchanged.\n'
        'The optional co-located read-only observation helper uses additional vendored dependencies shown under licenses/.\n'
        'RUAT.html is the offline browser workspace, not a native Linux GUI. All bundled cases and recorded observations are synthetic.\n'
        'This package needs the compatible Linux runtime; see ABI inspection in the accompanying evidence.\n')
    (stage/'README.en.txt').write_text('Private Linux x86-64 relocation trial, not an official release.\n'
        'Unpack the whole archive into a new directory, and keep both binaries together.\n'
        'From that directory, run: ./ruat graph projects/minimal.graph\nAn unchecked successful simulation returns 3.\n'
        'Open RUAT.html locally in a browser for the offline workspace. No Linux-native GUI is included.\n'
        'Check SHA256SUMS before use; it is not a signature. See NOTICE.txt for scope.\n')
    (stage/'README.zh-CN.txt').write_text('Linux x86-64 私有搬移试验，非正式发布。\n'
        '完整解压到新目录，两个可执行文件务必放在一起。\n'
        '在解包目录执行 ./ruat graph projects/minimal.graph；未设验证参考的成功计算返回 3。\n'
        '使用浏览器离线打开 RUAT.html；不包含 Linux 原生图形界面。\n'
        '使用前核对 SHA256SUMS，清单不是数字签名。详见 NOTICE.txt。\n')
    (stage/'SHA256SUMS').write_text(''.join(f'{sha(p)}  {p.relative_to(stage).as_posix()}\n' for p in sorted(stage.rglob('*')) if p.is_file()))
    # Exactly specified payload, no owner names, timestamps, links, or path escapes.
    with package.open('xb') as raw,gzip.GzipFile(filename='',fileobj=raw,mode='wb',mtime=0) as z,tarfile.open(fileobj=z,mode='w') as t:
        for p in sorted(stage.rglob('*')):
            assert not p.is_symlink() and (p.is_file() or p.is_dir())
            i=t.gettarinfo(str(p),arcname=str(p.relative_to(stage)));i.uid=i.gid=0;i.uname=i.gname='';i.mtime=0;i.mode=0o755 if p.is_dir() else stat.S_IMODE(p.stat().st_mode)
            if p.is_file():
                with p.open('rb') as h:t.addfile(i,h)
            else:t.addfile(i)
with TemporaryDirectory(prefix='ruat-portable-independent-') as t:
    root=Path(t); build(output,root)
    dst=root/'relocated installation 路径';dst.mkdir()
    with tarfile.open(output) as tf:tf.extractall(dst,filter='data')
    manifest=dst/'SHA256SUMS'; listed={}
    for row in manifest.read_text().splitlines():
        digest,name=row.split('  ',1); f=dst/name;assert sha(f)==digest and name not in listed;listed[name]=digest
    assert {p.relative_to(dst).as_posix() for p in dst.rglob('*') if p.is_file()}==set(listed)|{'SHA256SUMS'}
    assert (dst/'LICENSE').read_bytes()==(source/'LICENSE').read_bytes()
    assert (dst/BUNDLE_PATH).read_bytes()==release_notice and BUNDLE_PATH in listed
    verify_html(dst/'RUAT.html', release_notice)
    cwd=root/'unrelated 工作目录';cwd.mkdir()
    # No PATH fallback for executable or helper, no source directory as cwd.
    env={'PATH':'/nonexistent','HOME':str(cwd),'LANG':'C.UTF-8','LC_ALL':'C.UTF-8'}
    exe=dst/'ruat'; helper=dst/'ruat-workbench-observation'
    initial=run(cli,['graph',source/'projects/minimal.graph'],3,cwd,env)
    actual=run(exe,['graph',dst/'projects/minimal.graph'],3,cwd,env);assert initial==actual
    case='validation/fixtures/g2_mixed_m2/g2.physics'
    expected=run(cli,['physics',source/case,cwd/'direct'],3,cwd,env)
    got=run(exe,['physics',dst/case,cwd/'relocated-results'],3,cwd,env);assert got==expected
    for n in ['result.json','audit.csv','waveforms.csv']:assert sha(cwd/'direct'/n)==sha(cwd/'relocated-results'/n)
    # Query and show actual original observation rows through colocated helper only.
    catalog=dst/'tools/recorded-observation/authority/catalog-v2.tsv'
    snapshot=dst/'tools/recorded-observation/studied/g305multi/rc'
    links=dst/'tools/recorded-observation/view/tests/links'
    args=['workbench','observation-migrate',catalog,snapshot,links/'matched-rc.ruaw',links/'voltage.link',cwd/'record.ruobs']
    temphelper=dst/'not-a-trusted-companion';helper.rename(temphelper)
    assert run(exe,args,2,cwd,env)==b'' and not (cwd/'record.ruobs').exists()
    temphelper.rename(helper);run(exe,args,0,cwd,env)
    raw=run(exe,['workbench','observation-text',catalog,snapshot,links/'matched-rc.ruaw',cwd/'record.ruobs'],0,cwd,env)
    rows=raw.split(b'--original-rows--\n',1)[1]
    assert rows==(snapshot/'voltage.csv').read_bytes()
    assert len(list(csv.DictReader(rows.decode().splitlines())))==201
    for name,digest in listed.items():assert sha(dst/name)==digest
    # Tampered file must fail the manifest (not a signed/authenticated manifest).
    f=dst/'projects/minimal.graph'; f.write_bytes(f.read_bytes()+b'\n')
    assert sha(f)!=listed['projects/minimal.graph']
    print(json.dumps({'scope':'same-host Linux installation only','file_count':len(listed)+1,'archive_sha256':sha(output),
        'graph_stdout_sha256':hashlib.sha256(actual).hexdigest(),'physics_stdout_sha256':hashlib.sha256(got).hexdigest(),
        'original_rows':201,'missing_companion_refused':True,'tamper_detected':True,'no_source_cwd':True},indent=2))
