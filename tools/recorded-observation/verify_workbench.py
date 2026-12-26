"""Independent offline black-box verification: invoke real Workbench, never import its source."""
import csv
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from html.parser import HTMLParser
from tempfile import TemporaryDirectory
base=Path(__file__).resolve().parent
root=base.parent.parent
catalog=base/'authority/catalog-v2.tsv'
snap=base/'studied/g305multi/rc'
links=base/'view/tests/links'
project=links/'matched-rc.ruaw'
pins=('record.json','raw/result.json','raw/audit.csv','raw/waveforms.csv')
def sha(b):return hashlib.sha256(b).hexdigest()
def inventory(p):
    return [(str(f.relative_to(p)),sha(f.read_bytes()) if f.is_file() else None,f.stat().st_mtime_ns) for f in [p,*sorted(p.rglob('*'))]]
class Table(HTMLParser):
    def __init__(self):
        super().__init__(); self.cells=[];self.cell=False;self.tags=set();self.attrs=[];self.receipt='';self.pre=False
    def handle_starttag(self,tag,attrs):
        self.tags.add(tag);self.attrs+=attrs;self.cell=tag=='td';self.pre=self.pre or tag=='pre'
    def handle_endtag(self,tag):
        if tag=='td':self.cell=False
        if tag=='pre':self.pre=False
    def handle_data(self,s):
        if self.cell:self.cells.append(s)
        if self.pre:self.receipt+=s
def main():
    cli,helper=(Path(x).resolve() for x in sys.argv[1:3])
    with TemporaryDirectory() as t:
        temp=Path(t); dest=temp/'install';dest.mkdir()
        exe=dest/cli.name;shutil.copy2(cli,exe)
        stage=temp/"user-selected-files";stage.mkdir();env=os.environ.copy();env["PATH"]=str(stage)+os.pathsep+env.get("PATH","")
        def run(action,*args):
            return subprocess.run([exe,'workbench',action,*map(str,args)],capture_output=True,timeout=15,env=env,cwd=stage)
        def ok(action,*args):
            p=run(action,*args);assert (p.returncode,p.stderr)==(0,b''),(action,p.stderr);return p.stdout
        bads=[]
        def no(reason,action,*args):
            p=run(action,*args);assert p.returncode==2 and not p.stdout,(reason,p.returncode,p.stdout)
            bads.append(reason)
        absent=temp/'must-not-exist'
        inputs=[catalog,snap,project]
        v=links/'voltage.link'
        before=[inventory(snap),inventory(links),inventory(catalog.parent)]
        old=ok('inspect',project)
        if len(sys.argv)==4:
            prior=subprocess.check_output([sys.argv[3],'workbench','inspect',project],timeout=15)
            assert prior==old
        no('companion absent','observation-migrate',*inputs,v,absent);assert not absent.exists()
        shutil.copy2(helper,stage/helper.name)
        no('valid companion only in working directory and PATH','observation-migrate',*inputs,v,absent)
        installed=dest/helper.name;installed.symlink_to(stage/helper.name)
        no('redirected companion','observation-migrate',*inputs,v,absent)
        installed.unlink();shutil.copy2(helper,installed)
        for q,col,drv,target in [('voltage','Vc_V','vc_state','cap_voltage'),('current','IC_A','ic_state','cap_current')]:
            link=links/(q+'.link');out=temp/(q+'.ruobs')
            expected= b'RUAT-OBSERVATION-WORKSPACE\t2\n'+b''.join((k+'\t'+sha((snap/k).read_bytes())+'\n').encode() for k in pins)+b'--link--\n'+link.read_bytes()
            ok('observation-migrate',*inputs,link,out)
            assert out.read_bytes()==expected
            docs=[ok('observation-show',*inputs,x) for x in [link,out]]
            assert docs[0]==docs[1];table=Table();table.feed(docs[1].decode('utf8'))
            assert not table.tags & {'script','a','iframe','form','object','svg','link','img','style'}
            assert not any(k.startswith('on') or k in ('href','src','action') for k,v in table.attrs)
            assert "default-src 'none'" in docs[1].decode()
            rec=json.loads(table.receipt.split('\n',1)[0]);assert rec['source']['column']==col
            assert (rec['source']['id'],rec['source']['from'],rec['source']['to'])==('C','N2','G')
            assert (rec['observer']['driver'],rec['observer']['scope'])==(drv,target)
            assert rec['observer']['project_sha256']==sha(project.read_bytes())
            assert all(rec[k] is False for k in ['executed','injects_signal','aligned','compared'])
            assert rec['review']=='pending' and rec['numerical_status']=='unchecked'
            assert all(k+'\t'+sha((snap/k).read_bytes()) in table.receipt for k in pins)
            text=ok('observation-text',*inputs,out)
            assert text.split(b'--original-rows--\n',1)[1]==(snap/(q+'.csv')).read_bytes()
            rows=list(csv.DictReader(io.StringIO((snap/(q+'.csv')).read_text())))
            html=list(zip(table.cells[::2],table.cells[1::2],strict=True))
            audit=list(csv.DictReader(io.StringIO((snap/'raw/audit.csv').read_text())))
            waves=list(csv.DictReader(io.StringIO((snap/'raw/waveforms.csv').read_text())))
            filtered=[(r['time_s'],r[q+('_V' if q=='voltage' else '_A')]) for r in audit if [r[k] for k in ['kind','label','from','to']]==['branch','C','N2','G']]
            assert len(html)==201 and html==[(r['time_s'],r[col]) for r in rows]==[(r['time_s'],r[col]) for r in waves]==filtered
            no(q+' preexisting file','observation-migrate',*inputs,link,out);assert out.read_bytes()==expected
            no(q+' v2 migration','observation-migrate',*inputs,out,absent)
            for idx,k in enumerate(pins):
                old_hash=sha((snap/k).read_bytes()).encode()
                (temp/'variant').write_bytes(expected.replace(old_hash,b'0'*64,1))
                no(q+' modified '+k,'observation-show',*inputs,temp/'variant')
            for label,variant in [('v3',expected.replace(b'\t2\n',b'\t3\n',1)),('trailing',expected+b'approved\ttrue\n'),('missing-framing',expected.replace(b'--link--\n',b'')),('cross-quantity',expected.replace(col.encode(),b'forged')),('alias',expected.replace(target.encode(),b'wrong')),('oversize',b'x'*4097)]:
                (temp/'variant').write_bytes(variant)
                no(q+' '+label,'observation-text',*inputs,temp/'variant')
            print(q,'201 rows exact in HTML and native-view text vs original waveforms and branch audit; v1→v2 preserved.')
        for k in pins:
            copy=temp/'bad-snapshot';shutil.copytree(snap,copy);file=copy/k;file.write_bytes(file.read_bytes()+b'!')
            no('raw changed '+k,'observation-migrate',catalog,copy,project,v,absent)
            shutil.rmtree(copy)
        no('wrong graph','observation-migrate',catalog,snap,snap/'target.ruaw',v,absent)
        no('wrong snapshot','observation-migrate',catalog,snap.parent/'rlc',project,v,absent)
        no('wrong catalog','observation-migrate',v,snap,project,v,absent)
        no('would overwrite old project','observation-migrate',*inputs,v,project)
        no('would overwrite old relation','observation-migrate',*inputs,v,v)
        no('no descriptor','observation-show',*inputs)
        no('unsupported action','observation-inject',*inputs,v)
        assert not absent.exists() and not list(temp.rglob('.ruat-stage-*'))
        assert before==[inventory(snap),inventory(links),inventory(catalog.parent)]
        assert ok('inspect',project)==old
        print(len(bads),'explicit negative first-party workbench calls: exit 2, empty stdout. No overwritten destination or stage; all input contents/mtimes unchanged.')
        print('legacy workbench inspect sha256',sha(old), '(also byte-identical with baseline binary)' if len(sys.argv)==4 else '(before/after only)')
if __name__=='__main__':main()
