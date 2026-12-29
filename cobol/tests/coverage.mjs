// Coverage test: each function of capi/include/ricemath_edl.h is called by `CALL "name"` in cobol/.
// Usage: node cobol/tests/coverage.mjs   (run from the repository root)
import { readFileSync, readdirSync } from 'node:fs';
import assert from 'node:assert/strict';

const header = readFileSync('capi/include/ricemath_edl.h', 'utf8');
const names = [...header.matchAll(/^(?:int32_t|size_t) (rm_edl_\w+)\(/gm)].map((m) => m[1]);
assert.ok(names.length > 0, 'no function found in the header');

const sources = ['cobol/tests', 'cobol/generated'].flatMap((d) =>
  readdirSync(d).filter((f) => f.endsWith('.cob')).map((f) => readFileSync(`${d}/${f}`, 'utf8')));
const called = new Set();
for (const text of sources) {
  for (const m of text.matchAll(/^\s*(?:\S.*\s)?CALL "(rm_edl_\w+)"/gm)) called.add(m[1]);
}
const missing = names.filter((n) => !called.has(n));
assert.deepEqual(missing, [], `functions of the header with no COBOL call: ${missing.join(', ')}`);
// Each function that has a _u or _propagate form in the header has it in the replay forms.
const forms = readFileSync('cobol/generated/forms.cpy', 'utf8');
const uncertain = names.filter((n) => /_(u|propagate)$/.test(n));
assert.ok(uncertain.length > 0, 'no uncertain form found in the header');
for (const n of uncertain) {
  assert.ok(forms.includes(`CALL "${n}"`), `uncertain form not replayed: ${n}`);
}
console.log(`coverage: ${names.length} functions of the header are called, ${uncertain.length} uncertain forms`);
