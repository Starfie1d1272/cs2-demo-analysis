# Single-map analysis contract (combat slice)

Design authority: [SPEC-021 §4](https://github.com/Starfie1d1272/spec/blob/a395411/specs/SPEC-021-dak-single-map-facts-and-uploader.md).
The core consumes a selected, validated CS2DF observation view. It never opens
files, reads ZIP members, loads network resources, resolves website identities,
or owns another demo format. The official CS2DF reader provides the typed wire
rows; the local adapter will preserve source order and row indexes.

- Request `combat`: match, players, rounds, kills.
- Request `full`: those four plus playerStats, playerEconomies, damages, blinds,
  bombs, grenades, clutches. The combat implementation cannot produce a full
  result; it returns explicit partial capability and no formal full facts.
- Structure `cs2dak-analysis/1`, combat facts `cs2dak-combat-facts/1`, analysis
  version from Cargo, semantic profile `dak-stable/3`. These version axes
  are independent of CS2DF format versions.

| Field | Unit / meaning |
|---|---|
| source index/player index | zero-based integer, original source order |
| steamId64 | 17 digits as a string, never JS number |
| sourceRoundNumber, roundSeq | 1-based continuous scoring round |
| tick, startTick, freezeEndTick, resultTick | raw non-negative integers, tickrate Hz |
| event window | nonfinal [freezeEndTick, nextRound.startTick); final inclusive resultTick |
| K, D, A, trade, headshots | counts, canonical eligible events |
| KAST | union of kill/assist/survival/traded death, with explicit reasons |
| source hash | optional ZIP bytes SHA-256 from host; Demo hash from manifest is declaration only |

Opening and trade references include original stream index, roundSeq and tick.
Same tick uses source stream order, not an inferred physical order. Enemy kills
alone receive offensive and opening credit. Every valid death contributes to
death count, including world/self/team kills; only non-suicide player kills can
credit their canonical assister. Most recent eligible teammate death is
credited within inclusive 6 × tickrate; each prior death is counted once.
Source trade flags are observations and divergences are reported, not used as
the facts. No unrequested damage/utility/economy inference.

Domain validation checks roster identities/references, consecutive result
chain, sides/winner, score, events in their official windows, duplicate deaths
and flash-assister consistency. Invalid maps return blocked and no combat
facts, rather than trim rounds or write a false score. Issue code/severity/path
and source references are deterministic; paths do not contain local paths or
nicknames. Source hash and validation provenance are independent of later
website Evidence, upload and archive statuses.
