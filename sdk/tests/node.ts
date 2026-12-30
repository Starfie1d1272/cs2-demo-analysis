import { readFile } from 'node:fs/promises';
import { initialize, analyze, analyzeSession, inspect, requiredStreams, type AnalysisResult, type StatsIdentity } from '@cs2dak/analysis';
import { collectRoundStats, collectPerformanceProjection } from '@cs2-toolkit/stats';

async function consume(): Promise<AnalysisResult> {
  const wasm = await readFile('cs2dak_wasm_bg.wasm');
  await initialize(wasm);
  await initialize(wasm.buffer);
  await initialize(new URL('https://example.invalid/core.wasm'));
  const source = await readFile('map.zip');
  const inspection = inspect(source);
  const schema: 'cs2dak-inspect/1' = inspection.resultSchema;
  const exportedAt: string | null | undefined = inspection.provenance?.exportedAt;
  void schema;
  void exportedAt;
  requiredStreams('full');
  const result = analyze(source);
  if (result.status === 'partial') {
    const id: string = result.combat.players[0].steamId64;
    void id;
  }
  const session=analyzeSession(source,'full');
  try {
    if(session.result.status==='ok') {
      const source = session.result.provenance;
      const reason: string | null = session.result.facts.combat.rounds[0].endReason;
      const exporterName: string | null | undefined = source?.exporterName;
      const parserName: string | null | undefined = source?.parserName;
      void reason; void exporterName; void parserName;
      const identity:StatsIdentity={
        mapKey:'map',matchKey:'match',teamEntityKeys:{teamA:'a',teamB:'b'},
        playerEntityKeys:Object.fromEntries(session.result.facts.combat.players.map(p=>[p.steamId64,p.steamId64])),
      };
      const stats=session.toStats(identity);
      if(stats.ok) {
        collectRoundStats(stats.tournament.rounds);
        collectPerformanceProjection(stats.performance);
      }
    }
  } finally { session.dispose(); }
  return result;
}

void consume;
