# Initial combat-core validation

Source-only task export built on Windows x64 with the existing native stable
Rust 1.99 toolchain and the new locked 11-package closure (temporary
`--ignore-rust-version`). It passed actual six semantic tests and clippy
`-D warnings`; formatted source and Cargo.lock were copied back and
byte-compared to the authoritative WSL worktree. The pinned Rust 1.101.0
and native WSL acceptance are separate CI/local verification gates.

The first core commit tests selected observations directly. It does not
claim that a native CLI, browser SDK, or actual upstream ZIP adapter has
been verified in the new product. A-stage separate discriminator evidence
is documented independently.
