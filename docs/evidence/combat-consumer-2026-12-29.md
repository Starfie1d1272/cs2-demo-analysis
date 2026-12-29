# First native and WASM combat acceptance

The source checkout is the new Rust DAK repository in WSL. The evidence
below was executed from a temporary source export on native Windows x64,
using the official pinned Rust 1.101.0 compiler, not a second checkout.
The reviewed official CS2DF 6.2.0 reader pin is
`d332cdc22c247b21dee0d2b82a6e3017a501e598` (public upstream main).
All seven substantive tests and strict workspace Clippy passed at this pin.

A real CLI read the exact public 3.0 fixture and four authorized local 3.2
fixtures. Only combat streams were loaded; the remaining streams remained
unloaded. The full request is explicitly partial and incomplete, not an
official full stats result.

| Fixture | Rows | K | D | A | Trade kills/deaths | KAST rows | HS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public | 230 | 153 | 153 | 41 | 38/38 | 164 | 66 |
| A | 140 | 100 | 101 | 30 | 21/21 | 101 | 45 |
| B (OT) | 360 | 247 | 261 | 85 | 49/49 | 263 | 107 |
| C | 130 | 92 | 92 | 28 | 18/18 | 89 | 51 |
| D | 140 | 91 | 91 | 40 | 19/19 | 94 | 59 |

Public projection exactly matches the independently measured route-selection
SHA-256 `d7a2155caf635dc1c4e2f16f9c2c422b6ee319df0b2bdcc6babcb4e9ddeaf7a4`.
All five report zero source trade flag disagreement. Private match identities,
paths and input/projection hashes are not committed. Reproduce locally with
`node docs/evidence/verify-combat.mjs <dak> <zip>...`.

The release-profile native Windows `dak.exe` was 794,112 bytes. PE imports
are Windows system libraries and VCRUNTIME140/UCRT; the current Windows
build is not a static CRT guarantee. No Node, Python, parser engine, UI
framework or web service is included. The exact lock has 48 package records
across the workspace (including platform/build/WASM-only support, not 48
runtime DLLs). The wasm adapter was built with pinned Rust1.101 and official
wasm-bindgen CLI 0.2.130: generated WASM 610,262 bytes, generated JS 8,743
bytes, thin JS 408 bytes, plus declarations; npm has no runtime dependencies.

An external Node consumer initialized the actual browser-target WASM bytes,
compared complete inspect and combat report objects with native CLI and
verified corrupt and incomplete requests. Actual isolated headless Chrome
loaded the same SDK over local loopback, fetched only the exact public ZIP,
and matched SHA-256 of the **entire** native result JSON. These checks are
repeatable with SDK verification scripts and wired into bounded CI jobs;
no private sample is uploaded to CI.

No release or publication, final cross-platform installer, credential
storage, updater/signature, HTTP uploader, or full damage/utility/stats
acceptance is implied by this combat milestone.
