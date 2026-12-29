# Thin SDK (private development package)

This package uses the exact Rust core and official CS2DF reader. No parser, stats
algorithm, network service, game data fetch, or fallback is implemented in JS.

Build from the workspace with the pinned Rust toolchain and official matching
wasm-bindgen CLI 0.2.130:

```sh
cargo build -p cs2dak-wasm --release --locked --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir sdk/generated target/wasm32-unknown-unknown/release/cs2dak_wasm.wasm
```

Then consume the same package from Node (explicit WASM bytes) or browser (wasm URL
or default generated relative URL). The package is not yet published.

```js
// Node ESM consumer; package imports are normal file/package imports.
import { initialize, analyze } from '@cs2dak/analysis';
import { readFile } from 'node:fs/promises';
await initialize(await readFile('path/to/cs2dak_wasm_bg.wasm'));
const result = analyze(await readFile('map.zip'), 'combat');
console.log(result.status, result.quality);
```

Only the combat slice is currently supported. `full` returns an explicit partial
result with absent capabilities, never a full stats claim. Invalid ZIPs return
blocked results.
