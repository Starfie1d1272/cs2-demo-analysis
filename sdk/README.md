# Thin SDK (private development package)

The SDK uses the same Rust analysis core and official CS2DF reader as the
native CLI. The public `@cs2-toolkit/stats@1.0.0` dependency supplies
authoritative projection types and can be used independently by consumers;
DAK does not execute its aggregation code during analysis or projection.

Build with pinned Rust and the matching official wasm-bindgen CLI 0.2.130:

```sh
cargo build -p cs2dak-wasm --release --locked --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir sdk/generated target/wasm32-unknown-unknown/release/cs2dak_wasm.wasm
cd sdk
corepack pnpm install --frozen-lockfile
corepack pnpm typecheck
```

Node consumers pass explicit WASM bytes (ArrayBuffer or ArrayBufferView,
including Buffer); browser consumers may pass a fetchable string or URL,
or omit the argument for the generated relative URL. The public declarations
compile both under strict Node ES2022 without DOM and a separate browser
ES2022 + WebWorker environment. The package also runs on the browser main thread.

```js
import { initialize, analyze, analyzeSession } from '@cs2dak/analysis';
import { collectRoundStats, collectPerformanceProjection } from '@cs2-toolkit/stats';
import { readFile } from 'node:fs/promises';
await initialize(await readFile(new URL(import.meta.resolve('@cs2dak/analysis/wasm'))));
const bytes = await readFile('map.zip');
const combat = analyze(bytes, 'combat'); // independent serializable partial result

// For local observations only; a real website must supply approved entity IDs.
const session = analyzeSession(bytes, 'full');
try {
  if (session.result.status === 'ok') {
    const identity = {
      mapKey: 'observation:map',
      matchKey: 'observation:match',
      teamEntityKeys: { teamA: 'observation:A', teamB: 'observation:B' },
      playerEntityKeys: Object.fromEntries(session.result.facts.combat.players.map(
        player => [player.steamId64, 'observation:' + player.steamId64]
      )),
    };
    const projected = session.toStats(identity);
    if (projected.ok) {
      const rounds = collectRoundStats(projected.tournament.rounds);
      const performance = collectPerformanceProjection(projected.performance);
      console.log(rounds, performance.version);
    }
  }
} finally {
  session.dispose();
}
```

The ordinary `analyze` call releases its Rust handle immediately after creating
the serializable result. An explicit `analyzeSession` owns only the analyzed
Rust result, not the ZIP or reader, and permits repeated identity projection
without recalculating facts. Its JSON result is a separate observation view;
modifying that view cannot alter the trusted Rust facts. Dispose the session
when finished. Partial or blocked results cannot generate Stats projections.

Full Game Data rules are the fixed versioned snapshot included with the
candidate. The TypeScript toolchain is development-only; installed SDK
dependencies are the single pinned official Toolkit Stats package (itself
zero dependencies) and generated WASM/JS assets. No package is published yet.
