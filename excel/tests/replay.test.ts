// Tests of the Excel package. Usage: node excel/tests/replay.test.ts <file.wasm>   (from the repository root)
import { readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import assert from 'node:assert/strict';
import { FUNCTIONS, ExcelError, init, Settings, settingsFromEnvironment, settingsFromEnvText, settingsFromFile, settingsFromYaml, settingsDescribe } from '../src/index.ts';
import { SPECS } from '../generated/specs.ts';

await init(readFileSync(process.argv[2]!));

const rows = (f: string): string[][] => readFileSync(f, 'utf8').split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));
const close = (a: number, b: number, tol = 1e-12): boolean => Math.abs(a - b) <= tol * Math.abs(b);
const fn = (id: string) => FUNCTIONS[id] ?? assert.ok(false, `no function ${id}`) as never;
const code = (f: () => unknown): ExcelError => {
  try { f(); } catch (e) { assert.ok(e instanceof ExcelError, String(e)); return e; }
  return assert.ok(false, 'no error') as never;
};

// 1. Coverage: each call of the C header that takes and gives numbers has an Excel function.
const header = readFileSync('capi/include/ricemath_edl.h', 'utf8');
const calls = [...header.matchAll(/int32_t rm_edl_(entry|heating|plasma|parachute)_(\w+?)\(([^)]*)\);/g)].map((m) => ({ mod: m[1]!, name: m[2]!, params: m[3]! }));
assert.ok(calls.length > 0, 'no function in the header');
let needU = 0, needProp = 0, needPlain = 0;
const isSimple = (p: string): boolean => p.split(',').every((x) => /^\s*(double \w+|int32_t \*out_flag|double \*out\w*|const rm_edl_settings \*settings|const uint8_t \*set_key|size_t set_key_len|rm_edl_detail_t \*detail)\s*$/.test(x));
for (const c of calls) {
  const m = /^(.*?)(_u|_propagate)$/.exec(c.name);
  if (m && m[2] === '_u' && c.params.includes('rm_edl_measured_t *inputs')) {
    needU++; assert.ok(FUNCTIONS[`${c.mod}_${m[1]}`.toUpperCase() + '_U'], `no _U function for ${c.mod}_${c.name}`);
  } else if (m && m[2] === '_propagate' && c.params.includes('const double *values')) {
    needProp++; assert.ok(FUNCTIONS[`${c.mod}_${m[1]}`.toUpperCase() + '_PROPAGATE'], `no _PROPAGATE function for ${c.mod}_${c.name}`);
  } else if (!m && !c.name.endsWith('_batch') && isSimple(c.params) && !c.params.includes('out_flag')) {
    needPlain++; assert.ok(FUNCTIONS[`${c.mod}_${c.name.replace(/_with$/, '')}`.toUpperCase()], `no function for ${c.mod}_${c.name}`);
  }
}
assert.ok(needU > 0 && needProp > 0 && needPlain > 0, `coverage found ${needPlain} plain, ${needU} _u, ${needProp} _propagate`);
for (const s of SPECS) assert.ok(FUNCTIONS[s.id], s.id);

// 2. The reference data of the other languages, read in place.
const camel = (s: string): string => s.replace(/_(\w)/g, (_, c: string) => c.toUpperCase());
const byFn = new Map(SPECS.map((s) => [`${s.module}:${camel(s.id.slice(s.module.length + 1).toLowerCase())}`, s]));
let plain = 0, unc = 0, prop = 0;
for (const [file, mod] of [['entry_dynamics', 'entry'], ['parachute', 'parachute'], ['heating', 'heating'], ['plasma', 'plasma']] as const) {
  for (const [name, ins, val, grad = ''] of rows(`tests/data/${file}.tsv`)) {
    const s = byFn.get(`${mod}:${camel(name!)}`);
    const args = (ins ?? '').split(',').filter(Boolean).map(Number);
    if (!s || name!.startsWith('check_') || !Number.isFinite(Number(val)) || (mod === 'heating' && /convective/.test(name!))) continue;
    let got: unknown;
    try { got = fn(s.id)(...args); } catch (e) { if (e instanceof ExcelError) continue; throw e; }
    if (typeof got !== 'number') continue;
    assert.ok(close(got, Number(val)), `${file} ${name}: ${got} ${val}`);
    plain++;
    const g = grad.split(',').map(Number);
    if (s.u && g.length === args.length && g.every(Number.isFinite) && g[0] !== 0) {
      const r = fn(s.id + '_U')(...args, 1, ...args.slice(1).map(() => 0)) as number[][];
      assert.equal(r[0]!.length, 3);
      if (close(r[0]![1]!, Math.abs(g[0]!), 1e-9)) unc++;
    }
    if (s.propagate && g.length === args.length && g.every(Number.isFinite)) {
      const r = fn(s.id + '_PROPAGATE')(...args, ...args.map(() => 0), undefined) as number[][];
      assert.equal(r[0]!.length, 3 + args.length);
      if (close(r[0]![3]!, g[0]!, 1e-9)) prop++;
    }
  }
}
assert.ok(plain >= 8 && unc >= 1 && prop >= 1, `reference rows ${plain} ${unc} ${prop}`);

// 3. One invalid input for each function; the message names the argument.
for (const s of SPECS) {
  const good = s.args.map(() => 1);
  const bad = fn(s.id) && code(() => fn(s.id)('abc', ...good.slice(1)));
  assert.equal(bad.code, '#VALUE!', s.id);
  assert.ok(bad.message.startsWith(s.args[0]!), `${s.id}: ${bad.message}`);
  if (s.u) {
    const e = code(() => fn(s.id + '_U')(...good, -1, ...good.slice(1).map(() => 0)));
    assert.equal(e.code, '#NUM!'); assert.ok(e.message.startsWith(`${s.args[0]}_sd`), e.message);
  }
  if (s.propagate) {
    const e = code(() => fn(s.id + '_PROPAGATE')(...good, ...good.map(() => 0), [[1, 2]]));
    assert.equal(e.code, '#VALUE!'); assert.ok(e.message.startsWith('correlation'), e.message);
  }
}
const range = code(() => FUNCTIONS['PARACHUTE_DESCENT_RATE']!(-1, 9.80665, 1.225, 40));
assert.equal(range.code, '#NUM!');
assert.ok(range.message.startsWith('mass'), range.message);

// 4. Ranges, the uncertainty row, correlation.
const rates = FUNCTIONS['PARACHUTE_DESCENT_RATE']!([[100], [200]], 9.80665, 1.225, 40) as number[][];
assert.equal(rates.length, 2);
assert.ok(close(rates[0]![0]!, FUNCTIONS['PARACHUTE_DESCENT_RATE']!(100, 9.80665, 1.225, 40) as number));
assert.equal(code(() => FUNCTIONS['PARACHUTE_DESCENT_RATE']!([[1], [2]], 9.8, 1.2, [[1, 2]])).code, '#VALUE!');
const u = FUNCTIONS['PARACHUTE_DESCENT_RATE_U']!(100, 9.80665, 1.225, 40, 1, 0, 0, 0) as number[][];
assert.ok(close(u[0]![1]!, 0.0316, 1e-2) && (u[0]![2] as unknown) === '', JSON.stringify(u));
const id2 = [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]];
const p1 = FUNCTIONS['PARACHUTE_DESCENT_RATE_PROPAGATE']!(100, 9.80665, 1.225, 40, 1, 0.01, 0, 0, id2) as number[][];
const p0 = FUNCTIONS['PARACHUTE_DESCENT_RATE_PROPAGATE']!(100, 9.80665, 1.225, 40, 1, 0.01, 0, 0) as number[][];
assert.ok(close(p1[0]![1]!, p0[0]![1]!, 1e-12) && p1[0]!.length === 7);
assert.equal(code(() => FUNCTIONS['PARACHUTE_DESCENT_RATE_PROPAGATE']!(1, 1, 1, 1, 0, 0, 0, 0, [[1, 0.5, 0, 0], [0.5, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 2]])).code, '#NUM!');

// 5. Settings: set key, text, default, YAML, describe, file, environment, replay of spec/config_cases.tsv.
const flux = FUNCTIONS['HEATING_CONVECTIVE_HEAT_FLUX']!(1e-4, 5000, 1, 'sutton_graves_mars') as number;
assert.ok(close(flux, 228750.00000000003, 1e-9), `flux ${flux}`);
assert.equal(code(() => FUNCTIONS['HEATING_CONVECTIVE_HEAT_FLUX']!(1e-4, 5000, 1, 'nope')).code, '#VALUE!');
const g0 = FUNCTIONS['ENTRY_BALLISTIC_PEAK_DECELERATION_G']!(7000, -0.1, 8000) as number;
const g1 = FUNCTIONS['ENTRY_BALLISTIC_PEAK_DECELERATION_G']!(7000, -0.1, 8000, 'edl:\n  standard_gravity: 5\n') as number;
assert.ok(g1 > g0 * 1.5, `${g0} ${g1}`);
FUNCTIONS['SETTINGS_DEFAULTS']!();
assert.equal(FUNCTIONS['SETTINGS_FROM_YAML']!('edl:\n  standard_gravity: 5\n'), 1);
assert.ok(close(FUNCTIONS['ENTRY_BALLISTIC_PEAK_DECELERATION_G']!(7000, -0.1, 8000) as number, g1));
const described = settingsDescribe();
const row = described.find((r) => r[0] === 'standard_gravity');
assert.deepEqual(row, ['standard_gravity', 5, 0, 'text']);
assert.equal(described.find((r) => r[0] === 'constants.speed_of_light')![3], 'default');
const text = FUNCTIONS['SETTINGS_YAML']!() as string;
assert.ok(text.includes('standard_gravity'));
FUNCTIONS['SETTINGS_SET']!('constants.speed_of_light', 3e8, 10);
assert.equal(settingsDescribe().find((r) => r[0] === 'constants.speed_of_light')![3], 'program');
FUNCTIONS['SETTINGS_DEFAULTS']!();
assert.equal(settingsDescribe().find((r) => r[0] === 'standard_gravity')![3], 'default');
const file = `${tmpdir()}/ricemath_edl_excel_test.yml`;
writeFileSync(file, 'edl:\n  constants.gravitational_constant: 6.7e-11\n');
assert.equal(settingsFromFile(file), 1);
assert.equal(settingsDescribe().find((r) => r[0] === 'constants.gravitational_constant')![3], file);
FUNCTIONS['SETTINGS_DEFAULTS']!();
assert.equal(settingsFromEnvironment({ RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT: '3e8', OTHER: 'x' }), 1);
assert.equal(settingsDescribe().find((r) => r[0] === 'constants.speed_of_light')![1], 3e8);
FUNCTIONS['SETTINGS_DEFAULTS']!();

const unescape = (s: string): string => s.replace(/\\n/g, '\n').replace(/\\r/g, '\r').replace(/\\t/g, '\t');
let cases = 0;
for (const [id, form, raw, expect, chk = ''] of rows('spec/config_cases.tsv')) {
  FUNCTIONS['SETTINGS_DEFAULTS']!();
  const w = expect!.split(' ');
  const t = unescape(raw!);
  const apply = (): number => (form === 'yaml' ? settingsFromYaml(t) : settingsFromEnvText(t));
  if (w[0] === 'ok') {
    assert.equal(apply(), Number(w[1]), id);
    const d = new Map(settingsDescribe().map((r) => [r[0], r]));
    for (const k of chk.split(';').filter(Boolean)) {
      const [key, vals] = k.split('=') as [string, string];
      const [v, sd] = vals.split(' ').map(Number);
      const r = d.get(key);
      if (r) { assert.equal(r[1], v, `${id} ${key}`); assert.equal(r[2], sd, `${id} ${key}`); }
    }
  } else {
    const e = code(apply);
    assert.equal(e.code, /^(NegativeStdDev|OutOfRange)$/.test(w[1]!) ? '#NUM!' : '#VALUE!', id);
    assert.ok(e.message.length > 0, id);
  }
  cases++;
}
assert.equal(cases, 41);
FUNCTIONS['SETTINGS_DEFAULTS']!();
// Given the coverage table, when resolving aliases, then each named API exists.
const batchIds = new Set<string>();
const withIds = new Set<string>();
for (const line of readFileSync('docs/language-coverage.md', 'utf8').split('\n')) {
  const cells = line.split('|').map((v) => v.trim());
  if (cells[1] !== 'excel') continue;
  const alias = /the name is RICEMATH\.EDL\.([A-Z_]+)/.exec(cells[3] ?? '');
  if (!alias) continue;
  fn(alias[1]!);
  if (cells[2]!.endsWith('_batch')) batchIds.add(alias[1]!);
  if (cells[2]!.endsWith('_with')) withIds.add(alias[1]!);
}
assert.equal(batchIds.size, 8);
assert.equal(withIds.size, 12);

// Given oracle inputs, when using ranges or explicit settings, then the result
// replays the same reference value. No skipped errors in these task replays.
const testedBatch = new Set<string>();
const testedWith = new Set<string>();
const defaultYaml = fn('SETTINGS_YAML')() as string;
const special: Record<string, [string, string?]> = {
  convective_mars: ['HEATING_CONVECTIVE_HEAT_FLUX', 'sutton_graves_mars'],
  fay_riddell: ['HEATING_FAY_RIDDELL_HEAT_FLUX', 'fay_riddell_1958'],
  venus_low: ['HEATING_RADIATIVE_HEAT_FLUX_VENUS', 'venus_radiative'],
  venus_high: ['HEATING_RADIATIVE_HEAT_FLUX_VENUS', 'venus_radiative'],
};
for (const [file, mod] of [['entry_dynamics', 'entry'], ['parachute', 'parachute'], ['heating', 'heating'], ['plasma', 'plasma']] as const) {
  for (const [name, ins, expected] of rows(`tests/data/${file}.tsv`)) {
    const [id, set] = special[name!] ?? [`${mod}_${name}`.toUpperCase()];
    if (!batchIds.has(id!) && !withIds.has(id!)) continue;
    const args = ins!.split(',').map(Number);
    const value = Number(expected);
    if (!Number.isFinite(value)) continue;
    if (batchIds.has(id!)) {
      const rangeArgs = args.map((v) => [[v], [v]]);
      const got = fn(id!)(...rangeArgs, set) as number[][];
      assert.equal(got.length, 2, id);
      for (const row of got) assert.ok(close(row[0]!, value), `${id} range: ${row[0]} ${value}`);
      const mixed = fn(id!)(rangeArgs[0]!, ...args.slice(1), set) as number[][];
      assert.deepEqual(mixed, got, `${id} broadcasting`);
      testedBatch.add(id!);
    }
    if (withIds.has(id!)) {
      const got = fn(id!)(...args, set ?? defaultYaml) as number;
      assert.ok(close(got, value), `${id} settings: ${got} ${value}`);
      testedWith.add(id!);
    }
  }
}
// The blackout predicate uses the same generated plasma-frequency inputs.
for (const [name, ins, expected] of rows('tests/data/plasma.tsv')) {
  if (name !== 'plasma_frequency') continue;
  const density = Number(ins);
  const frequency = Number(expected);
  assert.equal(fn('PLASMA_IS_BLACKED_OUT')(density, frequency / 2, defaultYaml), true);
  assert.equal(fn('PLASMA_IS_BLACKED_OUT')(density, frequency * 2, defaultYaml), false);
  testedWith.add('PLASMA_IS_BLACKED_OUT');
}
assert.deepEqual([...testedBatch].sort(), [...batchIds].sort());
assert.deepEqual([...testedWith].sort(), [...withIds].sort());

// Given the exported Settings type, when calling its aliases, then the default,
// read, apply, named-set and fingerprint operations agree with worksheet calls.
const settings = new Settings();
try {
  assert.equal(settings.yaml(), defaultYaml);
  assert.equal(typeof settings.fingerprint(), 'bigint');
  const key = 'standard_gravity';
  assert.equal(settings.get(key).value, settingsDescribe().find((r) => r[0] === key)![1]);
  const before = settings.fingerprint();
  settings.setNamed('constants', 'codata2022_iau2015');
  assert.equal(settings.fingerprint(), before);
  assert.equal(settings.applyYaml(defaultYaml) > 0, true);
  assert.equal(settings.fingerprint(), before);
} finally {
  settings.dispose();
}

// Given generated config cases containing fractions, when setting a worksheet
// fraction, then values and standard deviations match the core parser.
let fractions = 0;
for (const [, form, raw, expected] of rows('spec/config_cases.tsv')) {
  if (form !== 'yaml' || !expected!.startsWith('ok')) continue;
  for (const match of unescape(raw!).matchAll(/^  ([a-z][a-z0-9_.]*): (-?\d+)\/(\d+)\s*$/gm)) {
    const [, key, numerator, denominator] = match;
    fn('SETTINGS_DEFAULTS')();
    const reference = Settings.fromYaml(`edl:\n  ${key}: ${numerator}/${denominator}\n`);
    try {
      const before = fn('SETTINGS_YAML')();
      assert.equal(fn('SETTINGS_VALIDATE')(), true);
      assert.equal(fn('SETTINGS_YAML')(), before);
      fn('SETTINGS_SET_FRACTION')(key, Number(numerator), Number(denominator));
      assert.equal(fn('SETTINGS_YAML')(), reference.yaml());
      if (!key!.endsWith('_sd')) {
        const got = settingsDescribe().find((r) => r[0] === key)!;
        assert.equal(got[1], reference.get(key!).value);
        assert.equal(got[2], reference.get(key!).stdDev);
        assert.equal(got[3], 'program');
      }
      assert.equal(fn('SETTINGS_VALIDATE')(), true);
      fractions++;
    } finally {
      reference.dispose();
    }
  }
}
assert.ok(fractions > 0, 'no generated fraction case replayed');
for (const [key, n, d] of [
  ['standard_gravity', 1, 0], ['standard_gravity', 1, -1],
  ['standard_gravity', 1, 1 / 2], ['standard_gravity', 2 ** 54, 1],
  ['standard_gravity', 1, 2 ** 54], ['standard_gravity', 'x', 1],
  ['standard_gravity', 0, 1], ['unknown_key', 1, 1],
  ['standard_gravity:\n  vacuum_permittivity', 1, 1],
] as const) {
  const before = fn('SETTINGS_YAML')();
  code(() => fn('SETTINGS_SET_FRACTION')(key, n, d));
  assert.equal(fn('SETTINGS_YAML')(), before, 'fraction error changed settings');
}
fn('SETTINGS_DEFAULTS')();
console.log(`Excel gap aliases: ${testedBatch.size} ranges, ${testedWith.size} settings, ${fractions} fraction replays`);

console.log(`excel package: ${SPECS.length} functions, ${plain} reference rows, ${unc} uncertain, ${prop} propagate, ${cases} config cases`);
