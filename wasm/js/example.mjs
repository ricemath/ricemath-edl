import { readFileSync } from 'node:fs';
import { init, Settings, parachute } from '@ricemath/edl';

await init(readFileSync(new URL(import.meta.resolve('@ricemath/edl/edl.wasm'))));
const rate = parachute.descentRate({ mass: 100, gravity: 9.80665, density: 1.225, dragArea: 40 });
console.log(`descent rate ${rate.toFixed(4)} m/s`);
const u = parachute.descentRate({ mass: { value: 100, stdDev: 1 }, gravity: 9.80665, density: 1.225, dragArea: 40 });
console.log(`with uncertainty ${u.value.toFixed(4)} +- ${u.stdDev.toFixed(4)} m/s`);
const s = new Settings().set('standard_gravity', 9.81, 0.01);
console.log(`standard_gravity ${JSON.stringify(s.get('standard_gravity'))}`);
try {
  parachute.descentRate(-1, 9.80665, 1.225, 40);
} catch (e) {
  console.log(`error ${e.kind}: ${e.argument}`);
}
s.dispose();
