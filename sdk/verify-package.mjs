// Test an actual tarball from a new consumer directory, never the source SDK.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFile, mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
const [tarball, cli, fixture, chrome] = process.argv.slice(2).map(resolveArg);
function resolveArg(value) { return resolve(value); }
assert.ok(tarball && cli && fixture && chrome, 'usage: verify-package.mjs <tgz> <dak> <public.zip> <chromium>');
const read = async path => JSON.parse(await readFile(path, 'utf8'));
const source = await read(new URL('./package.json', import.meta.url));
const work = await mkdtemp(join(tmpdir(), 'dak-sdk-consumer-'));
const run = (cmd, args) => execFileSync(cmd, args, { cwd: work, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 });
try {
  await writeFile(join(work, 'package.json'), JSON.stringify({
    name: 'dak-candidate-consumer', private: true, type: 'module',
    dependencies: { [source.name]: 'file:' + tarball }, devDependencies: source.devDependencies,
  }));
  run('npm', ['install', '--ignore-scripts', '--no-audit', '--no-fund']);
  const locked = await read(join(work, 'package-lock.json'));
  const runtime = Object.entries(locked.packages).filter(([name, entry]) => name && !entry.dev).map(([name]) => name).sort();
  assert.deepEqual(runtime, ['node_modules/@cs2-toolkit/stats', 'node_modules/@cs2dak/analysis']);
  const toolkit = locked.packages['node_modules/@cs2-toolkit/stats'];
  assert.equal(toolkit.version, source.dependencies['@cs2-toolkit/stats']);
  const lockfile = await readFile(new URL('./pnpm-lock.yaml', import.meta.url), 'utf8');
  assert.ok(lockfile.includes(toolkit.integrity));
  const installed = join(work, 'node_modules', '@cs2dak', 'analysis');
  const actual = (await readdir(installed, { recursive: true, withFileTypes: true }))
    .filter(entry => entry.isFile()).map(entry => join(entry.parentPath, entry.name).slice(installed.length + 1)).sort();
  assert.deepEqual(actual, [
    'LICENSE', 'README.md', 'THIRD-PARTY-NOTICES.txt', 'generated/cs2dak_wasm.js', 'generated/cs2dak_wasm_bg.wasm',
    'index.d.ts', 'index.js', 'package.json', 'stats.d.ts',
  ].sort());
  const received = await read(join(installed, 'package.json'));
  assert.deepEqual(received.exports, source.exports);
  assert.equal(received.license, 'MIT');
  assert.equal((await read(join(work, 'node_modules', '@cs2-toolkit', 'stats', 'package.json'))).license, 'MIT OR Apache-2.0');
  for (const name of ['verify-consumer.mjs', 'verify-browser.mjs']) await copyFile(new URL(name, import.meta.url), join(work, name));
  for (const name of ['node.ts', 'browser.ts', 'tsconfig.node.json', 'tsconfig.browser.json']) {
    await copyFile(new URL('tests/' + name, import.meta.url), join(work, name));
  }
  const tsc = join(work, 'node_modules', 'typescript', 'bin', 'tsc');
  for (const target of ['node', 'browser']) run(process.execPath, [tsc, '-p', 'tsconfig.' + target + '.json']);
  const schema = new URL('../contracts/analysis-result-v1.schema.json', import.meta.url);
  await copyFile(schema, join(work, 'schema.json'));
  console.log(run(process.execPath, ['verify-consumer.mjs', cli, fixture, 'schema.json']).trim());
  console.log(run(process.execPath, ['verify-browser.mjs', chrome, cli, fixture]).trim());
  console.log(JSON.stringify({ package: received.name, version: received.version, runtime, tarballBytes: (await readFile(tarball)).length }));
} finally {
  await rm(work, { recursive: true, force: true });
}
