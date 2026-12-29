import { readFileSync } from 'node:fs';
import { init, FUNCTIONS, ExcelError } from './src/index.ts';

await init(readFileSync(process.argv[2]!));
const f = FUNCTIONS;
console.log(`descent rate ${(f['PARACHUTE_DESCENT_RATE']!(100, 9.80665, 1.225, 40) as number).toFixed(4)} m/s`);
const row = f['PARACHUTE_DESCENT_RATE_U']!(100, 9.80665, 1.225, 40, 1, 0, 0, 0) as number[][];
console.log(`with uncertainty ${row[0]![0]!.toFixed(4)} +- ${row[0]![1]!.toFixed(4)} m/s`);
try {
  f['PARACHUTE_DESCENT_RATE']!(-1, 9.80665, 1.225, 40);
} catch (e) {
  if (e instanceof ExcelError) console.log(`error ${e.code}: ${e.message}`);
}
