// Public fixture only: external browser consumer using official generated ESM.
import { createServer } from 'node:http';
import { readFile, mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
const [chrome, cli, fixture] = process.argv.slice(2);
if (!chrome || !cli || !fixture) throw new Error('usage: node sdk/verify-browser.mjs <chromium> <dak> <public-fixture>');
const bytes = await readFile(fixture);
const sourceSha = createHash('sha256').update(bytes).digest('hex');
assert.equal(sourceSha,'f08227f253fab13466e6f91c83cda5f7578d7313c7936519d6111b6767ae49be','only the public exact fixture is allowed');
const native=spawnSync(cli,['analyze',fixture,'--request','combat','--json'],{encoding:'utf8',maxBuffer:64*1024*1024});
assert.equal(native.status,0);
const expected=createHash('sha256').update(JSON.stringify(JSON.parse(native.stdout))).digest('hex');
const files=new Map([
  ['/index.js',['text/javascript','./index.js']],
  ['/generated/cs2dak_wasm.js',['text/javascript','./generated/cs2dak_wasm.js']],
  ['/generated/cs2dak_wasm_bg.wasm',['application/wasm','./generated/cs2dak_wasm_bg.wasm']],
]);
const html=`<!doctype html><pre id="result">pending</pre><script type="module">
import {initialize,analyze} from '/index.js';
try {
await initialize();const bytes=new Uint8Array(await (await fetch('/fixture.zip')).arrayBuffer());
const result=analyze(bytes,'combat');
const hash=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(JSON.stringify(result)));
document.querySelector('#result').textContent=Array.from(new Uint8Array(hash),b=>b.toString(16).padStart(2,'0')).join('');
} catch {document.querySelector('#result').textContent='failed'}
</script>`;
const server=createServer(async(req,res)=>{
  try {
    if(req.url==='/'){res.setHeader('content-type','text/html');res.end(html);return}
    if(req.url==='/fixture.zip'){res.setHeader('content-type','application/zip');res.end(bytes);return}
    const file=files.get(req.url);
    if(file){res.setHeader('content-type',file[0]);res.end(await readFile(new URL(file[1],import.meta.url)));return}
    res.writeHead(404).end();
  } catch {res.writeHead(500).end()}
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve)});
const profile=await mkdtemp(join(tmpdir(),'dak-public-browser-'));
try {
  const args=['--headless=new','--disable-gpu','--disable-background-networking','--no-first-run','--no-default-browser-check','--dump-dom','--virtual-time-budget=10000','--user-data-dir='+profile,'http://127.0.0.1:'+server.address().port+'/'];
  const child=spawn(chrome,args,{stdio:['ignore','pipe','ignore']});
  let out='';
  child.stdout.on('data',b=>out+=b);
  const timer=setTimeout(()=>child.kill(),30000);
  const status=await new Promise((resolve,reject)=>{child.once('error',reject);child.once('exit',resolve)});
  clearTimeout(timer);
  assert.equal(status,0);
  assert.ok(out.includes('<pre id="result">'+expected+'</pre>'),'real browser was not equal to native result');
  console.log('Actual Chromium WASM result SHA-256 matches native CLI for public fixture.');
} finally {
  server.close();
  await rm(profile,{recursive:true,force:true,maxRetries:8,retryDelay:250});
}
