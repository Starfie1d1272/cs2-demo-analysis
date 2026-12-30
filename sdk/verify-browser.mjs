// Real module Worker using the installed SDK and public fixture only.
import { createServer } from 'node:http';
import { readFile, writeFile, mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawn, execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { collectRoundStats, collectPerformanceProjection } from '@cs2-toolkit/stats';
const [chrome, cli, fixture] = process.argv.slice(2);
if (!chrome || !cli || !fixture) throw new Error('usage: verify-browser.mjs <chromium> <dak> <public-fixture>');
const bytes = await readFile(fixture);
const hash = data => createHash('sha256').update(data).digest('hex');
assert.equal(hash(bytes), 'f08227f253fab13466e6f91c83cda5f7578d7313c7936519d6111b6767ae49be');
const native = args => JSON.parse(execFileSync(cli, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }));
const full = native(['analyze', fixture, '--request', 'full', '--json']);
assert.equal(full.status, 'ok');
const identity = {
  mapKey: 'observation:map', matchKey: 'observation:match',
  teamEntityKeys: { teamA: 'observation:teamA', teamB: 'observation:teamB' },
  playerEntityKeys: Object.fromEntries(full.facts.combat.players.map(p => [p.steamId64, 'observation:' + p.steamId64])),
};
const work = await mkdtemp(join(tmpdir(), 'dak-public-worker-'));
const identityFile = join(work, 'identity.json');
await writeFile(identityFile, JSON.stringify(identity));
const projection = native(['stats', fixture, '--identity', identityFile, '--json']);
assert.equal(projection.ok, true);
const expected = hash(JSON.stringify({
  full, projection, rounds: collectRoundStats(projection.tournament.rounds),
  performance: collectPerformanceProjection(projection.performance),
}));
const installed = import.meta.resolve('@cs2dak/analysis');
const files = new Map([
  ['/index.js', ['text/javascript', new URL(installed)]],
  ['/generated/cs2dak_wasm.js', ['text/javascript', new URL('generated/cs2dak_wasm.js', installed)]],
  ['/generated/cs2dak_wasm_bg.wasm', ['application/wasm', new URL(import.meta.resolve('@cs2dak/analysis/wasm'))]],
]);
const toolkit = import.meta.resolve('@cs2-toolkit/stats');
for (const file of ['index.js','aggregate-map.js','performance.js','projection.js','quantity-descriptors.js','ratio.js','types.js']) {
  files.set('/toolkit-stats/'+file, ['text/javascript', new URL(file, toolkit)]);
}
const html = [
  '<!doctype html><script type="module">',
  'const worker=new Worker("/worker.js",{type:"module"});',
  'worker.onmessage=e=>fetch("/result/"+e.data,{method:"POST"});',
  'worker.onerror=()=>fetch("/result/error",{method:"POST"});',
  '</script>',
].join('\n');
const worker = [
  'import {initialize,analyzeSession} from "/index.js";',
  'import {collectRoundStats,collectPerformanceProjection} from "/toolkit-stats/index.js";',
  'if (!(self instanceof DedicatedWorkerGlobalScope)) throw Error("not a Worker");',
  'await initialize();',
  'const input=new Uint8Array(await (await fetch("/fixture.zip")).arrayBuffer());',
  'const session=analyzeSession(input,"full");',
  'try {',
  '  const full=session.result, projection=session.toStats(' + JSON.stringify(identity) + ');',
  '  const result={full,projection,rounds:collectRoundStats(projection.tournament.rounds),performance:collectPerformanceProjection(projection.performance)};',
  '  const digest=await crypto.subtle.digest("SHA-256",new TextEncoder().encode(JSON.stringify(result)));',
  '  self.postMessage(Array.from(new Uint8Array(digest),b=>b.toString(16).padStart(2,"0")).join(""));',
  '} finally {session.dispose()}',
].join('\n');
let report;
const received = new Promise(resolve => { report = resolve; });
const send = (res, type, data) => { res.setHeader('content-type', type); res.end(data); };
const server = createServer(async (req, res) => {
  try {
    if (req.method === 'POST' && req.url.startsWith('/result/')) {
      res.writeHead(204).end();
      report(req.url.slice('/result/'.length));
      return;
    }
    if (req.url === '/') return send(res, 'text/html', html);
    if (req.url === '/worker.js') return send(res, 'text/javascript', worker);
    if (req.url === '/fixture.zip') return send(res, 'application/zip', bytes);
    const file = files.get(req.url);
    if (file) return send(res, file[0], await readFile(file[1]));
    res.writeHead(404).end();
  } catch { res.writeHead(500).end(); }
});
let child, timeout;
try {
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', resolve); });
  child = spawn(chrome, [
    '--headless=new', '--disable-gpu', '--disable-background-networking', '--no-first-run',
    '--no-default-browser-check', '--user-data-dir=' + join(work, 'profile'), 'http://127.0.0.1:' + server.address().port + '/',
  ], { stdio: ['ignore', 'ignore', 'ignore'] });
  const result = await Promise.race([
    received,
    new Promise((_, reject) => {
      child.once('error', reject);
      child.once('exit', code => reject(new Error('Chromium exited before Worker result: ' + code)));
      timeout = setTimeout(() => reject(new Error('No Chromium Worker result in 30 seconds')), 30000);
    }),
  ]);
  assert.equal(result, expected, 'Chromium Worker + packaged WASM + published Toolkit must match native');
  console.log('Actual Chromium module Worker: installed WASM + Toolkit outputs match native CLI.');
} finally {
  clearTimeout(timeout);
  if (child?.pid && child.exitCode === null && child.signalCode === null) {
    const exited = new Promise(resolve => child.once('exit', resolve));
    child.kill();
    await exited;
  }
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
  await rm(work, { recursive: true, force: true, maxRetries: 8, retryDelay: 100 });
}
