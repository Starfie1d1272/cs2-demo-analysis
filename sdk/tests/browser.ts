import { initialize, analyze, analyzeSession, inspect, type AnalysisResult } from '@cs2dak/analysis';
import { collectRoundStats, collectPerformanceProjection } from '@cs2-toolkit/stats';

async function consume(file: File): Promise<AnalysisResult> {
  await initialize();
  await initialize(new URL('core.wasm', location.href));
  await initialize('core.wasm');
  const wasm = await (await fetch('core.wasm')).arrayBuffer();
  await initialize(wasm);
  await initialize(new Uint8Array(wasm));
  const bytes = new Uint8Array(await file.arrayBuffer());
  const observation = inspect(bytes).streams[0].state;
  void observation;
  const session=analyzeSession(bytes);
  try {
    if(session.result.status==='ok') {
      const stats=session.toStats({
        mapKey:'map',matchKey:'match',teamEntityKeys:{teamA:'a',teamB:'b'},
        playerEntityKeys:Object.fromEntries(session.result.facts.combat.players.map(p=>[p.steamId64,p.steamId64])),
      });
      if(stats.ok) {
        collectRoundStats(stats.tournament.rounds);
        collectPerformanceProjection(stats.performance);
      }
    }
  } finally {session.dispose();}
  return analyze(bytes, 'combat');
}

void consume;
