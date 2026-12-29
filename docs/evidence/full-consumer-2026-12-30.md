# Full facts and Toolkit Stats candidate acceptance

The sole authoritative source checkout is WSL. Native and WASM evidence
below uses the official pinned Rust 1.101.0 Windows compiler on a temporary
source export; hosted GNU Linux validation is separate. The reviewed
official CS2DF 6.2.0 reader source is pinned to
`c63a00bdfd6b8f040728970ad22b9f2b1fa9523b`. The rules snapshot
`cs2dak-game-data/1:1f1d898c5a642d4970c450554e7c7f08c5e40faf35cad8f13b82fa92a62ec9fd`
is reproducible with the Node standard-library snapshot generator, 35,479
bytes, SHA-256 `42cf2518b1c0d2ce0d0c7b255125ed2eb195f018730eaa4d854094b7bb841f45`.
The pinned Toolkit Game Data public API verified 73 items, 199 item aliases
plus the explicit inferno effect-only row, and 72 inventory labels.
Published Toolkit Stats is 1.0.0.

## Exact actual native input path

The integrated CLI analyzed the same public archive and four authorized local
3.2 samples, all with eleven loaded full streams, then generated identity-bound
sufficient facts through its `stats` operation. The actual published Toolkit
aggregated them directly and via persisted sufficient projections. Counts
are exact; maximum observed floating difference between direct and persisted
aggregation was 4.547473508864641e-13, within Toolkit's 1e-10 contract.

| Fixture | Rounds | Player-rounds | K | D | A | HP damage | HS | KAST rows |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public | 23 | 230 | 153 | 153 | 41 | 16975 | 66 | 164 |
| A | 14 | 140 | 100 | 101 | 30 | 11075 | 45 | 101 |
| B (OT) | 36 | 360 | 247 | 261 | 85 | 27288 | 107 | 263 |
| C | 13 | 130 | 92 | 92 | 28 | 9977 | 51 | 89 |
| D | 14 | 140 | 91 | 91 | 40 | 10219 | 59 | 94 |
| Total | 100 | 1000 | 683 | 698 | 224 | 75534 | 328 | 711 |

These totals reproduce previous independent combat, damage and Stats checks;
they are not a comparison of every historical Evidence V1 field. Temporary
identity and projection files from the integrated verifier are deleted;
private originals, names, paths and raw identities are not committed.

Reproduce with the actual built CLI and pinned SDK package:

```sh
cd sdk
corepack pnpm install --frozen-lockfile
node tests/verify-full-cli.mjs /path/to/dak /path/to/authorized.zip ...
```

The public fixture alone is exercised in CI. A separate real-source
corruption test preserves the verified combat result when `damages` cannot
decode, accurately reports that stream failed and ten loaded, and blocks
when `kills` cannot decode. Focused tests reject excessive derived
cardinality and unsafe JSON-integer aggregate/observed values without
allocating the derived excess. Thirteen substantive native Windows unit/
integration tests plus the deliberately invoked public corruption case
passed; Unix-specific invalid arguments are covered by Linux CI.

## Actual isolated consumers

- Exact native and browser-target WASM inspect, combat, and full result JSON
  matched in Node. The bound Stats result matched the native `stats` command.
- A real Chromium isolated headless profile evaluated full facts, bound
  Stats, and actual published Toolkit aggregation; SHA-256 of the complete
  result combination matched native CLI plus Node Toolkit output.
- The session re-projects a distinct map identity without new analysis;
  mutating the exposed JSON facts cannot alter Rust-owned facts or Stats,
  incomplete combat is refused, and the session can be disposed. Native and
  WASM reject the same invalid identity with a structured error.
- Strict TypeScript Node ES2022 without DOM and separate browser ES2022/DOM
  both consume the actual public Toolkit types. The actual full, partial,
  and blocked result objects validate Draft 2020-12 JSON Schema via pinned
  dev-only Ajv 8.20.0. The CLI's emitted schema is identical to that file.

## Measured package boundaries (not performance claims)

Native optimized Windows CLI: 1,371,648 bytes, importing Windows system
libraries and VCRUNTIME140/UCRT (not a static CRT guarantee). Generated
WASM: 1,116,266 bytes; generated JS: 12,677 bytes; thin JS: 1,152 bytes;
plus declaration files. The workspace Cargo lock contains 51 package
records including the three workspace packages, platform and build
support; it is not a count of runtime DLLs. The SDK has one declared
package dependency, published Toolkit Stats 1.0.0 (35 installed files,
262,105 file bytes, itself zero dependencies), used for type authority and
external consumption rather than a second DAK analysis algorithm.
TypeScript and Ajv are development-only. Neither Rust/WASM analysis nor
CLI executes Node, Python, any GUI or the Toolkit JS aggregation algorithm.

This candidate is a local single-map analysis and Stats contract milestone.
No publication, platform installation/update signing, official website
identity approval, Evidence V1 compatibility or uploader/server/production
acceptance is implied. Full cross-platform performance benchmarking and
all downstream website workflows remain separate gates.
