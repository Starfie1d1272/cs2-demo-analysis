import { readFile } from 'node:fs/promises';
import { initialize, analyze, inspect, type AnalysisResult } from '@cs2dak/analysis';

async function consume(): Promise<AnalysisResult> {
  const wasm = await readFile('cs2dak_wasm_bg.wasm');
  await initialize(wasm);
  await initialize(wasm.buffer);
  await initialize(new URL('https://example.invalid/core.wasm'));
  const source = await readFile('map.zip');
  const inspection = inspect(source);
  const schema: 'cs2dak-inspect/1' = inspection.resultSchema;
  void schema;
  const result = analyze(source);
  if (result.status === 'partial') {
    const id: string = result.combat.players[0].steamId64;
    void id;
  }
  return result;
}

void consume;
