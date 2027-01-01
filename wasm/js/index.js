// @ricemath/edl: JavaScript and TypeScript interface of the WebAssembly build of ricemath-edl.
// load() reads the bundled module; init(bytes) also accepts a module supplied by the caller.
import { TABLE } from './functions.js';

const KINDS = {
  1: 'nullPointer', 2: 'internal', 3: 'badArgument', 4: 'lengthMismatch', 10: 'outOfRange', 11: 'notFinite',
  12: 'badSetting', 20: 'badStdDev', 21: 'badCorrelation', 22: 'unavailable', 30: 'unknownKey', 31: 'unknownSet',
  32: 'badNumber', 33: 'configOutOfRange', 34: 'negativeStdDev', 35: 'badSyntax', 36: 'tooDeep',
  37: 'duplicateKey', 38: 'duplicateSection', 39: 'notSupported',
};
const WARNINGS = { 1: 'nearLimit', 2: 'outsideCalibration' };
const DETAIL = 40;
const enc = new TextEncoder();
const dec = new TextDecoder();
let X = null;

/** An error of the library: `kind` (text), `code` (the status), the argument name and the reason. */
export class EdlError extends Error {
  constructor(kind, code, argument, reason, line = 0, start = 0, end = 0) {
    super(`${kind}${argument ? ` (${argument})` : ''}: ${reason}`);
    this.name = 'EdlError';
    this.kind = kind;
    this.code = code;
    this.argument = argument;
    this.reason = reason;
    this.line = line;
    this.start = start;
    this.end = end;
  }
}

/** Starts the module. `source` is bytes, a WebAssembly.Module, or a Response (or a promise of one). */
export async function init(source) {
  const s = await source;
  let mod;
  if (s instanceof WebAssembly.Module) mod = s;
  else if (typeof Response !== 'undefined' && s instanceof Response) mod = await WebAssembly.compile(await s.arrayBuffer());
  else mod = await WebAssembly.compile(s);
  X = new WebAssembly.Instance(mod, {}).exports;
}

/** Starts the bundled module, or a module supplied as bytes, a Module, or a Response. */
export async function load(source) {
  if (source === undefined) {
    const url = new URL('./edl.wasm', import.meta.url);
    if (typeof process !== 'undefined' && process.versions?.node) {
      const { readFile } = await import('node:fs/promises');
      source = await readFile(url);
    } else {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`cannot load edl.wasm: HTTP ${response.status}`);
      source = response;
    }
  }
  await init(source);
}

/** The number of memory blocks in use (0 outside a call, plus one for each live Settings). */
export function blocksInUse() { return ready().rm_edl_wasm_blocks_in_use(); }

function ready() {
  if (!X) throw new EdlError('notReady', 0, '', 'call load() or init(bytes) first');
  return X;
}

const view = () => new DataView(ready().memory.buffer);

/** The blocks of one call: all go back at the end, also after an error. */
class Scope {
  constructor() { this.blocks = []; }
  alloc(n) {
    const len = Math.max(n, 1);
    const p = ready().rm_edl_wasm_alloc(len);
    if (p === 0) throw new EdlError('memory', 0, '', 'no memory');
    this.blocks.push([p, len]);
    return p;
  }
  text(s) {
    const b = enc.encode(s);
    const p = this.alloc(b.length);
    new Uint8Array(X.memory.buffer, p, b.length).set(b);
    return [p, b.length];
  }
  free() { for (const [p, n] of this.blocks) X.rm_edl_wasm_free(p, n); this.blocks = []; }
}

function str(p, n) { return n ? dec.decode(new Uint8Array(X.memory.buffer, p, n)) : ''; }

function check(status, detail) {
  if (status === 0) return;
  const v = view();
  throw new EdlError(KINDS[status] ?? 'unknown', status, str(v.getUint32(detail + 4, true), v.getUint32(detail + 8, true)),
    str(v.getUint32(detail + 12, true), v.getUint32(detail + 16, true)), v.getUint32(detail + 20, true),
    v.getUint32(detail + 24, true), v.getUint32(detail + 28, true));
}

/** Runs `f(scope, detail)` and frees the memory. */
function run(f) {
  ready();
  const sc = new Scope();
  try { return f(sc, sc.alloc(DETAIL)); } finally { sc.free(); }
}

const registry = typeof FinalizationRegistry === 'undefined' ? null
  : new FinalizationRegistry(([p, n]) => { if (X) X.rm_edl_wasm_free(p, n); });

/** The settings: constants with a value and a standard deviation each. Call dispose() when done. */
export class Settings {
  constructor() {
    const x = ready();
    this.len = x.rm_edl_settings_size();
    this.ptr = x.rm_edl_wasm_alloc(this.len);
    if (this.ptr === 0) throw new EdlError('memory', 0, '', 'no memory');
    registry?.register(this, [this.ptr, this.len], this);
    try { run((sc, d) => check(x.rm_edl_settings_default(this.ptr, d), d)); } catch (e) { this.dispose(); throw e; }
  }
  /** The number of entries in the static settings metadata. */
  static infoCount() { return ready().rm_edl_settings_info_count(); }
  /** Metadata at a zero-based index: key, unit, citation, locator, text and exact. */
  static info(index) {
    if (!Number.isInteger(index) || index < 0 || index > 0xffffffff) {
      throw new EdlError('badArgument', 3, 'index', 'index must be an unsigned 32-bit integer');
    }
    return run((sc, d) => {
      const o = sc.alloc(44);
      check(ready().rm_edl_settings_info(index, o, d), d);
      const v = view();
      const text = (offset) => str(v.getUint32(o + offset, true), v.getUint32(o + offset + 4, true));
      return { key: text(0), unit: text(8), citation: text(16), locator: text(24), text: text(32), exact: v.getInt32(o + 40, true) !== 0 };
    });
  }
  static fromYaml(text) { const s = new Settings(); try { s.applyYaml(text); } catch (e) { s.dispose(); throw e; } return s; }
  static fromEnvText(text) { const s = new Settings(); try { s.applyEnvText(text); } catch (e) { s.dispose(); throw e; } return s; }
  dispose() { if (this.ptr) { registry?.unregister(this); X.rm_edl_wasm_free(this.ptr, this.len); this.ptr = 0; } }
  live() { if (!this.ptr) throw new EdlError('badArgument', 3, 'settings', 'the settings were disposed'); return this.ptr; }
  applyText(fn, text) {
    return run((sc, d) => {
      const [tp, tl] = sc.text(text), n = sc.alloc(8);
      check(ready()[fn](this.live(), tp, tl, n, d), d);
      return view().getUint32(n, true);
    });
  }
  /** Applies the text of a .yml file; gives the number of lines applied. */
  applyYaml(text) { return this.applyText('rm_edl_settings_apply_yaml', text); }
  /** Applies the text of a .env file; gives the number of lines applied. */
  applyEnvText(text) { return this.applyText('rm_edl_settings_apply_env_text', text); }
  /** Reads a number: `{value, stdDev}`. The key `name_sd` gives the standard deviation of `name`. */
  get(key) {
    return run((sc, d) => {
      const [kp, kl] = sc.text(key), o = sc.alloc(16);
      check(ready().rm_edl_settings_get(this.live(), kp, kl, o, d), d);
      const v = view();
      return { value: v.getFloat64(o, true), stdDev: v.getFloat64(o + 8, true) };
    });
  }
  /** Sets a number with its standard deviation (default 0). */
  set(key, value, stdDev = 0) {
    run((sc, d) => { const [kp, kl] = sc.text(key); check(ready().rm_edl_settings_set(this.live(), kp, kl, value, stdDev, d), d); });
    return this;
  }
  /** Sets an exact fraction using BigInt integers, each at most 2^53 in magnitude. */
  setFraction(key, numerator, denominator) {
    // Validate before the wasm i64 conversion, which otherwise wraps oversized BigInts.
    const limit = 2n ** 53n;
    if (typeof numerator !== 'bigint' || typeof denominator !== 'bigint'
      || numerator < -limit || numerator > limit || denominator < 1n || denominator > limit) {
      throw new EdlError('badNumber', 32, key, 'fraction needs BigInt integers within the exact range and a positive denominator');
    }
    run((sc, d) => {
      const [kp, kl] = sc.text(key);
      check(ready().rm_edl_settings_set_fraction(this.live(), kp, kl, numerator, denominator, d), d);
    });
    return this;
  }
  /** Checks that every setting is finite and in its range. */
  validate() {
    run((sc, d) => check(ready().rm_edl_settings_validate(this.live(), d), d));
    return this;
  }
  /** Selects a named set for a set field. */
  setNamed(key, setKey) {
    run((sc, d) => {
      const [kp, kl] = sc.text(key), [sp, sl] = sc.text(setKey);
      check(ready().rm_edl_settings_set_named(this.live(), kp, kl, sp, sl, d), d);
    });
    return this;
  }
  /** The settings as config text. */
  yaml() {
    return run((sc, d) => {
      const n = sc.alloc(8);
      let cap = 4096;
      for (;;) {
        const b = sc.alloc(cap);
        check(ready().rm_edl_settings_yaml(this.live(), b, cap, n, d), d);
        const need = view().getUint32(n, true);
        if (need <= cap) return str(b, need);
        cap = need;
      }
    });
  }
  /** The fingerprint (FNV-1a, 64 bit) as a BigInt. */
  fingerprint() {
    return run((sc, d) => {
      const o = sc.alloc(8);
      check(ready().rm_edl_settings_fingerprint(this.live(), o, d), d);
      return view().getBigUint64(o, true);
    });
  }
}

const isNum = (a) => typeof a === 'object' && a !== null && 'value' in a;

function call(spec, args) {
  let vals, extra;
  const first = args[0];
  if (args.length === 1 && typeof first === 'object' && first !== null && !isNum(first) && !(first instanceof Settings)) {
    vals = spec.args.map((a) => {
      if (!(a in first)) throw new EdlError('badArgument', 3, a, 'missing');
      return first[a];
    });
    extra = { set: first.set, settings: first.settings };
    for (const k of Object.keys(first)) {
      if (k !== 'set' && k !== 'settings' && !spec.args.includes(k)) throw new EdlError('badArgument', 3, k, 'unknown argument');
    }
  } else {
    if (args.length < spec.args.length || args.length > spec.args.length + 1) {
      throw new EdlError('badArgument', 3, '', `expected ${spec.args.length} arguments`);
    }
    vals = args.slice(0, spec.args.length);
    const e = args[spec.args.length];
    extra = typeof e === 'string' ? { set: e } : e instanceof Settings ? { settings: e } : e ?? {};
  }
  const uncertain = vals.some(isNum);
  const useU = spec.u && (uncertain || !spec.base && !spec.with);
  if (uncertain && !spec.u) throw new EdlError('badArgument', 3, '', 'this function has no form with uncertainty');
  const withExtra = extra.settings !== undefined || (extra.set !== undefined && spec.with && spec.wlead?.startsWith('key'));
  const c = useU ? spec.u : withExtra && spec.with ? spec.with : spec.base;
  const lead = useU ? spec.ulead : c === spec.with ? spec.wlead : spec.blead;
  return run((sc, d) => {
    const x = ready();
    const pre = [], post = [];
    if (lead === 'settings') pre.push(extra.settings ? extra.settings.live() : defaultSettings(sc, d));
    else if (lead?.startsWith('key')) {
      if (extra.set === undefined) throw new EdlError('badArgument', 3, 'set', 'a set key is needed');
      (lead === 'key-first' ? pre : post).push(...sc.text(extra.set));
    }
    let outp;
    if (useU) {
      const inp = sc.alloc(16 * vals.length);
      const v = view();
      vals.forEach((a, i) => {
        v.setFloat64(inp + 16 * i, isNum(a) ? a.value : a, true);
        v.setFloat64(inp + 16 * i + 8, isNum(a) ? a.stdDev ?? 0 : 0, true);
      });
      outp = sc.alloc(32);
      check(x[c](...pre, inp, outp, d), d);
      const r = view();
      const wk = r.getInt32(outp + 16, true);
      const res = { value: r.getFloat64(outp, true), stdDev: r.getFloat64(outp + 8, true),
        warning: wk ? { kind: WARNINGS[wk] ?? 'unknown', input: str(r.getUint32(outp + 20, true), r.getUint32(outp + 24, true)) } : null };
      return uncertain ? res : res.value;
    }
    outp = sc.alloc(8);
    check(x[c](...pre, ...vals, ...post, outp, d), d);
    return spec.out === 'bool' ? view().getInt32(outp, true) !== 0 : view().getFloat64(outp, true);
  });
}

/** Calls a `_propagate` function of the C interface by its name. `lead` is `'settings'` when the call takes settings first.
 * Gives value, stdDev, warning and the gradient. `correlation` is a flat row-by-row array or null. */
export function propagate(cname, values, stdDevs, correlation = null, extra = {}, lead = null) {
  const n = values.length;
  if (stdDevs.length !== n) throw new EdlError('lengthMismatch', 4, 'std_devs', 'one standard deviation for each input');
  if (correlation && correlation.length !== n * n) throw new EdlError('badCorrelation', 21, 'correlation', `${n * n} numbers are needed`);
  return run((sc, d) => {
    const put = (arr) => { const p = sc.alloc(8 * arr.length); arr.forEach((a, i) => view().setFloat64(p + 8 * i, a, true)); return p; };
    const pre = [];
    if (lead === 'settings') pre.push(extra.settings ? extra.settings.live() : defaultSettings(sc, d));
    else if (lead?.startsWith('key')) {
      if (extra.set === undefined) throw new EdlError('badArgument', 3, 'set', 'a set key is needed');
      pre.push(...sc.text(extra.set));
    }
    const vp = put(values), sp = put(stdDevs), cp = correlation ? put(correlation) : 0;
    const out = sc.alloc(32), gp = sc.alloc(8 * n);
    check(ready()[cname](...pre, vp, sp, cp, out, gp, d), d);
    const r = view();
    const wk = r.getInt32(out + 16, true);
    return { value: r.getFloat64(out, true), stdDev: r.getFloat64(out + 8, true),
      warning: wk ? { kind: WARNINGS[wk] ?? 'unknown', input: str(r.getUint32(out + 20, true), r.getUint32(out + 24, true)) } : null,
      gradient: Array.from({ length: n }, (_, i) => r.getFloat64(gp + 8 * i, true)) };
  });
}

let shared = null;
function defaultSettings(sc, d) {
  if (!shared || !shared.ptr) shared = new Settings();
  return shared.live();
}

function build(mod) {
  const api = {};
  for (const [name, spec] of Object.entries(TABLE[mod])) api[name] = (...args) => call(spec, args);
  return api;
}

export const entry = build('entry');
export const heating = build('heating');
export const plasma = build('plasma');
export const parachute = build('parachute');

/** The settings used when a call gives none. */
export function defaultSettingsObject() { defaultSettings(null, 0); return shared; }
/** Replaces the settings used when a call gives none; `null` goes back to the built-in defaults. */
export function setDefaultSettings(s) { if (shared && shared.ptr && shared !== s) shared.dispose(); shared = s; }
