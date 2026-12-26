"""Real, headless, offline Chromium, using OS file inputs against the bundled Rust/WASM page."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import json,sys,hashlib,shutil
pagefile,archives,engineering,out=map(lambda x:Path(x).resolve(),sys.argv[1:]);out.mkdir()
with sync_playwright() as pw:
 browser=pw.chromium.launch(executable_path=shutil.which('chromium'),headless=True,args=['--disable-dev-shm-usage','--disable-background-networking'])
 ctx=browser.new_context(offline=True,viewport={'width':1120,'height':720},locale='zh-CN'); page=ctx.new_page();req=[];download=[];errs=[];results={}
 page.on('request',lambda x:req.append(x.url));page.on('download',lambda d:download.append(d.suggested_filename));page.on('pageerror',lambda e:errs.append(str(e)))
 page.goto(pagefile.as_uri()+'#review');page.wait_for_function("typeof engine==='object' && typeof engine.ruat_review_inspect==='function'");assert page.evaluate("result===null && document.body.classList.contains('readOnly')");panel=page.locator('#reviewPanel');assert panel.is_visible()
 ar=page.locator('#reviewArchive');rc=page.locator('#reviewExpected');check=page.locator('#reviewCheck');status=page.locator('#reviewOutcome')
 def record(label,wanted,term=None):
  check.click();page.wait_for_function("s=>document.getElementById('reviewOutcome').dataset.status===s",arg=wanted,timeout=9000);message=status.inner_text()
  if term: assert term in message,(label,term,message)
  results[label]={'status':wanted,'visible_text':message}
 def select(path):
  ar.set_input_files(path);assert status.get_attribute('data-status')=='none' and not page.evaluate("document.getElementById('reviewExpected').files.length")
 A=engineering/'intended/independent-native.json';B=engineering/'other/independent-native.json';T=engineering/'two-native.json'
 select(archives/'intended.rusp');record('science-1-of-2-before-outside','internal','1 / 2');rc.set_input_files(A);record('science-1-of-2-matched','matched','已匹配独立回执');page.screenshot(path=out/'checked-science.png',animations='disabled')
 rc.set_input_files(B);record('wrong-independent-receipt','refused','C25_REVIEW_EXTERNAL')
 select(archives/'other.rusp');rc.set_input_files(B);record('other-physical-subject','matched','1 / 2')
 select(engineering/'intended/carried.ruaw');rc.set_input_files(A);record('bare-reviewed-project','matched','ruat-workbench 2')
 select(archives/'two.rusp');rc.set_input_files(T);record('two-of-two','matched','2 / 2')
 for k in ['capture','old']:
  select(archives/(k+'.rusp'));record('legacy-'+k,'absent','未携带');rc.set_input_files(A);record('legacy-with-external-'+k,'refused','C25_REVIEW_REQUIRED')
 for name in ['v1-carries-v2','v2-carries-v1','v2-missing-engine','unknown-outer','unknown-inner','stale-author','truncated','trailing','nested-science-envelope']:
  select(archives/('bad-'+name+'.rusp'));record('bad-'+name,'refused')
 select(archives/'intended.rusp');rc.set_input_files({'name':'empty.json','mimeType':'application/json','buffer':b''});record('explicit-empty-external-must-not-become-internal','refused','独立回执必须')
 rc.set_input_files({'name':'large.json','mimeType':'application/json','buffer':b' '*((1<<20)+1)});record('large-receipt','refused','1 MiB')
 select({'name':'large.ruaw','mimeType':'application/octet-stream','buffer':b' '*((6<<20)+1)});record('oversize-project','refused','6 MiB')
 select({'name':'not-project.csv','mimeType':'text/csv','buffer':b'1,2\n3,4\n'});record('numeric-csv-not-silently-run','refused','C26_FORMAT')
 # Delay delivery of actual selected file bytes so a stale success cannot overwrite a new choice.
 select(archives/'intended.rusp');rc.set_input_files(A)
 page.evaluate("""() => { const real=File.prototype.arrayBuffer;window.reviewRelease=null;File.prototype.arrayBuffer=async function(){const data=await real.call(this);if(this.name==='intended.rusp'){await new Promise(resolve=>window.reviewRelease=resolve)}return data};}""");check.click();page.wait_for_function("typeof window.reviewRelease==='function'");select(archives/'other.rusp');page.evaluate("window.reviewRelease()");page.wait_for_timeout(100);assert status.get_attribute('data-status')=='none';results['stale-read-discarded']=True
 page.locator('#reviewClear').click();assert check.is_disabled() and not page.evaluate("document.getElementById('reviewArchive').files.length");assert page.evaluate('result===null');assert not errs and not download and not [u for u in req if u.startswith(('http:','https:','ws:','wss:'))],(errs,download,req)
 # Original default workflow: run the actual old filter, switch to sparse and verify its numerical workspace.
 normal=ctx.new_page();normal.goto(pagefile.as_uri());normal.wait_for_function("typeof result==='object' && !!result?.workspace && result?.simulation?.status==='pass'");normal.locator("nav button[data-preset=sparse]").click();normal.wait_for_function("!!result?.workspace?.variables?.residual");r=normal.evaluate("result.workspace.variables.residual.data[0]");assert abs(r)<1e-12
 prior=normal.evaluate('JSON.stringify(result)');normal.locator('#reviewShow').click();normal.locator('#reviewArchive').set_input_files(archives/'intended.rusp');normal.locator('#reviewExpected').set_input_files(A);normal.locator('#reviewCheck').click();normal.wait_for_function("document.getElementById('reviewOutcome').dataset.status==='matched'");assert normal.evaluate('JSON.stringify(result)')==prior
 summary={'browser':'Chromium '+browser.version,'platform':'Linux headless','real_file_inputs':True,'download_events':download,'http_or_websocket_requests':[x for x in req if x.startswith(('https:','http:','ws:','wss:'))],'review_only_computation_result':None,'old_filter_passed':True,'old_sparse_residual':r,'status_cases':results};(out/'summary.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n');print(json.dumps({k:v for k,v in summary.items() if k!='status_cases'}),';',len(results),'review checks');browser.close()
