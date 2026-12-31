# Game Data rules snapshot

`rules-snapshot.json` is generated, not a second maintained catalog. It records
Toolkit Game Data 1.0.1 candidate at `4e83319ae1ef1196e3d1695c09ca73a2cd34c73a`,
revision `2026-11-23-build-26879581`, source file SHA-256 digests and the upstream
snapshot content digest. The snapshot uses factual rule data from
[Toolkit Game Data](https://github.com/Starfie1d1272/cs2-toolkit); Toolkit code
is licensed under MIT OR Apache-2.0, and no Valve game assets are bundled.
Regenerate or verify from the exact Git object:

```sh
node scripts/build-rules-snapshot.mjs --toolkit-repo ~/Dev/cs2-toolkit --check
```

For SDK parity, extract the exact Toolkit CI candidate tarball
(`cs2-toolkit-game-data-1.0.1.tgz`) from the merged source commit into a
temporary directory and run `node scripts/verify-rules-sdk.mjs <package-dir>`.
The SDK API verifies event aliases by their actual Demo/Valve/Short
source modes and English display labels independently. Inventory label `Knife`
is ambiguous and is deliberately not resolved to one faction's item. `inferno`
is a damage effect, not an identified grenade. The SPEC-021 mechanism policy
maps HE and both fire grenade IDs; it does not redefine upstream aliases or
infer historical game build from an unrelated version field.

The Rust runtime reads the embedded snapshot; it requires neither Git, Python,
Node, nor network. Consumers receive the fixed snapshot revision and identity;
this is a deliberate pinned ruleset, not a claim that every historical demo's
build was resolved exactly. The 1.0.1 registry publication and independent
registry readback remain release gates. Revisions and policy changes require
deliberate regeneration and a new snapshot digest.
