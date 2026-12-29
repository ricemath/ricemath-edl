// Runs the first complete code block of wasm/js/README.md from an empty folder with the packed package.
// Steps: stage the files of wasm/js (plus edl.wasm) in a new folder, `npm pack` them (offline), unpack the
// archive into node_modules/@ricemath/edl of another new folder, run the block there, and compare its output
// with the text block after "Output:" and with wasm/js/example.expected.
// Usage: node wasm/tests/readme_example.mjs <file.wasm>   (from the repository root)
import { spawnSync } from 'node:child_process';
import { copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';

const root = resolve(import.meta.dirname, '..', '..');
const wasmFile = resolve(process.argv[2] ?? '');
assert.ok(existsSync(wasmFile), `missing wasm file: ${wasmFile}`);

function run(cmd, args, options = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', ...options });
  if (r.error) throw new Error(`${cmd} is missing or failed: ${r.error.message}`);
  if (r.status !== 0) throw new Error(`${cmd} ${args.join(' ')} exited ${r.status}\n${r.stderr}`);
  return r.stdout;
}

const pkgSrc = join(root, 'wasm', 'js');
const pkgJson = JSON.parse(readFileSync(join(pkgSrc, 'package.json'), 'utf8'));

// 1. Stage the package: the files of its "files" list, and the wasm file as edl.wasm.
const stage = mkdtempSync(join(tmpdir(), 'edl-stage-'));
for (const f of pkgJson.files) {
  if (f === 'edl.wasm') continue;
  const src = join(pkgSrc, f);
  assert.ok(existsSync(src), `package file missing: wasm/js/${f}`);
  cpSync(src, join(stage, f));
}
copyFileSync(wasmFile, join(stage, 'edl.wasm'));
copyFileSync(join(pkgSrc, 'package.json'), join(stage, 'package.json'));

// 2. Pack it (no network) and find the archive name from npm's JSON output.
const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', stage], { cwd: stage }));
const tgz = join(stage, packed[0].filename);
assert.ok(existsSync(tgz), 'npm pack wrote no archive');

// 3. An empty folder with the archive unpacked into node_modules/@ricemath/edl.
const work = mkdtempSync(join(tmpdir(), 'edl-user-'));
const pkgDir = join(work, 'node_modules', '@ricemath', 'edl');
mkdirSync(pkgDir, { recursive: true });
run('tar', ['-xzf', tgz, '--strip-components=1', '-C', pkgDir]);
assert.ok(existsSync(join(pkgDir, 'edl.wasm')), 'the packed package has no edl.wasm');

// 4. The first complete code block of the README: a js block whose first line is an import.
const readme = readFileSync(join(pkgSrc, 'README.md'), 'utf8');
const blocks = [...readme.matchAll(/```js\n([\s\S]*?)```/g)].map((m) => m[1]);
const example = blocks.find((b) => b.startsWith('import '));
assert.ok(example, 'README has no complete js code block');
writeFileSync(join(work, 'example.mjs'), example);

// 5. Run it and compare the output.
const out = run('node', ['example.mjs'], { cwd: work });
const outputBlock = /Output:\n\n```\n([\s\S]*?)```/.exec(readme);
assert.ok(outputBlock, 'README has no output text block after "Output:"');
assert.equal(out, outputBlock[1], 'output differs from the text block of the README');
assert.equal(out, readFileSync(join(pkgSrc, 'example.expected'), 'utf8'), 'output differs from example.expected');
assert.equal(example, readFileSync(join(pkgSrc, 'example.mjs'), 'utf8'), 'README block differs from example.mjs');
console.log('readme example: OK');
