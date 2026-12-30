// Dependency-free actual built WASM exports, genuine public synthetic V2 fixtures.
// Usage: node validation/native-physics-viewer/smoke.mjs target/native-physics-viewer.wasm
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const directory = path.dirname(fileURLToPath(import.meta.url));
const wasm = process.argv[2] ?? path.resolve(directory, '../../target/native-physics-viewer.wasm');
const { instance } = await WebAssembly.instantiate(await fs.readFile(wasm), {});
const w = instance.exports;
const unsigned = x => BigInt.asUintN(64, x);
const n = x => Number(unsigned(x));
const value = x => {
    const a = new DataView(new ArrayBuffer(8));
    a.setBigUint64(0, unsigned(x), false);
    return a.getFloat64(0, false);
};
const RC = await fs.readFile(path.join(directory, 'rc.ndjson'));
const R = await fs.readFile(path.join(directory, 'resistor.ndjson'));
const X = [0, 2, -1, 3, -2, 3, -2, 1, 1, -4, 4, -4, 4, 0, 5, -5, 2, 0];
const assertNear = (x, y) => assert.ok(Math.abs(x - y) <= 64 * Number.EPSILON);

function play(bytes, index, budget, chunk = 65536) {
    assert.equal(w.nv_view_reset(BigInt(index), budget, BigInt(bytes.length), 1048576n, 1048576n), 0);
    for (let at = 0; at < bytes.length; at += chunk) {
        const b = bytes.subarray(at, at + chunk);
        new Uint8Array(w.memory.buffer, w.nv_view_input_ptr(), b.length).set(b);
        assert.equal(w.nv_view_feed(b.length), 0);
    }
    return w.nv_view_finish();
}
function point(i) {
    return {
        ordinal: n(w.nv_view_point_field(i, 0)),
        t: value(w.nv_view_point_field(i, 1)),
        index: n(w.nv_view_point_field(i, 2)),
        unit: n(w.nv_view_point_field(i, 3)),
        value: value(w.nv_view_point_field(i, 4)),
    };
}
assert.equal(w.nv_view_chunk_capacity(), 65536);
for (const index of [0, 1]) {
    assert.equal(play(RC, index, 1024, 7), 1);
    assert.equal(w.nv_view_error_code(), 0);
    assert.equal(n(w.nv_view_progress_field(2)), RC.length);
    assert.equal(n(w.nv_view_progress_field(4)), 6);
    assert.equal(w.nv_view_point_count(), 6);
    for (let i = 0; i < 6; ++i) {
        const p = point(i), t = [0, 1, 2, 2.5, 4, 5.5][i];
        assert.deepEqual([p.ordinal, p.t, p.index, p.unit], [i, t, index, index]);
        assertNear(p.value, index === 0 ? t : 1);
    }
}
for (const [budget, indices] of [
    [4, [0, 14, 15, 17]],
    [8, [0, 3, 4, 8, 9, 14, 15, 17]],
    [12, [0, 3, 4, 5, 6, 9, 10, 11, 12, 14, 15, 17]],
    [18, Array.from({ length: 18 }, (_, i) => i)],
]) {
    assert.equal(play(R, 0, budget), 1);
    assert.equal(n(w.nv_view_progress_field(4)), 18);
    assert.equal(w.nv_view_point_count(), indices.length);
    for (const [i, o] of indices.entries()) {
        assert.deepEqual(point(i), { ordinal: o, t: o, index: 0, unit: 0, value: X[o] });
    }
}
let prefix = 0;
for (let i = 0; i < 4; ++i) prefix = RC.indexOf(10, prefix) + 1;
assert.equal(play(RC.subarray(0, prefix), 0, 4, 7), 2);
assert.equal(w.nv_view_error_code(), 8);
assert.equal(n(w.nv_view_error_offset()), prefix);
assert.equal(w.nv_view_point_count(), 1);
assert.equal(w.nv_view_reset(0n, 4, BigInt(RC.length), BigInt(RC.length - 1), 1048576n), 3);
assert.equal(w.nv_view_error_code(), 2);
assert.equal(n(w.nv_view_progress_field(0)), 0);
assert.equal(w.nv_view_reset(0n, 4, BigInt(RC.length), 1048576n, 1048576n), 0);
assert.equal(w.nv_view_feed(65537), 3);
assert.equal(w.nv_view_error_code(), 3);
assert.equal(n(w.nv_view_progress_field(0)), 0);
console.log('actual offline viewer WASM public smoke passed (recorded/untrusted synthetic V2 fixtures)');
