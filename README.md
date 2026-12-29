# CS2 Demo Analysis

Rust single-map analysis core and native `dak` CLI / thin WASM SDK.
Implementation follows SPEC-021. This private development repository has not
published a package or installer.

The first working slice is deterministic combat facts from selected CS2 Demo
Format observations. It derives K/D/A, openings, trades, survival and KAST
using the same Rust core. A combat result is partial by design; it must not be
promoted as full map facts or submitted as formal Evidence.

- `crates/core`: analysis domain input, quality, facts and versioned result.
- Native CLI and WASM adapters will consume the official shared Rust CS2DF
  reader, and call this core. They are separate dependency/installation
  boundaries; no UI, upload, network or second TS/Python algorithm.
- Full utility/damage/economy and Toolkit Stats projection are separate next
  implementation steps; do not calculate unknown observations as zero.

See [contract](docs/contract.md).

```sh
cargo test --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

At this stage the public Rust API is the typed selected observation
`analyze_combat(&CombatInput, Request::Combat)`; file-level CLI and browser
SDK integration await the upstream shared-reader commit. Development
fixtures must be public or local-only; never check private demo files or raw
private identities into Git.

## Native and browser consumers

```sh
cargo build --release --locked -p dak-cli
target/release/dak inspect map.zip --json
target/release/dak analyze map.zip --request combat --json
target/release/dak schema
target/release/dak version --json
```

The native CLI returns one JSON value on stdout. Exit 0 means a successfully
evaluated combat slice or manifest inspection; 2 indicates invalid/unreadable
input or command arguments; 3 indicates the explicitly requested full slice is
not yet available; 6 indicates output failure. Inspection does not inflate or
validate the event streams. SHA-256 identifies exact ZIP bytes, and
`declaredDemoSha256` is the manifest's declaration, not verified original DEM
bytes. The report carries actual stream states and absent provenance when a
ZIP cannot be opened; omitted streams are never interpreted as zero facts.

The optional core `reader` feature pins the upstream CS2DF reader. Neither CLI
nor WASM owns format parsing. See [thin SDK](sdk/README.md) for the provisional
unpublished package; both entry points use `reader::analyze_zip`.
