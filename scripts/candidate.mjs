// Stage and verify only local candidate files. No registry publication.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const [kind, target, output, fixture] = process.argv.slice(2);
assert.ok(['sdk', 'native'].includes(kind) && target && output && (kind === 'sdk' || fixture),
  'usage: candidate.mjs <sdk|native> <rust-target> <new-output-dir> [public.zip]');
const out = resolve(output);
const run = (cmd, args, cwd = root) => execFileSync(cmd, args, {
  cwd, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024, windowsHide: true,
});
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const meta = JSON.parse(run(process.env.CARGO || 'cargo', ['metadata', '--locked', '--format-version', '1', '--filter-platform', target]));
const pkg = new Map(meta.packages.map(p => [p.id, p]));
const nodes = new Map(meta.resolve.nodes.map(n => [n.id, n]));
const local = new Set(meta.workspace_members);
const entry = meta.packages.find(p => local.has(p.id) && p.name === (kind === 'sdk' ? 'cs2dak-wasm' : 'dak-cli'));
const seen = new Set();
function visit(id) {
  if (seen.has(id)) return;
  seen.add(id);
  for (const dep of nodes.get(id).deps) {
    if (dep.dep_kinds.some(k => k.kind !== 'dev')) visit(dep.pkg);
  }
}
visit(entry.id);
const deps = [...seen].filter(id => !local.has(id)).map(id => pkg.get(id))
  .sort((a, b) => a.name.localeCompare(b.name, 'en') || a.version.localeCompare(b.version, 'en'));
const notices = ['Rust dependency notices for ' + target, 'Exact dependency revisions and checksums: Cargo.lock.', ''];
for (const d of deps) {
  const dir = dirname(d.manifest_path);
  const names = readdirSync(dir).filter(name =>
    /^(?:licenses?|licences?|copying|notice|unlicense)(?:[._-].*)?$/i.test(name)
    && statSync(join(dir, name)).isFile()).sort();
  if (d.license_file && !names.includes(d.license_file)) names.push(d.license_file);
  // The reviewed Git reader stores its own notice and bundled notices at repo root.
  if (d.name === 'cs2df-reader' && d.source?.startsWith('git+https://github.com/Starfie1d1272/cs2-demo-format?')) {
    names.push('../../LICENSE', '../../THIRD-PARTY-LICENSES.txt');
  }
  assert.ok(d.license || names.length, 'unidentified license: ' + d.name);
  notices.push('--- ' + d.name + ' ' + d.version + ' (' + (d.license || 'see text') + ') ---');
  for (const name of names) notices.push(name, readFileSync(join(dir, name), 'utf8').trimEnd());
  if (!names.length) notices.push('No standalone notice in source package: ' + (d.repository || d.source));
  notices.push('');
}
const copy = (from, to = basename(from)) => copyFileSync(resolve(root, from), join(out, to));
mkdirSync(out);
copy('LICENSE');
writeFileSync(join(out, 'THIRD-PARTY-NOTICES.txt'), notices.join('\n'));
if (kind === 'sdk') {
  for (const name of ['package.json', 'README.md', 'index.js', 'index.d.ts', 'stats.d.ts']) copy('sdk/' + name);
  mkdirSync(join(out, 'generated'));
  for (const name of ['cs2dak_wasm.js', 'cs2dak_wasm_bg.wasm']) copy('sdk/generated/' + name, 'generated/' + name);
} else {
  const exe = target.includes('windows') ? 'dak.exe' : 'dak';
  const binary = join(meta.target_directory, target, 'release', exe);
  const bytes = readFileSync(binary);
  copy(binary);
  copy('README.md');
  copy('Cargo.lock');
  const work = mkdtempSync(join(tmpdir(), 'dak-native-consumer-'));
  try {
    const installed = join(work, exe);
    copyFileSync(join(out, exe), installed);
    assert.equal(sha(readFileSync(installed)), sha(bytes));
    run(installed, ['version', '--json'], work);
    const hash = sha(readFileSync(resolve(fixture)));
    assert.equal(hash, 'f08227f253fab13466e6f91c83cda5f7578d7313c7936519d6111b6767ae49be');
    const report = JSON.parse(run(installed, ['inspect', resolve(fixture), '--json'], work));
    assert.equal(report.resultSchema, 'cs2dak-inspect/1');
    assert.equal(report.provenance.archiveSha256, hash);
    const linkage = process.platform === 'darwin' ? run('otool', ['-L', installed]) :
      process.platform === 'linux' ? run('ldd', [installed]) :
        process.env.DAK_DUMPBIN ? run(process.env.DAK_DUMPBIN, ['/DEPENDENTS', installed]).split('\n')
          .map(line => line.trim()).filter(line => /\.dll$/i.test(line)).join('\n') :
          run('objdump', ['-p', installed]).split('\n').filter(line => line.includes('DLL Name:')).join('\n');
    if (process.platform === 'win32') assert.doesNotMatch(linkage, /vcruntime|msvcp\d/i);
    assert.ok(linkage.trim());
    writeFileSync(join(out, 'runtime-libraries.txt'), linkage.replaceAll(installed, exe).replace(/ \(0x[\da-f]+\)/gi, '').trim() + '\n');
    writeFileSync(join(out, 'candidate.json'), JSON.stringify({
      source: process.env.DAK_SOURCE_SHA || run('git', ['rev-parse', 'HEAD']).trim(),
      version: entry.version, rustTarget: target, rustc: run('rustc', ['--version']).trim(),
      executable: exe, bytes: bytes.length, sha256: sha(bytes),
      cargoLockSha256: sha(readFileSync(join(root, 'Cargo.lock'))),
    }, null, 2) + '\n');
    writeFileSync(join(out, 'SHA256SUMS'), readdirSync(out).sort().map(name =>
      sha(readFileSync(join(out, name))) + '  ' + name).join('\n') + '\n');
    console.log('Standalone candidate ran from a temporary directory: ' + target + ', ' + bytes.length + ' bytes');
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}
