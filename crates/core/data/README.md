# Game Data rules snapshot

`rules-snapshot.json` is generated, not a second maintained catalog. It records
Toolkit Game Data 1.0.0 at `fc73ee43d80916862559427ecd6cb61100654d78`,
revision `2026-11-23-build-26879581`, source file SHA-256 digests and the upstream
snapshot content digest. Regenerate or verify from the exact Git object:

```sh
python3 scripts/build-rules-snapshot.py --toolkit-repo ~/Dev/cs2-toolkit --check
```

For public SDK parity, extract `npm pack @cs2-toolkit/game-data@1.0.0` into a
temporary directory and run `node scripts/verify-rules-sdk.mjs <package-dir>`.
The published API verifies event aliases by their actual Demo/Valve/Short
source modes and English display labels independently. Inventory label `Knife`
is ambiguous and is deliberately not resolved to one faction's item. `inferno`
is a damage effect, not an identified grenade. The SPEC-021 mechanism policy
maps HE and both fire grenade IDs; it does not redefine upstream aliases or
infer historical game build from an unrelated version field.

The Rust runtime reads the embedded snapshot; it requires neither Git, Python,
Node, nor network. Consumers receive the fixed snapshot revision and identity;
this is a deliberate pinned ruleset, not a claim that every historical demo's
build was resolved exactly. Revisions and policy changes require deliberate
regeneration and a new snapshot digest.
