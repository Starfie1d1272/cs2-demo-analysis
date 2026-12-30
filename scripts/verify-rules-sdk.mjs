// Verify the generated Rust snapshot against the exact Game Data SDK candidate or public package.
// Pass the extracted directory of @cs2-toolkit/game-data@1.0.1, e.g. from the matching CI artifact or npm pack after release.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
if (!process.argv[2]) throw Error('usage: verify-rules-sdk.mjs GAME_DATA_PACKAGE_DIR');
const dir = resolve(process.argv[2]);
const pkg = JSON.parse(await readFile(resolve(dir, 'package.json'), 'utf8'));
assert.equal(pkg.name, '@cs2-toolkit/game-data');
assert.equal(pkg.version, '1.0.1');
const sdk = await import(pathToFileURL(resolve(dir, pkg.exports['.'].import)).href);
const generated = JSON.parse(await readFile(new URL('../crates/core/data/rules-snapshot.json', import.meta.url), 'utf8'));
const snapshot = sdk.getLatestSnapshot();
assert.equal(snapshot.manifest.revision, generated.rules.revision);
assert.equal(snapshot.manifest.contentSha256, generated.provenance.upstreamContentSha256);
let aliases = 0, labels = 0;
for (const [key, alias] of Object.entries(generated.rules.aliases)) {
  if (alias.aliasSource === 'mechanism') { assert.equal(sdk.resolveItemId(snapshot, key, 'demo'), null); continue; }
  assert.equal(sdk.resolveItemId(snapshot, key, alias.aliasSource), alias.canonicalKey, `source alias: ${key}`);
  aliases++;
}
for (const [label, alias] of Object.entries(generated.rules.equipmentAliases)) {
  const ids = alias.canonicalKey === null ? generated.provenance.ambiguousInventoryLabels[label] : [alias.canonicalKey];
  if (alias.canonicalKey === null) assert.ok(ids.length > 1);
  for (const id of ids) assert.equal(sdk.getItemDisplayName(snapshot, id, 'valve', 'en').trim().toLowerCase(), label);
  labels++;
}
console.log(JSON.stringify({ revision: snapshot.manifest.revision, items: Object.keys(snapshot.items.items).length, aliases, displayLabels: labels, effectOnly: 1 }));
