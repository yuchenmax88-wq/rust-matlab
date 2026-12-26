// Run from repository root after building the offline page. No npm packages.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = path => readFileSync(path, 'utf8');
const page = read('target/RUAT.html');
const source = page.match(/<script>([\s\S]+)<\/script>/)[1];
new Function(source); // Parse the UI script without executing it.
const bytes = Buffer.from(source.match(/atob\('([^']+)'\)/)[1], 'base64');
const {instance:{exports:engine}} = await WebAssembly.instantiate(bytes);
function compute(script, file = '') {
  const input = Buffer.from(script + '\0' + file);
  const offset = engine.ruat_input(input.length);
  assert.ok(offset);
  new Uint8Array(engine.memory.buffer, offset, input.length).set(input);
  const output = engine.ruat_compute();
  return JSON.parse(Buffer.from(engine.memory.buffer, output, engine.ruat_size()).toString());
}
const fit = compute(read('examples/fit.m'));
assert.equal(fit.simulation.status,'pass');
const csv = compute('x=data(:,1)', '1,2\n3,4');
assert.deepEqual(csv.workspace.variables.x.data,[1,3]);
const filter = compute('',read('projects/filter.ruat'));
assert.equal(filter.error,undefined);
assert.equal(filter.simulation.status,'pass');
assert.equal(filter.waveform.trim().split('\n').length,502);
assert.equal(filter.workspace.variables.tau.rows,3);
assert.ok(filter.snapshot.startsWith('ruat-workspace 1'));
const changed = compute('x=tau(1,1)',filter.project);
assert.equal(changed.workspace.variables.x.data[0],0.0005);
assert.deepEqual(compute('',changed.project).workspace,changed.workspace);
assert.deepEqual(compute('',changed.snapshot).workspace,changed.workspace);
assert.equal(compute('',changed.snapshot).simulation,null);
assert.equal(compute('',read('projects/rc-locked.ruat')).simulation.status,'pass');
assert.match(compute('','ruat 2\ninvalid').error,/database/);
assert.equal(compute('','ruat-workspace 1\nvar\tRfit\t1\t1\t1\nhistory\tx=1/0').simulation,null);
assert.ok(page.includes('data-preset="filter"'));
assert.ok(page.includes('Filter@1'));
const ac = compute(read('examples/frequency.m'));
assert.equal(ac.error,undefined);
assert.equal(ac.workspace.schema,2);
assert.equal(ac.workspace.variables.H.imag[20],-0.5);
assert.equal(ac.workspace.variables.H.data[20],0.5);
assert.ok(Math.abs(ac.workspace.variables.phase.data[20]+Math.PI/4)<1e-12);
assert.ok(ac.snapshot.startsWith('ruat-workspace 2'));
assert.deepEqual(compute('',ac.snapshot).workspace,ac.workspace);
const complexProject = compute('Z=1+2i',filter.project);
assert.deepEqual(compute('',complexProject.project).workspace,complexProject.workspace);
assert.match(compute('Rfit=1000+1i').error,/real/);
const sparse=compute(read('examples/sparse.m'));
assert.ok(sparse.workspace.variables.residual.data[0]<1e-12);
assert.ok(page.includes('data-preset="frequency"'));
assert.ok(page.includes('data-preset="sparse"'));
console.log('Offline WASM passed: real/complex snapshots, frequency, sparse, CSV, projects and errors.');
// Independent entry point; the receipt is not a script or an instruction to run a model.
const archive=Buffer.from(read('validation/fixtures/g3_offline_review/c25-verified-envelope.b64'),'base64');
const receipt=Buffer.from(read('validation/fixtures/g3_project_review_carry/intended/receipt.json'));
function inspectReview(frame){
 const pos=engine.ruat_input(frame.length);assert.ok(pos);new Uint8Array(engine.memory.buffer,pos,frame.length).set(frame);
 const result=engine.ruat_review_inspect();return JSON.parse(Buffer.from(engine.memory.buffer,result,engine.ruat_size()).toString());
}
function reviewFrame(mode,model,expected=Buffer.alloc(0)){
 const head=Buffer.alloc(5);head[0]=mode;head.writeUInt32LE(model.length,1);return Buffer.concat([head,model,expected]);
}
assert.equal(inspectReview(reviewFrame(0,archive)).external,'not-supplied');
const checked=inspectReview(reviewFrame(1,archive,receipt));assert.equal(checked.external,'matched');assert.equal(checked.covered_records,1);assert.equal(checked.selected_records,2);
assert.match(inspectReview(reviewFrame(1,archive)).error,/C26_FRAME/);
assert.match(inspectReview(reviewFrame(0,archive,receipt)).error,/C26_FRAME/);
assert.match(inspectReview(reviewFrame(1,archive,Buffer.from('another'))).error,/C25_REVIEW_EXTERNAL/);
assert.match(inspectReview(Buffer.from([1])).error,/C26_FRAME/);
assert.equal(compute('x=2+3').workspace.variables.x.data[0],5);
console.log('Offline review WASM passed: held receipt, 1/2 coverage, invalid frames; ordinary compute remains separate.');

// Exercise the explicit, computing trace ABI, independent of the review-only ABI.
function traceReceipt(archive, field, unit) {
  const input = Buffer.concat([Buffer.from(field+'\n'+unit+'\n'), archive]);
  const offset = engine.ruat_input(input.length);
  assert.ok(offset);
  new Uint8Array(engine.memory.buffer, offset, input.length).set(input);
  const out = engine.ruat_trace_receipt();
  return JSON.parse(Buffer.from(engine.memory.buffer, out, engine.ruat_size()).toString());
}
const reviewedArchive = Buffer.from(read('validation/fixtures/g3_offline_review/c25-verified-envelope.b64'), 'base64');
const projected = traceReceipt(reviewedArchive, 'Vc', 'V');
assert.equal(projected.result_id, '30f5e0522357a9c9ead346f6735fa6db073cb020af61f6fcaab941efb8f95204');
assert.equal(projected.samples, 501);
assert.equal(projected.carried_review.covered, 1);
assert.equal(projected.carried_review.selected, 2);
assert.equal(projected.source_identity_verified, false);
assert.match(traceReceipt(reviewedArchive, 'Vc', 'A').error, /C33_UNIT/);
