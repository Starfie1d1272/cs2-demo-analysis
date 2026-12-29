// Reproducible local consumer check; no private paths or identities emitted.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
const [cli, ...fixtures] = process.argv.slice(2);
if (!cli || !fixtures.length) throw new Error('usage: node verify-combat.mjs <dak> <fixture> [...]');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
for (const [i,path] of fixtures.entries()) {
  const run = spawnSync(cli,['analyze',path,'--request','combat','--json'],{encoding:'utf8',maxBuffer:64*1024*1024});
  if (run.status !== 0) throw new Error(`fixture ${i+1}: failed (exit ${run.status})`);
  const x=JSON.parse(run.stdout);
  if (x.status!=='partial' || x.issues.some(issue=>issue.severity==='error')) throw new Error(`fixture ${i+1}: untrusted`);
  if (x.provenance.archiveSha256!==sha(readFileSync(path))) throw new Error(`fixture ${i+1}: input hash mismatch`);
  const rows=x.combat.playerRounds, rounds=new Map();
  const totals={k:0,d:0,a:0,tradeKills:0,tradeDeaths:0,kast:0,headshots:0};
  for (const r of rows) {
    const p={id:r.steamId64,k:r.kills,d:r.deaths,a:r.assists,tradeKills:r.tradeKills,tradeDeaths:r.tradedDeaths};
    if (!rounds.has(r.roundSeq)) rounds.set(r.roundSeq,[]);
    rounds.get(r.roundSeq).push(p);
    for (const key of ['k','d','a','tradeKills','tradeDeaths']) totals[key]+=p[key];
    totals.kast+=Number(r.kast);totals.headshots+=r.headshots;
  }
  const projection={schemaVersion:1,rounds:[...rounds].map(([number,players])=>({number,players}))};
  if(x.provenance.archiveSha256==="f08227f253fab13466e6f91c83cda5f7578d7313c7936519d6111b6767ae49be" && sha(JSON.stringify(projection)+"\n")!=="d7a2155caf635dc1c4e2f16f9c2c422b6ee319df0b2bdcc6babcb4e9ddeaf7a4") throw new Error("public fixture canonical projection mismatch");
  console.log(JSON.stringify({fixture:i+1,rows:rows.length,rounds:rounds.size,totals,
    projectionSha256:sha(JSON.stringify(projection)+'\n'),sourceFlagDisagreements:x.issues.filter(v=>v.code==='SOURCE_TRADE_FLAG_MISMATCH').length,
    loaded:x.streams.filter(v=>v.state==='loaded').map(v=>v.key)}));
}
