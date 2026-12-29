// Replays spec/config_cases.tsv and the reference files of tests/data/ through the built wasm file.
// Usage: node wasm/tests/replay.mjs <file.wasm>   (run from the repository root)
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const wasm = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[2])), {});
const x = wasm.exports;
const enc = new TextEncoder();
const mem = () => new DataView(x.memory.buffer);
const alloc = (n) => { const p = x.rm_edl_wasm_alloc(n); assert.ok(p !== 0, 'alloc'); return p; };
const put = (bytes) => { const p = alloc(Math.max(bytes.length, 1)); new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes); return p; };
const unescape = (s) => s.replace(/\\n/g, '\n').replace(/\\r/g, '\r').replace(/\\t/g, '\t');
const rows = (f) => readFileSync(f, 'utf8').split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));
const KINDS = { UnknownKey: 30, UnknownSet: 31, BadNumber: 32, OutOfRange: 33, NegativeStdDev: 34, BadSyntax: 35,
  TooDeep: 36, DuplicateKey: 37, DuplicateSection: 38, NotSupported: 39 };

// Memory calls: a wrong length is a status, not a trap.
const blk = alloc(64);
assert.notEqual(x.rm_edl_wasm_free(blk, 63), 0);
assert.equal(x.rm_edl_wasm_free(blk, 64), 0);
assert.equal(x.rm_edl_wasm_alloc(0), 0);

const size = x.rm_edl_settings_size();
const set = alloc(size), applied = alloc(8), det = alloc(40), meas = alloc(16);
let cases = 0, checks = 0;
for (const c of rows('spec/config_cases.tsv')) {
  const [id, form, raw, expect, chk = ''] = c;
  assert.equal(x.rm_edl_settings_default(set, det), 0);
  const bytes = enc.encode(unescape(raw)), tp = put(bytes);
  const call = form === 'yaml' ? x.rm_edl_settings_apply_yaml : x.rm_edl_settings_apply_env_text;
  const st = call(set, tp, bytes.length, applied, det);
  const w = expect.split(' ');
  if (w[0] === 'ok') {
    assert.equal(st, 0, id);
    assert.equal(mem().getUint32(applied, true), Number(w[1]), id);
  } else {
    assert.equal(st, KINDS[w[1]], id);
    assert.equal(mem().getUint32(det + 20, true), Number(w[2]), `${id} line`);
  }
  for (const k of chk.split(';').filter(Boolean)) {
    const [key, vals] = k.split('=');
    const [v, sd] = vals.split(' ').map(Number);
    const kb = enc.encode(key), kp = put(kb);
    assert.equal(x.rm_edl_settings_get(set, kp, kb.length, meas, det), 0, `${id} ${key}`);
    assert.equal(mem().getFloat64(meas, true), v, `${id} ${key}`);
    assert.equal(mem().getFloat64(meas + 8, true), sd, `${id} ${key} sd`);
    checks++;
    x.rm_edl_wasm_free(kp, Math.max(kb.length, 1));
  }
  x.rm_edl_wasm_free(tp, Math.max(bytes.length, 1));
  cases++;
}
assert.equal(cases, 41);

// Reference files: the plain calls with only double inputs and one double output.
// The bits of each call are compared as text with the native bits written by wasm/tests/native_bits.rs
// (target/wasm-native-bits.tsv, or the file given as the second argument). No tolerance.
// The reference values are still compared with the relative tolerance 1e-12.
const nativeFile = process.argv[3] ?? 'target/wasm-native-bits.tsv';
const nativeRows = new Map();
for (const line of readFileSync(nativeFile, 'utf8').split('\n')) {
  if (!line || line.startsWith('#')) continue;
  const [file, row, fn, status, bits] = line.split('\t');
  const key = `${file}\t${row}\t${fn}`;
  assert.ok(!nativeRows.has(key), `native row twice: ${key}`);
  nativeRows.set(key, { status: Number(status), bits });
}
const seen = new Set();
const out = alloc(8);
let replayed = 0;
for (const [file, module] of [['entry_dynamics', 'entry'], ['parachute', 'parachute'], ['heating', 'heating'], ['plasma', 'plasma']]) {
  rows(`tests/data/${file}.tsv`).forEach(([name, ins, val], row) => {
    const f = x[`rm_edl_${module}_${name}`];
    const args = ins.split(',').filter(Boolean).map(Number);
    if (!f || f.length !== args.length + 2 || name.startsWith('check_')) return;
    const key = `${file}\t${row}\t${name}`;
    const native = nativeRows.get(key);
    assert.ok(native, `missing native row: ${key}`);
    seen.add(key);
    const st = f(...args, out, det);
    assert.equal(st, native.status, `${key} status`);
    if (st === 0) {
      const got = mem().getFloat64(out, true);
      const bits = Number.isNaN(got) ? 'NaN' : mem().getBigUint64(out, true).toString(16).padStart(16, '0');
      assert.equal(bits, native.bits, `${key} bits`);
      const want = Number(val);
      assert.ok(Math.abs(got - want) <= 1e-12 * Math.abs(want), `${file} ${name}: ${got} ${want}`);
    }
    replayed++;
  });
}
for (const key of nativeRows.keys()) assert.ok(seen.has(key), `native row without a wasm call: ${key}`);
assert.ok(replayed >= 8, `replayed ${replayed}`);
assert.equal(seen.size, replayed);
console.log(`wasm replay: ${cases} config cases, ${checks} checks, ${replayed} reference rows, bits equal`);
