// External consumer: actual WebAssembly package, exact same public fixture facts.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { initialize, analyze, inspect } from './index.js';
const [cli, fixture] = process.argv.slice(2);
if (!cli || !fixture) throw new Error('usage: node sdk/verify-consumer.mjs <dak> <fixture>');
await initialize(readFileSync(new URL('./generated/cs2dak_wasm_bg.wasm',import.meta.url)));
const bytes = readFileSync(fixture);
for (const [command,args,actual] of [
  ['inspect',[fixture,'--json'],inspect(bytes)],
  ['analyze',[fixture,'--request','combat','--json'],analyze(bytes,'combat')],
]) {
  const native=spawnSync(cli,[command,...args],{encoding:'utf8',maxBuffer:64*1024*1024});
  assert.equal(native.status,0);
  assert.deepEqual(actual,JSON.parse(native.stdout));
}
assert.equal(analyze(new Uint8Array([1,2,3])).status,'blocked');
assert.equal(analyze(bytes,'full').status,'partial');
console.log('Actual WASM and native CLI inspect / combat results match; invalid and incomplete requests remain explicit.');
