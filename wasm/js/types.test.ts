// Checked by tsc in strict mode (no run).
import { Settings, EdlError, init, load, entry, parachute, plasma, type Uncertain } from './index.js';

const rate: number = parachute.descentRate({ mass: 100, gravity: 9.8, density: 1.2, dragArea: 20 });
const rate2: number = parachute.descentRate(100, 9.8, 1.2, 20);
const u: Uncertain = parachute.descentRate({ mass: { value: 100, stdDev: 1 }, gravity: 9.8, density: 1.2, dragArea: 20 });
const s = new Settings().set('standard_gravity', 9.80665, 0).setNamed('x', 'y');
const fp: bigint = s.yaml().length > 0 ? s.fingerprint() : 0n;
const b: boolean = plasma.isBlackedOut(1e18, 1e9, s);
const e = entry.ballisticCoefficient(1, 2, 3);
try { init(new Uint8Array()); } catch (err) { if (err instanceof EdlError) console.log(err.kind, err.argument, err.reason); }
export { rate, rate2, u, fp, b, e };

const loading: Promise<void> = load();
const bytesLoading: Promise<void> = load(new Uint8Array());
export { loading, bytesLoading };

const metadataCount: number = Settings.infoCount();
const metadata: import('./index.js').SettingInfo = Settings.info(0);
const metadataExact: boolean = metadata.exact;
const validated: Settings = s.setFraction('standard_gravity', 1n, 3n).validate();
// @ts-expect-error Fractions use BigInt integers at the WebAssembly i64 boundary.
s.setFraction('standard_gravity', 1, 3);
export { metadataCount, metadata, metadataExact, validated };
