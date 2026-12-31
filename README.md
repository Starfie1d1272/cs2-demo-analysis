# CS2 Demo Analysis

Rust single-map analysis core, native `dak` CLI and thin WASM SDK.
**Status: In development.** Build the CLI from source or try the native and
WASM CI candidates. No stable package or installer has been published.

- `crates/core`: deterministic combat and full facts, quality, rules snapshot
  and Toolkit Stats sufficient-fact projection.
- The official shared CS2DF reader owns ZIP and typed wire decoding. Native CLI
  and WASM call the same Rust analysis core, with separate installation
  boundaries. No UI, upload, network service or alternate facts algorithm.
- `sdk`: thin JS boundary and portable TypeScript declarations. Analysis
  uses the embedded Rust/WASM core; Stats types come from the pinned public
  Toolkit Stats package.

See [contract](docs/contract.md), [JSON Schema](contracts/analysis-result-v1.schema.json)
and [SDK](sdk/README.md).

```sh
cargo test --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --release --locked -p dak-cli
target/release/dak inspect map.zip --json
target/release/dak analyze map.zip --request combat --json
target/release/dak analyze map.zip --request full --json
target/release/dak stats map.zip --identity identity.json --json
target/release/dak schema
target/release/dak version --json
```

Inspection observes the manifest and stream directory without inflating
event streams. Combat reads four streams, returns independently useful partial
facts and never promotes to formal complete statistics. Full reads eleven
streams once, returns `ok` for validated complete facts, or preserves trusted
combat only as `partial` when a noncombat prerequisite fails. Untrusted combat
returns `blocked`. The Stats command accepts an explicit bounded identity
mapping and only projects through an opaque trusted Rust AnalysisSession; it does not accept
caller-authored analysis JSON.

The native CLI emits one JSON value on stdout. Exit 0 means successfully
evaluated requested operation (including combat partial by design and inspection warnings); 2
indicates invalid/unreadable input or arguments; 3 means requested full facts
or Stats eligibility is incomplete; 6 indicates output failure.

SHA-256 identifies exact ZIP bytes. `declaredDemoSha256` is the manifest's
declaration, not verified original DEM bytes. Fixtures must be public or
local-only; private originals, raw identities and private paths stay outside Git.

See [Phase E candidate artifacts](docs/candidates.md) for the verified native and JavaScript packages.
