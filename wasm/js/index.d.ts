import type { Api } from './functions.js';

/** A number, or a number with its standard deviation. */
export type Num = number | { value: number; stdDev?: number };
/** An uncertain result. */
export interface Uncertain {
  value: number;
  stdDev: number;
  warning: { kind: 'nearLimit' | 'outsideCalibration' | 'unknown'; input: string } | null;
}
/** Optional keys of the named form: a set key, or the settings of the caller. */
export interface Extra { set?: string; settings?: Settings }

export function init(source: BufferSource | WebAssembly.Module | Response | Promise<Response>): Promise<void>;

/** Loads the bundled module when source is omitted. */
export function load(source?: BufferSource | WebAssembly.Module | Response | Promise<Response>): Promise<void>;

export function blocksInUse(): number;

export class EdlError extends Error {
  readonly kind: string;
  readonly code: number;
  readonly argument: string;
  readonly reason: string;
  readonly line: number;
  readonly start: number;
  readonly end: number;
  constructor(kind: string, code: number, argument: string, reason: string, line?: number, start?: number, end?: number);
}

/** Static metadata for a numeric setting or named set. */
export interface SettingInfo {
  key: string;
  unit: string;
  citation: string;
  locator: string;
  text: string;
  exact: boolean;
}

export class Settings {
  constructor();
  static infoCount(): number;
  static info(index: number): SettingInfo;
  static fromYaml(text: string): Settings;
  static fromEnvText(text: string): Settings;
  applyYaml(text: string): number;
  applyEnvText(text: string): number;
  get(key: string): { value: number; stdDev: number };
  set(key: string, value: number, stdDev?: number): this;
  setFraction(key: string, numerator: bigint, denominator: bigint): this;
  validate(): this;
  setNamed(key: string, setKey: string): this;
  yaml(): string;
  fingerprint(): bigint;
  dispose(): void;
}

export const entry: Api['entry'];
export const heating: Api['heating'];
export const plasma: Api['plasma'];
export const parachute: Api['parachute'];

export interface Propagated { value: number; stdDev: number; warning: Uncertain['warning']; gradient: number[] }
/** Calls a `_propagate` function of the C interface by its name. */
export function propagate(cname: string, values: number[], stdDevs: number[], correlation?: number[] | null, extra?: Extra, lead?: string | null): Propagated;
/** The settings used when a call gives none. */
export function defaultSettingsObject(): Settings;
/** Replaces the settings used when a call gives none; null goes back to the built-in defaults. */
export function setDefaultSettings(s: Settings | null): void;
