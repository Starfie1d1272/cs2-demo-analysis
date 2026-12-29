# Thin SDK (private development package)

This package uses the exact Rust core and official CS2DF reader. No parser, stats
algorithm, network service, game data fetch, or fallback is implemented in JS.

Build from the workspace with the pinned Rust toolchain and official matching
wasm-bindgen CLI 0.2.130:

```sh
cargo build -p cs2dak-wasm --release --locked --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir sdk/generated target/wasm32-unknown-unknown/release/cs2dak_wasm.wasm
```

The package is not yet published. Node consumers pass explicit WASM bytes
(ArrayBuffer or ArrayBufferView, including Buffer); browser consumers may pass
a fetchable string or URL, or omit the argument for the generated relative URL.
The public declaration does not require the DOM library in Node.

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

The committed strict consumer examples use TypeScript 6.0.3 with Node ES2022
(no DOM library) and a separate browser ES2022 + DOM environment:

```sh
cd sdk
corepack pnpm install --frozen-lockfile
corepack pnpm typecheck
```

These are development-only dependencies, not SDK runtime dependencies.
