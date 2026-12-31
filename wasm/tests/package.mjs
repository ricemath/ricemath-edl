// Given the built package, pack and install it offline outside the checkout, then call load().
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { promisify } from 'node:util';

const root = resolve(import.meta.dirname, '../..');

test('subprocess cancellation stops work when the packaging deadline expires', { timeout: 1000 }, async () => {
  await assert.rejects(async () => run(
    process.execPath, ['-e', 'process.stdout.write("unexpected")'], root, AbortSignal.abort(),
  ), { name: 'AbortError' });
});

test('subprocess deadline cancels a running child', { timeout: 1000 }, async () => {
  await assert.rejects(run(
    process.execPath, ['-e', 'setInterval(() => {}, 1000)'], root, AbortSignal.timeout(50),
  ), { name: 'AbortError' });
});

test('subprocess failure preserves exit status and diagnostics', { timeout: 1000 }, async () => {
  await assert.rejects(run(process.execPath, ['-e', `
    process.stdout.write('stdout diagnostic');
    process.stderr.write('stderr diagnostic');
    process.exitCode = 7;
  `], root), { code: 7, stdout: 'stdout diagnostic', stderr: 'stderr diagnostic' });
});

const execute = promisify(execFile);
async function run(command, args, cwd, signal) {
  // Share the test deadline: synchronous children prevent Node from enforcing it.
  const { stdout } = await execute(command, args, {
    cwd, encoding: 'utf8', signal,
    env: {
      ...process.env,
      npm_config_offline: 'true',
      npm_config_update_notifier: 'false',
      npm_config_audit: 'false',
      npm_config_fund: 'false',
    },
  });
  return stdout;
}

test('installed npm archive includes only declared files and load() matches a recorded result', { timeout: 55000 }, async (context) => {
  const work = mkdtempSync(join(tmpdir(), 'edl-npm-'));
  try {
    const source = join(root, 'wasm/js');
    const pkg = JSON.parse(readFileSync(join(source, 'package.json'), 'utf8'));
    const version = /^version = "([^"]+)"/m.exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))[1];
    assert.equal(pkg.name, '@ricemath/edl');
    assert.equal(pkg.version, version);
    assert.equal(pkg.private, undefined);
    assert.equal(pkg.publishConfig.access, 'public');
    assert.equal(pkg.engines.node, '>=22');
    assert.equal(pkg.repository.url, 'git+https://github.com/ricemath/ricemath-edl.git');
    assert.equal(pkg.repository.directory, 'wasm/js');
    const [packed] = JSON.parse(await run('npm', ['pack', '--offline', '--json', '--cache', join(work, 'cache'), '--pack-destination', work], source, context.signal));
    const archive = join(work, packed.filename);
    // package.json is always included by npm, in addition to the explicit files list.
    const expected = [...pkg.files, 'package.json'].sort();
    assert.deepEqual(packed.files.map(({ path }) => path).sort(), expected);
    const entries = (await run('tar', ['-tzf', archive], work, context.signal)).trim().split('\n');
    assert.deepEqual(entries.map((path) => path.replace(/^package\//, '')).sort(), expected);
    assert.ok(expected.includes('edl.wasm'));
    for (const name of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
      assert.equal(readFileSync(join(source, name), 'utf8'), readFileSync(join(root, name), 'utf8'));
    }
    await run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--ignore-scripts', '--cache', join(work, 'cache'), archive], work, context.signal);
    // Use the oracle-generated reference row, with no copied fixture numbers.
    const row = readFileSync(join(root, 'tests/data/parachute.tsv'), 'utf8')
      .split('\n').find((line) => line.startsWith('descent_rate\t')).split('\t');
    writeFileSync(join(work, 'check.mjs'), `
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, init, parachute } from '@ricemath/edl';
const [inputs, expected] = JSON.parse(process.argv[2]);
const check = () => {
  const actual = parachute.descentRate(...inputs);
  assert.ok(Math.abs(actual - expected) <= Math.abs(expected) * 1e-12);
};
await load();
check();
const url = new URL(import.meta.resolve('@ricemath/edl/edl.wasm'));
const bytes = await readFile(url);
for (const source of [bytes, await WebAssembly.compile(bytes), new Response(bytes), Promise.resolve(new Response(bytes))]) {
  await load(source);
  check();
}
await init(bytes);
check();
// Exercise the browser branch without depending on a browser installation.
const nodeProcess = globalThis.process;
const originalFetch = globalThis.fetch;
try {
  globalThis.process = undefined;
  globalThis.fetch = async (requested) => {
    assert.equal(requested.href, url.href);
    return new Response(bytes);
  };
  await load();
  check();
  globalThis.fetch = async () => new Response(null, { status: 404 });
  await assert.rejects(load(), /HTTP 404/);
} finally {
  globalThis.process = nodeProcess;
  globalThis.fetch = originalFetch;
}
console.log('installed package: load(), bytes, Module, Response, browser fetch and HTTP failure OK');
`);
    const fixture = JSON.stringify([row[1].split(',').map(Number), Number(row[2])]);
    const output = await run(process.execPath, ['check.mjs', fixture], work, context.signal);
    assert.match(output, /installed package:/);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
