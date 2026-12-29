// Public fixture only: actual browser consumer of the same WASM and published Toolkit.
import { createServer } from 'node:http';
import { readFile, writeFile, mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { collectRoundStats, collectPerformanceProjection } from '@cs2-toolkit/stats';
const [chrome, cli, fixture] = process.argv.slice(2);
if (!chrome || !cli || !fixture) throw new Error('usage: node sdk/verify-browser.mjs <chromium> <dak> <public-fixture>');
const bytes = await readFile(fixture);
const sourceSha = createHash('sha256').update(bytes).digest('hex');
assert.equal(sourceSha,'f08227f253fab13466e6f91c83cda5f7578d7313c7936519d6111b6767ae49be','only the public exact fixture is allowed');
const native=args=>{
  const r=spawnSync(cli,args,{encoding:'utf8',maxBuffer:64*1024*1024});
  assert.equal(r.status,0);
  return JSON.parse(r.stdout);
};
const full=native(['analyze',fixture,'--request','full','--json']);
assert.equal(full.status,'ok');
const identity={
  mapKey:'observation:map',matchKey:'observation:match',
  teamEntityKeys:{teamA:'observation:teamA',teamB:'observation:teamB'},
  playerEntityKeys:Object.fromEntries(full.facts.combat.players.map(p=>[p.steamId64,'observation:'+p.steamId64])),
};
const work=await mkdtemp(join(tmpdir(),'dak-public-browser-'));
const identityFile=join(work,'identity.json');
await writeFile(identityFile,JSON.stringify(identity));
const projection=native(['stats',fixture,'--identity',identityFile,'--json']);
assert.equal(projection.ok,true);
const expected=createHash('sha256').update(JSON.stringify({
  full, projection, rounds:collectRoundStats(projection.tournament.rounds),
  performance:collectPerformanceProjection(projection.performance),
})).digest('hex');
const files=new Map([
  ['/index.js',['text/javascript',new URL('./index.js',import.meta.url)]],
  ['/generated/cs2dak_wasm.js',['text/javascript',new URL('./generated/cs2dak_wasm.js',import.meta.url)]],
  ['/generated/cs2dak_wasm_bg.wasm',['application/wasm',new URL('./generated/cs2dak_wasm_bg.wasm',import.meta.url)]],
]);
const publishedToolkit=import.meta.resolve('@cs2-toolkit/stats');
for (const file of ['index.js','aggregate-map.js','performance.js','projection.js','quantity-descriptors.js','ratio.js','types.js']) {
  files.set('/toolkit-stats/'+file,['text/javascript',new URL(file,publishedToolkit)]);
}
const html=`<!doctype html><pre id="result">pending</pre><script type="module">
import {initialize,analyzeSession} from '/index.js';
import {collectRoundStats,collectPerformanceProjection} from '/toolkit-stats/index.js';
try {
await initialize();const bytes=new Uint8Array(await (await fetch('/fixture.zip')).arrayBuffer());
const session=analyzeSession(bytes,'full');
const full=session.result, projection=session.toStats(${JSON.stringify(identity)});
session.dispose();
const result={full,projection,rounds:collectRoundStats(projection.tournament.rounds),performance:collectPerformanceProjection(projection.performance)};
const hash=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(JSON.stringify(result)));
document.querySelector('#result').textContent=Array.from(new Uint8Array(hash),b=>b.toString(16).padStart(2,'0')).join('');
} catch {document.querySelector('#result').textContent='failed'}
</script>`;
const server=createServer(async(req,res)=>{
  try {
    if(req.url==='/'){res.setHeader('content-type','text/html');res.end(html);return}
    if(req.url==='/fixture.zip'){res.setHeader('content-type','application/zip');res.end(bytes);return}
    const file=files.get(req.url);
    if(file){res.setHeader('content-type',file[0]);res.end(await readFile(file[1]));return}
    res.writeHead(404).end();
  } catch {res.writeHead(500).end()}
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve)});
try {
  const args=['--headless=new','--disable-gpu','--disable-background-networking','--no-first-run','--no-default-browser-check','--dump-dom','--virtual-time-budget=15000','--user-data-dir='+join(work,'profile'),'http://127.0.0.1:'+server.address().port+'/'];
  const child=spawn(chrome,args,{stdio:['ignore','pipe','ignore']});
  let out='';
  child.stdout.on('data',b=>out+=b);
  const timer=setTimeout(()=>child.kill(),30000);
  const status=await new Promise((resolve,reject)=>{child.once('error',reject);child.once('exit',resolve)});
  clearTimeout(timer);
  assert.equal(status,0);
  assert.ok(out.includes('<pre id="result">'+expected+'</pre>'),'real browser was not equal to native full result and published Toolkit projection');
  console.log('Actual Chromium full WASM + Toolkit projection SHA-256 matches native CLI + Node for public fixture.');
} finally {
  server.close();
  await rm(work,{recursive:true,force:true,maxRetries:8,retryDelay:250});
}
