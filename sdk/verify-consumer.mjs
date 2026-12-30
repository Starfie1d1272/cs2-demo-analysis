// Actual external consumer: native/WASM result parity and published Toolkit consumption.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { initialize, analyze, analyzeSession, inspect, requiredStreams } from '@cs2dak/analysis';
import { collectRoundStats, collectPerformanceProjection } from '@cs2-toolkit/stats';
import Ajv2020 from 'ajv/dist/2020.js';
const [cli, fixture, schemaPath = new URL('../contracts/analysis-result-v1.schema.json', import.meta.url)] = process.argv.slice(2);
if (!cli || !fixture) throw new Error('usage: node sdk/verify-consumer.mjs <dak> <fixture>');
await initialize(readFileSync(new URL(import.meta.resolve('@cs2dak/analysis/wasm'))));
const bytes = readFileSync(fixture);
const schema=JSON.parse(readFileSync(schemaPath));
const validate=new Ajv2020({strict:true}).compile(schema);
const contract=result=>{if(!validate(result)) throw Error('analysis schema mismatch: '+JSON.stringify(validate.errors));return result;};
const native = (args, expectedExit=0) => {
  const r=spawnSync(cli,args,{encoding:'utf8',maxBuffer:64*1024*1024});
  assert.equal(r.status,expectedExit);
  return JSON.parse(r.stdout);
};
assert.deepEqual(native(['schema']),schema);
assert.equal(requiredStreams('combat').length,4);
assert.equal(requiredStreams('full').length,11);
assert.deepEqual(inspect(bytes),native(['inspect',fixture,'--json']));
assert.deepEqual(contract(analyze(bytes,'combat')),native(['analyze',fixture,'--request','combat','--json']));
const full=contract(analyze(bytes,'full'));
assert.equal(full.status,'ok');
assert.deepEqual(full,native(['analyze',fixture,'--request','full','--json']));
assert.equal(full.streams.filter(x=>x.state==='loaded').length,11);
assert.equal(contract(analyze(new Uint8Array([1,2,3]))).status,'blocked');

const identity={
  mapKey:'observation:map',matchKey:'observation:match',
  teamEntityKeys:{teamA:'observation:teamA',teamB:'observation:teamB'},
  playerEntityKeys:Object.fromEntries(full.facts.combat.players.map(p=>[p.steamId64,'observation:'+p.steamId64])),
};
const tmp=mkdtempSync(join(tmpdir(),'dak-stats-fixture-'));
const session=analyzeSession(bytes,'full');
try {
  assert.deepEqual(session.result,full);
  const identityFile=join(tmp,'identity.json');
  writeFileSync(identityFile,JSON.stringify(identity));
  const projection=session.toStats(identity);
  assert.equal(projection.ok,true);
  assert.deepEqual(projection,native(['stats',fixture,'--identity',identityFile,'--json']));
  const rounds=collectRoundStats(projection.tournament.rounds);
  const performance=collectPerformanceProjection(projection.performance);
  assert.equal(performance.version,1);
  assert.equal(performance.mapKey,identity.mapKey);
  assert.ok(rounds && Object.keys(rounds).length);
  // The visible result can never impersonate the trusted Rust facts.
  session.result.facts.playerRounds[0].damage+=10000;
  assert.deepEqual(session.toStats(identity),projection);
  const rebound=session.toStats({...identity,mapKey:'observation:other-map'});
  assert.equal(rebound.ok,true);
  assert.equal(rebound.performance.mapKey,'observation:other-map');
  const invalidIdentity={...identity,playerEntityKeys:{}};
  const invalid=session.toStats(invalidIdentity);
  writeFileSync(identityFile,JSON.stringify(invalidIdentity));
  assert.deepEqual(native(['stats',fixture,'--identity',identityFile,'--json'],2),invalid);
  assert.equal(invalid.ok,false);
  assert.equal(invalid.issues[0].code,'INVALID_IDENTITY');
} finally {
  session.dispose();
  rmSync(tmp,{recursive:true,force:true});
}
assert.throws(()=>session.toStats(identity),/ANALYSIS_SESSION_DISPOSED/);
const partial=analyzeSession(bytes,'combat');
try {assert.equal(partial.toStats(identity).ok,false);}
finally {partial.dispose();}
console.log('Native / WASM inspect, combat and full reports match; actual Toolkit Stats, trusted rebinding and session disposal pass.');
