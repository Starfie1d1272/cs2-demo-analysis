import { initialize, analyze, inspect, type AnalysisResult } from '@cs2dak/analysis';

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
  return analyze(bytes, 'combat');
}

void consume;
