// The Excel (Office.js) custom functions of ricemath-edl, over the package of wasm/js/.
import * as edl from '../../wasm/js/index.js';
import { SPECS, FIXED_IDS } from '../generated/specs.ts';
import type { Arg, Cell, Result, Spec } from './types.ts';

/** The error of a custom function: `code` is the Excel error `#VALUE!` or `#NUM!`. */
export class ExcelError extends Error {
  code: '#VALUE!' | '#NUM!';
  constructor(code: '#VALUE!' | '#NUM!', message: string) {
    super(message);
    this.name = 'ExcelError';
    this.code = code;
  }
}

const NUM_KINDS = new Set(['outOfRange', 'notFinite', 'badStdDev', 'negativeStdDev', 'configOutOfRange', 'badCorrelation']);

/** Changes an error of the library into an Excel error that names the argument. */
export function toExcelError(e: unknown): ExcelError {
  if (e instanceof ExcelError) return e;
  if (e instanceof edl.EdlError) {
    const text = e.argument ? `${e.argument}: ${e.reason}` : e.reason;
    return new ExcelError(NUM_KINDS.has(e.kind) ? '#NUM!' : '#VALUE!', text);
  }
  return new ExcelError('#VALUE!', e instanceof Error ? e.message : String(e));
}

const isRange = (a: Arg): a is Cell[][] => Array.isArray(a);

function num(v: Arg, name: string): number {
  if (typeof v !== 'number' || !Number.isFinite(v)) throw new ExcelError('#VALUE!', `${name}: a number is needed`);
  return v;
}

/** Origin of each key of the default settings, for SETTINGS_DESCRIBE. */
const origins = new Map<string, string>();

function extraOf(arg: Cell, temp: edl.Settings[]): edl.Extra {
  if (arg === undefined || arg === null || arg === '') return {};
  if (typeof arg !== 'string') throw new ExcelError('#VALUE!', 'settings: a set key or the text of settings is needed');
  if (/[\n:]/.test(arg)) {
    try {
      const s = edl.Settings.fromYaml(arg);
      temp.push(s);
      return { settings: s };
    } catch (e) {
      throw toExcelError(e);
    }
  }
  return { set: arg };
}

function note(w: { kind: string; input: string } | null): string {
  return w ? `${w.kind}: ${w.input}` : '';
}

type Api = Record<string, (...a: unknown[]) => unknown>;
const api = (s: Spec): Api => (edl as unknown as Record<string, Api>)[s.module]!;

/** Gives the shape of the first range, and checks that the other ranges have the same shape. */
function shapeOf(args: Arg[], names: string[]): [number, number] | null {
  let shape: [number, number] | null = null;
  args.forEach((a, i) => {
    if (!isRange(a)) return;
    const s: [number, number] = [a.length, a[0]?.length ?? 0];
    if (shape && (shape[0] !== s[0] || shape[1] !== s[1])) throw new ExcelError('#VALUE!', `${names[i]}: the ranges have different sizes`);
    shape ??= s;
  });
  return shape;
}

function pick(a: Arg, r: number, c: number): Cell {
  return isRange(a) ? a[r]?.[c] : a;
}

function plain(s: Spec, args: Arg[]): Result {
  const n = s.args.length;
  const run = (r: number, c: number): number | boolean => {
    const vals = s.args.map((name, i) => num(pick(args[i], r, c), name));
    const temp: edl.Settings[] = [];
    try {
      const extra = extraOf(pick(args[n], r, c), temp);
      const out = Object.keys(extra).length ? api(s)[s.fn]!(...vals, extra) : api(s)[s.fn]!(...vals);
      return out as number | boolean;
    } catch (e) {
      throw toExcelError(e);
    } finally {
      temp.forEach((t) => t.dispose());
    }
  };
  const shape = shapeOf(args.slice(0, n), s.args);
  if (!shape) return run(0, 0);
  return Array.from({ length: shape[0] }, (_, r) => Array.from({ length: shape[1] }, (_, c) => run(r, c)));
}

function uncertain(s: Spec, args: Arg[]): Result {
  const n = s.args.length;
  const names = [...s.args, ...s.args.map((a) => `${a}_sd`)];
  const vals = names.map((name, i) => num(args[i], name));
  for (let i = n; i < 2 * n; i++) if (vals[i]! < 0) throw new ExcelError('#NUM!', `${names[i]}: a standard deviation is not negative`);
  const temp: edl.Settings[] = [];
  try {
    const extra = extraOf(args[2 * n] as Cell, temp);
    const inputs = s.args.map((_, i) => ({ value: vals[i]!, stdDev: vals[n + i]! }));
    const r = api(s)[s.fn]!(...inputs, extra) as edl.Propagated;
    return [[r.value, r.stdDev, note(r.warning)]];
  } catch (e) {
    throw toExcelError(e);
  } finally {
    temp.forEach((t) => t.dispose());
  }
}

function propagate(s: Spec, args: Arg[]): Result {
  const n = s.args.length;
  const names = [...s.args, ...s.args.map((a) => `${a}_sd`)];
  const vals = names.map((name, i) => num(args[i], name));
  for (let i = n; i < 2 * n; i++) if (vals[i]! < 0) throw new ExcelError('#NUM!', `${names[i]}: a standard deviation is not negative`);
  const corr = args[2 * n];
  let flat: number[] | null = null;
  if (isRange(corr)) {
    if (corr.length !== n || corr.some((row) => row.length !== n)) throw new ExcelError('#VALUE!', `correlation: a range of ${n} rows and ${n} columns is needed`);
    flat = corr.flat().map((v) => num(v, 'correlation'));
  } else if (corr !== undefined && corr !== null && corr !== '') {
    throw new ExcelError('#VALUE!', 'correlation: a range is needed');
  }
  const temp: edl.Settings[] = [];
  try {
    const extra = extraOf(args[2 * n + 1] as Cell, temp);
    const r = edl.propagate(s.propagate!, vals.slice(0, n), vals.slice(n), flat, extra, s.plead);
    return [[r.value, r.stdDev, note(r.warning), ...r.gradient]];
  } catch (e) {
    throw toExcelError(e);
  } finally {
    temp.forEach((t) => t.dispose());
  }
}

// --- settings functions -----------------------------------------------------------------------

function noteOrigins(text: string, form: 'yaml' | 'env', origin: string): void {
  let section = '';
  for (const line of text.split(/\r?\n/)) {
    if (form === 'yaml') {
      const m = /^(\s+)([a-z0-9_.]+)\s*:\s*(#.*)?$/.exec(line);
      if (m && m[1]!.length === 2) { section = m[2]!; continue; }
      const k = /^(\s+)([a-z0-9_.]+)\s*:/.exec(line);
      if (k) origins.set(k[1]!.length > 2 && section ? `${section}.${k[2]!}` : k[2]!, origin);
    } else {
      const m = /^\s*(?:export\s+)?RICEMATH_EDL_([A-Z0-9_]+)\s*=/.exec(line);
      if (m) origins.set(m[1]!.toLowerCase().replace(/__/g, '.'), origin);
    }
  }
}

/** Applies the text of a .yml file to the default settings. */
export function settingsFromYaml(text: string, origin = 'text'): number {
  try {
    const n = edl.defaultSettingsObject().applyYaml(text);
    noteOrigins(text, 'yaml', origin);
    return n;
  } catch (e) {
    throw toExcelError(e);
  }
}

/** Applies lines `RICEMATH_EDL_NAME=value` to the default settings. */
export function settingsFromEnvText(text: string, origin = 'text'): number {
  try {
    const n = edl.defaultSettingsObject().applyEnvText(text);
    noteOrigins(text, 'env', origin);
    return n;
  } catch (e) {
    throw toExcelError(e);
  }
}

/** Applies the variables `RICEMATH_EDL_*` of an environment object (for example `process.env`). */
export function settingsFromEnvironment(env: Record<string, string | undefined>): number {
  const lines = Object.entries(env).filter(([k, v]) => k.startsWith('RICEMATH_EDL_') && v !== undefined).map(([k, v]) => `${k}=${v}`);
  if (lines.length === 0) return 0;
  const n = settingsFromEnvText(lines.join('\n'), 'environment variable');
  return n;
}

function settingsDefaults(): string {
  edl.setDefaultSettings(null);
  origins.clear();
  return `default settings ${edl.defaultSettingsObject().fingerprint().toString(16)}`;
}

function settingsSet(key: Cell, value: Cell, sd: Cell): string {
  if (typeof key !== 'string') throw new ExcelError('#VALUE!', 'key: a text is needed');
  try {
    edl.defaultSettingsObject().set(key, num(value, 'value'), sd === undefined || sd === '' || sd === null ? 0 : num(sd, 'std_dev'));
  } catch (e) {
    throw toExcelError(e);
  }
  origins.set(key, 'program');
  return `${key} set`;
}

/** Sets a fraction through the core config parser, without decimal conversion. */
function settingsSetFraction(key: Cell, numerator: Cell, denominator: Cell): string {
  if (typeof key !== 'string' || !/^[a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]*)*$/.test(key)) {
    throw new ExcelError('#VALUE!', 'key: a setting name is needed');
  }
  const n = num(numerator, 'numerator');
  const d = num(denominator, 'denominator');
  if (!Number.isInteger(n) || Math.abs(n) > 2 ** 53) {
    throw new ExcelError('#NUM!', 'numerator: an integer of magnitude at most 2^53 is needed');
  }
  if (!Number.isInteger(d) || d < 1 || d > 2 ** 53) {
    throw new ExcelError('#NUM!', 'denominator: an integer from 1 to 2^53 is needed');
  }
  settingsFromYaml(`edl:\n  ${key}: ${n}/${d}\n`, 'program');
  return `${key} set`;
}

/** Validates a copy of the current settings through the core YAML parser. */
function settingsValidate(): boolean {
  try {
    const copy = edl.Settings.fromYaml(edl.defaultSettingsObject().yaml());
    copy.dispose();
    return true;
  } catch (e) {
    throw toExcelError(e);
  }
}

/** The settings as a table: key, value, standard deviation, origin. */
export function settingsDescribe(): (string | number)[][] {
  const text = edl.defaultSettingsObject().yaml();
  const values = new Map<string, string>();
  let section = '';
  for (const line of text.split('\n')) {
    const m = /^(\s+)([a-z0-9_]+)\s*:\s*([^#]*?)\s*(#.*)?$/.exec(line);
    if (!m) continue;
    if (m[1]!.length === 2 && m[3] === '') { section = m[2]!; continue; }
    values.set(m[1]!.length > 2 && section ? `${section}.${m[2]!}` : m[2]!, m[3]!);
  }
  const rows: (string | number)[][] = [['key', 'value', 'std_dev', 'origin']];
  for (const [k, v] of values) {
    if (k.endsWith('_sd') && values.has(k.slice(0, -3))) continue;
    const sd = values.get(`${k}_sd`);
    const f = /^(-?\d+)\/(\d+)$/.exec(v);
    const n = f ? Number(f[1]) / Number(f[2]) : Number(v);
    rows.push([k, v !== '' && Number.isFinite(n) ? n : v, sd === undefined ? 0 : Number(sd), origins.get(k) ?? 'default']);
  }
  return rows;
}

const fixed: Record<string, (...a: Arg[]) => Result> = {
  SETTINGS_DEFAULTS: () => settingsDefaults(),
  SETTINGS_FROM_YAML: (t) => settingsFromYaml(String(t ?? '')),
  SETTINGS_FROM_ENV: (t) => settingsFromEnvText(String(t ?? '')),
  SETTINGS_SET: (k, v, sd) => settingsSet(k as Cell, v as Cell, sd as Cell),
  SETTINGS_SET_FRACTION: (k, n, d) => settingsSetFraction(k as Cell, n as Cell, d as Cell),
  SETTINGS_VALIDATE: () => settingsValidate(),
  SETTINGS_YAML: () => edl.defaultSettingsObject().yaml(),
  SETTINGS_DESCRIBE: () => settingsDescribe(),
};

// --- the table of functions ------------------------------------------------------------------

/** The custom functions by id; each throws an `ExcelError`. */
export const FUNCTIONS: Record<string, (...a: Arg[]) => Result> = {};
for (const s of SPECS) {
  FUNCTIONS[s.id] = (...a) => plain(s, a);
  if (s.u) FUNCTIONS[`${s.id}_U`] = (...a) => uncertain(s, a);
  if (s.propagate) FUNCTIONS[`${s.id}_PROPAGATE`] = (...a) => propagate(s, a);
}
for (const id of FIXED_IDS) FUNCTIONS[id] = fixed[id]!;

declare const CustomFunctions: {
  associate(id: string, f: (...a: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidValue: string; invalidNumber: string };
} | undefined;

/** Registers the functions in Excel. Does nothing outside Excel. */
export function register(): void {
  if (typeof CustomFunctions === 'undefined') return;
  const cf = CustomFunctions;
  for (const [id, f] of Object.entries(FUNCTIONS)) {
    cf.associate(id, ((...a: Arg[]) => {
      try {
        return f(...a);
      } catch (e) {
        const x = toExcelError(e);
        throw new cf.Error(x.code === '#NUM!' ? cf.ErrorCode.invalidNumber : cf.ErrorCode.invalidValue, x.message);
      }
    }) as never);
  }
}

export { init, Settings, EdlError } from '../../wasm/js/index.js';
