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
