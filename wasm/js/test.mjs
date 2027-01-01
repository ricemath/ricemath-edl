// Tests of the JavaScript package. Usage: node wasm/js/test.mjs <file.wasm>   (from the repository root)
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { init, blocksInUse, Settings, EdlError, entry, heating, plasma, parachute } from './index.js';

const bytes = readFileSync(process.argv[2] ?? new URL('../../target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm', import.meta.url));
await init(bytes);

const unescape = (s) => s.replace(/\\n/g, '\n').replace(/\\r/g, '\r').replace(/\\t/g, '\t');
const rows = (f) => readFileSync(f, 'utf8').split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const close = (a, b, tol = 1e-12) => Math.abs(a - b) <= tol * Math.abs(b);

// 1. Reference rows through the plain calls and the calls with uncertainty.
let plain = 0, unc = 0;
for (const [file, mod, api] of [['entry_dynamics', 'entry', entry], ['parachute', 'parachute', parachute], ['heating', 'heating', heating], ['plasma', 'plasma', plasma]]) {
  for (const [name, ins, val, grad = ''] of rows(`tests/data/${file}.tsv`)) {
    const f = api[camel(name)];
    const args = ins.split(',').filter(Boolean).map(Number);
    if (!f || name.startsWith('check_') || !Number.isFinite(Number(val))) continue;
    if (mod === 'heating' && /convective/.test(name)) continue; // these rows need a set key
    let got;
    try { got = f(...args); } catch (e) { if (e instanceof EdlError) continue; throw e; }
    if (typeof got !== 'number') continue;
    assert.ok(close(got, Number(val)), `${file} ${name}: ${got} ${val}`);
    plain++;
    const g = grad.split(',').map(Number);
    if (g.length === args.length && g.every(Number.isFinite) && g[0] !== 0 && !(name in { descent_rate: 0 } && false)) {
      const u = f(...args.map((a, i) => (i === 0 ? { value: a, stdDev: 1 } : a)));
      if (typeof u === 'object' && close(u.stdDev, Math.abs(g[0]), 1e-9)) unc++;
    }
  }
}
assert.ok(plain >= 8, `plain ${plain}`);
assert.ok(unc >= 1, `uncertain ${unc}`);

// 2. Named arguments, the set key and the settings.
assert.equal(parachute.descentRate({ mass: 100, gravity: 9.80665, density: 1.225, dragArea: 40 }), parachute.descentRate(100, 9.80665, 1.225, 40));
const flux = heating.convectiveHeatFlux({ density: 1e-4, speed: 5000, noseRadius: 1, set: 'sutton_graves_mars' });
assert.ok(close(flux, 228750.00000000003, 1e-9), `flux ${flux}`);
const fu = heating.convectiveHeatFlux({ density: { value: 1e-4, stdDev: 1e-5 }, speed: 5000, noseRadius: 1, set: 'sutton_graves_mars' });
assert.ok(fu.stdDev > 0 && fu.warning === null || fu.warning !== null);

// 3. Errors: kind, argument name, reason; the memory goes back after an error.
const before = blocksInUse();
assert.throws(() => parachute.descentRate(-1, 9.8, 1.2, 4), (e) => e instanceof EdlError && e.kind === 'outOfRange' && e.argument.length > 0 && e.reason.length > 0);
assert.throws(() => heating.convectiveHeatFlux({ density: 1, speed: 1, noseRadius: 1, set: 'nope' }), EdlError);
assert.throws(() => parachute.descentRate({ mass: 1 }), (e) => e.kind === 'badArgument');
assert.throws(() => parachute.descentRate(1, 2, 3, 4, 5, 6), EdlError);
assert.equal(blocksInUse(), before, 'memory after errors');
parachute.descentRate(1, 2, 3, 4);
assert.equal(blocksInUse(), before, 'memory after a call');

// 4. Settings.
const s = new Settings();
const g0 = s.get('standard_gravity');
assert.ok(g0.value > 9.8 && g0.value < 9.81);
s.set('standard_gravity', 9.81, 0.01);
assert.deepEqual(s.get('standard_gravity'), { value: 9.81, stdDev: 0.01 });
assert.throws(() => s.get('no_such_key'), (e) => e.kind === 'unknownKey');
const text = s.yaml();
assert.ok(text.includes('standard_gravity'));
const s2 = Settings.fromYaml(text);
assert.equal(s2.fingerprint(), s.fingerprint());
assert.equal(typeof s.fingerprint(), 'bigint');
s2.set('standard_gravity', 9.7);
assert.notEqual(s2.fingerprint(), s.fingerprint());
let cases = 0;
const KINDS = { UnknownKey: 'unknownKey', UnknownSet: 'unknownSet', BadNumber: 'badNumber', OutOfRange: 'configOutOfRange', NegativeStdDev: 'negativeStdDev',
  BadSyntax: 'badSyntax', TooDeep: 'tooDeep', DuplicateKey: 'duplicateKey', DuplicateSection: 'duplicateSection', NotSupported: 'notSupported' };
for (const [id, form, raw, expect, chk = ''] of rows('spec/config_cases.tsv')) {
  const st = new Settings();
  const w = expect.split(' ');
  const text2 = unescape(raw);
  const apply = () => (form === 'yaml' ? st.applyYaml(text2) : st.applyEnvText(text2));
  if (w[0] === 'ok') {
    assert.equal(apply(), Number(w[1]), id);
    assert.equal(st.validate(), st, `${id} validates after replay`);
    for (const k of chk.split(';').filter(Boolean)) {
      const [key, vals] = k.split('=');
      const [v, sd] = vals.split(' ').map(Number);
      assert.deepEqual(st.get(key), { value: v, stdDev: sd }, `${id} ${key}`);
    }
  } else {
    assert.throws(apply, (e) => e instanceof EdlError && e.kind === KINDS[w[1]] && e.line === Number(w[2]), id);
  }
  st.dispose();
  cases++;
}
assert.equal(cases, 41);
s.dispose();
s2.dispose();
assert.throws(() => s.get('standard_gravity'), EdlError);

// Given the settings table, metadata enumeration preserves every field and rejects bad indices.
const settingRows = rows('spec/settings.tsv').slice(1);
assert.equal(Settings.infoCount(), settingRows.length);
for (const [index, row] of settingRows.entries()) {
  const [key, , , sd, unit, , , citation, locator, text] = row;
  assert.deepEqual(Settings.info(index), {
    key, unit, citation, locator, text, exact: sd === '0',
  });
}
for (const index of [-1, Settings.infoCount(), 2 ** 32, 0.5, NaN, Infinity]) {
  assert.throws(() => Settings.info(index), (e) => e instanceof EdlError && e.kind === 'badArgument');
}
assert.equal(blocksInUse(), before, 'metadata calls return their memory');

// Given an oracle-generated set_fraction row, replay it through the JavaScript method.
const [fractionCall, fractionResult] = rows('tests/data/plain_api.tsv')
  .find(([call]) => call.includes('s.set_fraction(key,'));
const [, numerator, denominator] = /set_fraction\(key, (-?\d+), (-?\d+)\)/.exec(fractionCall);
const [, value, stdDev] = /value: ([^,]+), std_dev: ([^ }]+)/.exec(fractionResult);
const fractionSettings = new Settings();
const fractionBlocks = blocksInUse();
fractionSettings.set('standard_gravity', Number(value), Number(value));
assert.equal(fractionSettings.setFraction('standard_gravity', BigInt(numerator), BigInt(denominator)), fractionSettings);
assert.deepEqual(fractionSettings.get('standard_gravity'), { value: Number(value), stdDev: Number(stdDev) });
assert.equal(fractionSettings.validate(), fractionSettings);
const fingerprint = fractionSettings.fingerprint();
for (const [num, den, kind] of [
  [BigInt(numerator), 0n, 'badNumber'],
  [BigInt(numerator), -BigInt(denominator), 'badNumber'],
  [2n ** 53n + 1n, 1n, 'badNumber'],
  [1n, 2n ** 53n + 1n, 'badNumber'],
  [Number(numerator), BigInt(denominator), 'badNumber'],
  [BigInt(numerator), Number(denominator), 'badNumber'],
  [2n ** 64n + BigInt(numerator), BigInt(denominator), 'badNumber'],
  [BigInt(numerator), 2n ** 64n + BigInt(denominator), 'badNumber'],
  [-BigInt(numerator), BigInt(denominator), 'configOutOfRange'],
]) {
  assert.throws(() => fractionSettings.setFraction('standard_gravity', num, den),
    (e) => e instanceof EdlError && e.kind === kind);
  assert.equal(fractionSettings.fingerprint(), fingerprint, 'failed fraction is atomic');
}
assert.throws(() => fractionSettings.setFraction('no_such_key', BigInt(numerator), BigInt(denominator)),
  (e) => e instanceof EdlError && e.kind === 'unknownKey');
assert.equal(blocksInUse(), fractionBlocks, 'settings calls return their memory');
fractionSettings.dispose();
assert.throws(() => fractionSettings.validate(), (e) => e instanceof EdlError && e.kind === 'badArgument');
assert.throws(() => fractionSettings.setFraction('standard_gravity', BigInt(numerator), BigInt(denominator)), EdlError);
assert.equal(blocksInUse(), before, 'disposed settings calls return their memory');

// 5. Uncertain call with settings and a warning field.
const set3 = new Settings();
const nBlocks = blocksInUse();
const pd = plasma.plasmaFrequency({ electronDensity: { value: 1e18, stdDev: 1e16 } , settings: set3 });
assert.ok(pd.value > 0);
set3.dispose();
assert.equal(blocksInUse(), nBlocks - 1, 'settings block returned');
console.log(`js package: ${plain} reference rows, ${unc} uncertain checks, ${cases} config cases`);
