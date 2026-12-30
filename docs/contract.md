# Single-map analysis contract

Design authority: [SPEC-021 §4](https://github.com/Starfie1d1272/spec/blob/0b015af04c6b894aa4672c2189efe8d5d0c00b33/specs/SPEC-021-dak-single-map-facts-and-uploader.md).
The core consumes validated typed CS2DF observations. The official Rust reader
owns ZIP/wire decoding; the domain owns facts and projection. The core does not
own filesystem paths, website identity lookup, credentials, or network services.

| Request | Selected streams | Result |
|---|---|---|
| combat | match, players, rounds, kills | Partial combat facts, or blocked |
| full | combat plus playerStats, playerEconomies, damages, blinds, bombs, grenades, clutches | Ok full facts; partial combat only when noncombat fails; blocked when combat untrusted |

The strict official package open may reject a missing required entry before
a model exists. Loaded means a typed read succeeded, not that cross-stream or
domain validation succeeded. Failed streams retain precise read/decode status;
unloaded indicates not requested; a legitimate loaded empty event array is not
missing. Full capability quality may be available, partial or missing with
actual coverage/reason. When the result is combat-only, all noncombat
capabilities are unavailable to consumers even if their source streams loaded.
A forward 3.x minor beyond 3.2 is explicitly warned and evaluated only for
known combat facts; no full projection is produced. Warnings and capability differences do not alone
establish official upload eligibility.

`cs2dak-analysis/1` includes `cs2dak-combat-facts/1` and
`cs2dak-full-facts/1`, analysis version, semantic profile `dak-stable/3` and
the full facts' Game Data snapshot/revision. The complete JSON contract is
[analysis-result-v1.schema.json](../contracts/analysis-result-v1.schema.json).
Toolkit projection is separate, with independent adapter and Toolkit version.

| Field | Unit / meaning |
|---|---|
| source index/player index | zero-based integer, original source order |
| steamId64 | 17 digits as a string, never JS number |
| sourceRoundNumber, roundSeq | 1-based scoring round |
| tick, startTick, freezeEndTick, resultTick | raw integer ticks, tickrate Hz |
| ordinary event window | nonfinal [freezeEndTick, nextRound.startTick); final inclusive resultTick |
| damage event window | nonfinal [startTick, nextRound.startTick); final inclusive resultTick |
| K/D/A, trade, headshots, throw counts | event counts |
| damage, HE/fire/utility | effective opponent HP; disjoint HE and fire mechanisms |
| blind duration | seconds, finite |
| startMoney, moneySpent, equipmentValue | observed in-game currency units |
| KAST | union of kill/assist/survival/traded death, explicit reasons |
| source hash | exact ZIP bytes SHA-256; Demo hash from manifest is declaration only |
| derivation budget | at most 100,000 player-round facts, checked before allocation; ticks must be JavaScript-safe integers |

Source observations are preserved separately from derived statistics. The ZIP
adapter exposes `provenance.exporterName` / `exporterVersion` and
`parserName` / `parserVersion` from the manifest's tool records, plus
`exportedAt` (the original timestamp spelling) and each round's `endReason`,
without a second stream read. `resultTick` is the
exact CS2DF `rounds.json.endTick` winner-determination tick, not the later
event-window ceiling. Round phase is not a source field. Consumers may project
their own documented competition-format classification from the observed round
number; DAK does not invent a phase.

Pure caller-provided combat inputs can omit the new source observations
(`null` in the result). Missing required wire fields continue to fail the
official reader's existing decode/validation boundary. Raw text is preserved
even if unusable by a stricter consuming contract (e.g. a malformed timestamp
or blank round reason); that consumer must validate its own eligibility rather
than derive a timestamp or reason. These metadata fields do not change trusted
combat/Stats rules or the semantic profile.

Opening and trade references include original stream index, roundSeq and tick.
Same tick uses source stream order. Enemy kills alone receive offensive and
opening credit. Every valid death contributes to death count, including
world/self/team kills; non-suicide player kills can credit their canonical
assister. Most recent eligible teammate death within inclusive 6 × tickrate;
each prior death counted once. Source trade flags are observations, not truth.
The Game Data mapping distinguishes raw weapon spelling, stable statistical
key, canonical item identity, alias source and HE/fire mechanism. Unknown
aliases and absent observations have explicit quality diagnostics.

Stable error families: source IO/limits/schema (`INPUT_UNAVAILABLE`,
`INPUT_LIMIT`, `UNSUPPORTED_SCHEMA`, `FORWARD_MINOR`, `STREAM_MISSING`, `STREAM_READ`,
`STREAM_DECODE`, `STREAM_VALIDATION`, `STREAM_INVALID`); combat identity,
round/score and reference validation; domain economy, objectives, clutches,
item aliases and player-stats coverage; compatibility placeholder
`FULL_NOT_EVALUATED` only for the pure combat API. Every issue includes a
stable code, severity, path, available source references, affected
capability keys and next action. Failed reader-level observations do not
invent row references.

Stats consumes only an opaque Rust AnalysisSession created by analysis,
with a read-only result view, and only a trusted in-memory full result with verified required
capabilities and an explicit unique identity mapping. Map/team/player keys
are not inferred from a filename or nickname. Caller-supplied JSON is accepted
only as a bounded identity mapping, never as replacement analyzed facts.
The SDK session keeps the trusted analyzed value until disposal; it does not
retain ZIPs or readers and repeated identity projection does not rerun analysis.
