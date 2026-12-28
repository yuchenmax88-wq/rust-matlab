// Actual generated click handlers and Node URL/Blob bytes; in-memory anchor, not a real browser.
import {offlinePage} from './offline_numeric_page.mjs';
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync} from 'node:fs';
import path from 'node:path';
import {tmpdir} from 'node:os';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
const [page,cli,phase,out]=process.argv.slice(2);
assert.ok(page&&cli&&['old','new'].includes(phase));
const dir=out?path.resolve(out):mkdtempSync(path.join(tmpdir(),'ruat-c31-'));
if(out)mkdirSync(dir);else process.on('exit',()=>rmSync(dir,{recursive:true,force:true}));
const {el,get,counts,downloads,file,pick}=await offlinePage(page,true);
const workspace='ruat-workspace 2\nvar\tIm\t1\t2\t-0.0,0.0\ncomplex\tZ\t1\t2\t-1.0,-1.0\t-0.0,0.0\n';
const legacy=path.resolve(cli);
const bits=x=>{const b=Buffer.alloc(8);b.writeDoubleBE(x);return b.toString('hex')};
const run=(args)=>{const q=spawnSync(legacy,args,{cwd:dir,encoding:'utf8'});assert.equal(q.status,0,q.stdout+q.stderr);return JSON.parse(q.stdout)};
const take=async(fn,expected)=>{
 const mark=downloads.length;fn();assert.equal(downloads.length,mark+1);
 const event=downloads[mark];assert.equal(event.filename,expected);const b=Buffer.from(await event.blob.arrayBuffer());
 assert.equal(event.blob.type,'text/plain;charset=utf-8');writeFileSync(path.join(dir,expected),b);return b;
};
const part=async(name,which,filename)=>{
 const row=el('values').children.find(r=>r.children[0].children[0].textContent===name);assert.ok(row);
 const b=row.children.at(-1).children.find(x=>x.textContent===which);assert.ok(b);return take(()=>b.click(),filename);
};
await pick('native',file('signed.ruws',workspace));assert.equal(counts.dl,0);assert.equal(counts.net,0);
assert.ok(get('Object.is(result.workspace.variables.Im.data[0],-0)'));assert.ok(get('Object.is(result.workspace.variables.Z.imag[0],-0)'));
const real=await part('Z','实部','Z.csv'),imag=await part('Z','虚部','Z_imag.csv'),im=await part('Im','CSV','Im.csv');
const json=(await take(()=>el('export').click(),'workspace.json')).toString(),snap=await take(()=>el('snapshot').click(),'workspace.ruws');
assert.equal(real.toString(),'-1,-1\n');assert.ok(snap.toString().includes('-0.0,0.0'));
writeFileSync(path.join(dir,'direct.m'),'phase=angle(Z);\n');
writeFileSync(path.join(dir,'from_csv.m'),'phase=angle(complex([-1,-1],data));\n');
const direct=run(['resume','workspace.ruws','direct.m']).variables.phase.data.map(bits);
// Current primary calc uses a different typed VM. Reopen the downloaded
// single CSV row through the historical workspace carrier for this legacy
// offline comparison, preserving the original decimal words including -0.
let fromCsv;
if(phase==='old') fromCsv=run(['calc','from_csv.m','reopened','Z_imag.csv']).variables.phase.data.map(bits);
else {
 const raw=imag.toString().trimEnd();
 writeFileSync(path.join(dir,'csv-input.ruws'),'ruat-workspace 1\nvar\tdata\t1\t2\t'+raw+'\n');
 fromCsv=run(['resume','csv-input.ruws','from_csv.m']).variables.phase.data.map(bits);
}
const recorded=JSON.parse(json).workspace.variables,fromJson=recorded.Z.imag.map(bits);
assert.deepEqual(direct,[bits(-Math.PI),bits(Math.PI)]);assert.equal(counts.net,0);assert.equal(counts.dl,5);
const result={DOM:'simulated anchors/table/controls; actual Node URL/Blob and bytes written only to test directory',old_native_cli:legacy.split(path.sep).at(-1),source_bits:['8000000000000000','0000000000000000'],raw_real_csv:im.toString(),raw_imag_csv:imag.toString(),direct_phase_bits:direct,csv_phase_bits:fromCsv,json_imag_bits:fromJson,counts};
writeFileSync(path.join(dir,'verification.json'),JSON.stringify(result,null,2)+'\n');
if(phase==='old'){assert.deepEqual(fromCsv,[bits(Math.PI),bits(Math.PI)]);assert.deepEqual(fromJson,[bits(0),bits(0)]);assert.equal(im.toString(),'0,0\n');}
else{assert.deepEqual(fromCsv,direct);assert.deepEqual(fromJson,[bits(-0),bits(0)]);assert.equal(im.toString(),'-0,0\n');assert.equal(imag.toString(),'-0,0\n');}
console.log(result);
if(phase!=='old'){
 // Avoid depending on one browser generation: test the standard and the legacy writer.
 const driver=async(useFallback)=>{
  const g=await offlinePage(page,true);
  if(useFallback)g.get('JSON.rawJSON=undefined');
  const save=async(button,name)=>{
    const prev=g.downloads.length;button.click();assert.equal(g.downloads.length,prev+1);
    const event=g.downloads.at(-1);assert.equal(event.filename,name);return event.blob.text();
  };
  const cb=(key,button)=>g.el('values').children.find(r=>r.children[0].children[0].textContent===key).children.at(-1).children.find(x=>x.textContent===button);
  const ordinary='ruat-workspace 2\ncomplex\tZ\t2\t2\t1e-300,-5e-324,1.7976931348623157e308,0\t-1,2.25,3e-27,-7.5\n';
  await g.pick('native',g.file('ordinary.ruws',ordinary));
  let vals=JSON.parse(g.get('JSON.stringify(result.workspace.variables.Z)'));
  const oldCSV=a=>a.slice(0,2).join(',')+'\n'+a.slice(2,4).join(',')+'\n';
  assert.equal(await save(cb('Z','实部'),'Z.csv'),oldCSV(vals.data));
  assert.equal(await save(cb('Z','虚部'),'Z_imag.csv'),oldCSV(vals.imag));
  let std=g.get('JSON.stringify({workspace:result.workspace,simulation:result.simulation,waveform:result.waveform},null,2)');
  assert.equal(await save(g.el('export'),'workspace.json'),std);
  const z='ruat-workspace 2\ncomplex\tBoth\t2\t2\t-0,0,1e-300,-1\t-0,3e-300,0,-0\n';
  await g.pick('native',g.file('both.ruws',z));
  assert.equal(await save(cb('Both','实部'),'Both.csv'),'-0,0\n1e-300,-1\n');
  assert.equal(await save(cb('Both','虚部'),'Both_imag.csv'),'-0,3e-300\n0,-0\n');
  const mixed=JSON.parse(await save(g.el('export'),'workspace.json')).workspace.variables.Both;
  assert.ok(Object.is(mixed.data[0],-0)&&Object.is(mixed.data[1],0)&&Object.is(mixed.imag[0],-0)&&Object.is(mixed.imag[3],-0));
  const project=readFileSync(new URL('../projects/filter.ruat',import.meta.url),'utf8');
  await g.pick('native',g.file('model.ruat',project));
  const ordinaryProject=g.get('result.project'),wave=g.get('result.waveform');
  assert.equal(await save(g.el('saveProject'),'project.ruat'),ordinaryProject);
  assert.equal(await save(g.el('wave'),'waveforms.csv'),wave);
  // The first serialized field is text and the last is mixed finite numeric data.
  const x=g.get('downloadJson({"0":"0 \\u0022-0\\u0022 \\\\ false 10.0 -5e-20","-0":{"negative zero":"-0"},"values":[-0,0,10,1.1e-200,1e20,-0]})');
  const parsed=JSON.parse(x);assert.equal(parsed['0'],'0 "-0" \\ false 10.0 -5e-20');assert.deepEqual(parsed['-0'],{"negative zero":"-0"});
  assert.ok(Object.is(parsed.values[0],-0)&&Object.is(parsed.values.at(-1),-0));assert.deepEqual(parsed.values.slice(1,-1),[0,10,1.1e-200,1e20]);
  // Fill the established per-matrix limit with alternating branch-cut signs.
  const count=100000,raw='ruat-workspace 1\nvar\tz\t100\t1000\t'+Array.from({length:count},(_,i)=>i%2?'0.0':'-0.0').join(',')+'\n';
  await g.pick('native',g.file('all.ruws',raw));const large=JSON.parse(await save(g.el('export'),'workspace.json'));
  const csv=await save(cb('z','CSV'),'z.csv'),rows=csv.trimEnd().split('\n');
  assert.equal(rows.length,100);const expectedRow=Array.from({length:1000},(_,i)=>i%2?'0':'-0').join(',');
  assert.ok(rows.every(row=>row===expectedRow));
  let pos=0,neg=0;for(const [i,v] of large.workspace.variables.z.data.entries()){assert.ok(Object.is(v,i%2?0:-0));if(Object.is(v,-0))neg++;else pos++}
  assert.equal(pos,50000);assert.equal(neg,50000);
  assert.equal(g.counts.net,0);
  return {choice:useFallback?'forced-legacy':'default',jsonRawJSON:g.get('typeof JSON.rawJSON'),positiveZero:pos,negativeZero:neg,ordinaryCSVandJSONByteMatch:true,projectAndWaveByteMatch:true,literalTextUnchanged:true,events:g.counts};
 };
 const a=await driver(false),b=await driver(true);writeFileSync(path.join(dir,'extra.json'),JSON.stringify([a,b],null,2)+'\n');
}
