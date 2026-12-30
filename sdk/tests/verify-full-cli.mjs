// Generate verified native projection artifacts from caller-selected ZIPs;
// only anonymous totals are printed using the official published Stats API.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
const [cli,...fixtures]=process.argv.slice(2);
if(!cli||!fixtures.length) throw Error('usage: verify-full-cli.mjs <dak> <zip>...');
const work=mkdtempSync(join(tmpdir(),'dak-full-verify-'));
try {
  const paths=[];
  for(const [i,fixture] of fixtures.entries()){
    const launch=args=>{
      const r=spawnSync(cli,args,{encoding:'utf8',maxBuffer:64*1024*1024});
      if(r.status!==0) throw Error('fixture '+(i+1)+' failed: '+r.status);
      return JSON.parse(r.stdout);
    };
    const result=launch(['analyze',fixture,'--request','full','--json']);
    if(result.status!=='ok'||result.streams.filter(s=>s.state==='loaded').length!==11) throw Error('fixture '+(i+1)+' untrusted full');
    const identity={
      mapKey:'observation:map:'+i,matchKey:'observation:match:'+i,
      teamEntityKeys:{teamA:'observation:teamA:'+i,teamB:'observation:teamB:'+i},
      playerEntityKeys:Object.fromEntries(result.facts.combat.players.map(p=>[p.steamId64,'observation:'+p.steamId64])),
    };
    const identityPath=join(work,'identity-'+i+'.json');
    writeFileSync(identityPath,JSON.stringify(identity));
    const projection=launch(['stats',fixture,'--identity',identityPath,'--json']);
    if(!projection.ok)throw Error('fixture '+(i+1)+' stats unavailable');
    const output=join(work,'projection-'+i+'.json');
    writeFileSync(output,JSON.stringify(projection));paths.push(output);
  }
  const verifier=fileURLToPath(new URL('./verify-stats.mjs',import.meta.url));
  const check=spawnSync(process.execPath,[verifier,...paths],{encoding:'utf8'});
  if(check.status!==0)throw Error('Toolkit sufficient-fact verification failed');
  process.stdout.write(check.stdout);
} finally {rmSync(work,{recursive:true,force:true});}
