# SPEC-021 A: implementation route selection

**Decided: one Rust computation core with native CLI and thin WebAssembly
consumer.** This is a scoped route discriminator, not a complete validation of
a future product. No release or deployment was produced.

## Reproducible comparisons

Sources: old DAK f5fd86c678f07d09bb6e51fa94da17323665b4ba,
CS2DF b030dd52853c396d46a55795c2dc5eaaf83a82b5 (published 6.2.0,
npm provenance 84b60f5d02901512a9a2804f8917302e3dbbc97d with no relevant
wire/SDK changes), Toolkit main fc73ee43d80916862559427ecd6cb61100654d78
(published stats 1.0.0). The public baseline is the old repository's
sample-2026-05-17_de_ancient_Team_Spirit_13-10_Team_Falcons.zip, SHA-256
`f08227f253fab13466e6f91c83cda5f7578d7313c7936519d6111b6767ae49be`.

Independent Rust and TS+official CS2DF SDK prototypes produced byte-identical
compact JSON with 23×10 rows, 153 K, 153 D, 41 A, 38 trade kills and 38
traded deaths. Shared fact projection SHA-256 (LF terminated):
`d7a2155caf635dc1c4e2f16f9c2c422b6ee319df0b2bdcc6babcb4e9ddeaf7a4`.
Both matched the independent reference on four additional locally exported
3.2 samples:

| Anonymized local fixture | Rounds | Rows | K | D | A | Trades |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 14 | 140 | 100 | 101 | 30 | 21 |
| B (OT) | 36 | 360 | 247 | 261 | 85 | 49 |
| C | 13 | 130 | 92 | 92 | 28 | 18 |
| D | 14 | 140 | 91 | 91 | 40 | 19 |

Private originals, paths, player identities, and exact per-file evidence stay
in the authorized local data/evidence task, not Git. The actual SDK reports no
out-of-window kills or cross-stream issues in the five fixtures. Result-tick
tail kills are valid within the official next-start event window (5, 0, 14,
0, 1 respectively), and must not be discarded. Source trade flag disagreements
were zero across all five, but flags are not canonical facts.

## Native Windows same-machine measurements

AMD Ryzen 7 7800X3D, Windows x64, native Node 24.14.0 and native Rust PoC.
Seven cold process launches per candidate, inputs already in OS file cache,
alternating order. Warm inner loops 101 iterations, identical selected
facts+JSON target. P95 for seven cold samples is the observed maximum.
Wall time excludes heavyweight memory instrumentation; process-tree
measurements for the launcher were separate and filtered to its actual Node
child, all 7+warm runs observed two processes. Tree RSS is sampled lower
bound. Rust cold process exited too quickly to capture RSS (N/A), and Rust
warm p95 was not exposed by the exact tested binary (N/A). No silent zeros.

| Public 3.0 candidate | Cold wall p50/p95 ms | Warm p50/p95 ms | Cold RSS p95 KiB | Warm peak KiB |
| --- | ---: | ---: | ---: | ---: |
| Rust core | 12.73 / 13.69 | 0.432 / N/A | N/A | 5,380 |
| Node bundled JS | 97.41 / 99.28 | 2.17 / 3.24 | 56,812 | 69,508 |
| Node SEA | 82.24 / 86.95 | 2.17 / 2.84 | 57,928 | 69,632 |
| Rust launcher + external Node | 108.83 / 112.96 | 2.19 / 3.17 | 60,868 | 71,576 |

| Local OT candidate | Cold wall p50/p95 ms | Warm p50/p95 ms | Cold RSS p95 KiB | Warm peak KiB |
| --- | ---: | ---: | ---: | ---: |
| Rust core | 12.34 / 15.79 | 0.639 / N/A | N/A | 5,492 |
| Node bundled JS | 102.11 / 104.19 | 3.19 / 4.16 | 58,176 | 77,036 |
| Node SEA | 84.76 / 148.37 | 3.37 / 4.54 | 58,732 | 76,660 |
| Rust launcher + external Node | 114.12 / 117.50 | 3.20 / 4.60 | 61,636 | 79,048 |

Windows CPU time resolution 15.625 ms means below-resolution cold Rust
medians are not zero work. Aggregate warm process CPU (baseline/OT):
Rust 46.875/62.5 ms; bundle 421.875/687.5 ms; SEA 468.75/687.5 ms;
launcher tree 500/578.125 ms (separate run). Rejected contended/outlier
process-tree run is not decision evidence. WSL-only TS measurements used
another OS/runtime and are not compared to native Windows Rust.

## Actual packages and signatures

- Rust candidate 564,224-byte EXE before release tooling/signing.
- Node SDK runtime install: 16 npm packages, 8,399,046 bytes across 1,075
  files. Bundled JS 1,126,765 bytes; minified browser ESM 578,537 bytes.
- Installed Windows Node runtime 91,380,224 bytes and Authenticode **Valid**.
  Actual SEA 92,963,328 bytes, gzip-6 34,470,249, after embedding **NotSigned**.
  Rust launcher 232,448 bytes, **NotSigned**; portable external runtime +
  bundle + host 92,739,437 bytes before signing/packaging. Runtime reuse
  avoids redelivery but creates pinned runtime/update ownership.
- Actual public fixture executed in isolated headless Windows Chromium 158
  against local-only bundle/fixture, exact hash; virtual-time browser wall
  value is not a performance measure. Temporary browser profile removed.
- Native Rust and browser-WASM interoperability were separately exercised
  at the route-discriminator level. No full-product parity or installed
  toolchain update, signing keys, credential flow, authenticated transport,
  website writes, or production release was exercised.

The decision has substantial native runtime-size and process-start cost
advantages, but does not infer programming productivity, final uploader UX,
browser-only performance, or the correctness of unfinished statistics. The
formal implementation must carry one authoritative fact semantics and
independent release/consumer tests.

## How to repeat
Use the public ZIP at the exact SHA above; pass local authorized samples
explicitly to a harness, never copy a private corpus to CI. A command harness
must read the identical bytes, output the identical facts, hash exact UTF-8
JSON (LF), run a fresh process per cold sample with warmed OS cache, and
record actually observed wall / process CPU / peak RSS. Count all child
processes for external-runtime candidates. Inner repeats measure
read/decode/derive/serialize without start-up; report interval method and
sample counts separately. Do not compare stripped Rust to complete Node
runtime without disclosing scope/size. The earlier independent TS and Rust
route-discriminator sources remain temporary reproduction evidence, not
a second production implementation.
