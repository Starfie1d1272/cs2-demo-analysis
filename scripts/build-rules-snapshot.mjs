// Reproduce the compact DAK rule snapshot from a pinned, published Toolkit tree.
// No dependencies or local working-tree reads. This is a development tool.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { parseArgs } from 'node:util';

const COMMIT = 'fc73ee43d80916862559427ecd6cb61100654d78';
const TOOLKIT_VERSION = '1.0.0';
const OUTPUT = new URL('../crates/core/data/rules-snapshot.json', import.meta.url);
const hash = data => createHash('sha256').update(data).digest('hex');
const sortedEntries = value => Object.entries(value).sort(
  ([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b)),
);

// Serialize sorted keys directly, including integer-like keys; never depend on
// insertion-order or locale collation. This preserves the existing snapshot ID.
function compact(value) {
  if (Array.isArray(value)) return '[' + value.map(compact).join(',') + ']';
  if (value !== null && typeof value === 'object') {
    return '{' + sortedEntries(value).map(([key, item]) => JSON.stringify(key) + ':' + compact(item)).join(',') + '}';
  }
  return JSON.stringify(value);
}

const { values: args } = parseArgs({
  options: { 'toolkit-repo': { type: 'string' }, check: { type: 'boolean' }, help: { type: 'boolean' } },
});
if (args.help || !args['toolkit-repo']) {
  console.log('Usage: node scripts/build-rules-snapshot.mjs --toolkit-repo /path/to/cs2-toolkit [--check]');
  process.exit(args.help ? 0 : 1);
}
const fail = message => { throw new Error(message); };
const repo = realpathSync(args['toolkit-repo']);
const sources = Object.create(null);
const git = (...cmd) => execFileSync('git', ['-C', repo, ...cmd], { maxBuffer: 16 * 1024 * 1024 });

if (git('rev-parse', COMMIT).toString().trim() !== COMMIT) fail('unexpected Toolkit commit');

function load(path) {
  const data = git('show', COMMIT + ':' + path);
  sources[path] = hash(data);
  return JSON.parse(data.toString('utf8'));
}

const gameDataPackage = load('packages/game-data/package.json');
if (gameDataPackage.name !== '@cs2-toolkit/game-data' || gameDataPackage.version !== TOOLKIT_VERSION) {
  fail('unexpected Game Data package identity/version');
}
const index = load('data/index.json');
const revision = index.latestRevision;
const base = 'data/snapshots/' + revision;
const manifest = load(base + '/manifest.json');
const items = load(base + '/items.json').items;
const catalog = load('data/catalog.json');
if (manifest.revision !== revision || !index.revisions.some(
  s => s.revision === revision && s.contentSha256 === manifest.contentSha256,
)) fail('snapshot revision/content hash mismatch');

// SPEC-021 defines damage mechanism separately from item identity; only
// canonical grenade IDs carry HE/fire damage. inferno is an observed effect.
const mechanisms = new Map([
  ['weapon_hegrenade', 'he'], ['weapon_molotov', 'fire'], ['weapon_incgrenade', 'fire'],
]);
for (const item of mechanisms.keys()) {
  if (items[item]?.category !== 'grenade') fail('mechanism item no longer a grenade: ' + item);
}
const entry = (item, source) => ({
  canonicalKey: item, aliasSource: source, damageMechanism: mechanisms.get(item) ?? 'other',
});
const aliases = Object.create(null);
function insert(alias, item, source) {
  const normalized = alias.trim().toLowerCase();
  if (!normalized || !/^[\x00-\x7f]+$/.test(normalized) || !Object.hasOwn(items, item)) fail('invalid source alias');
  if (Object.hasOwn(aliases, normalized) && aliases[normalized].canonicalKey !== item) {
    fail('ambiguous source alias: ' + normalized);
  }
  aliases[normalized] ??= entry(item, source);
}

// Primary demo aliases retain exact precedence; canonical and short spellings
// are explicit fallback sources, not fabricated demo aliases.
for (const [key, item] of sortedEntries(items)) {
  if (key !== item.id) fail('canonical item ID mismatch');
  for (const alias of item.aliases.demo) insert(alias, key, 'demo');
}
for (const [alias, key] of sortedEntries(catalog.extraDemoAliases)) insert(alias, key, 'demo');
for (const [key, item] of sortedEntries(items)) {
  insert(key, key, 'valve');
  for (const alias of item.aliases.short) insert(alias, key, 'short');
}
if (Object.hasOwn(aliases, 'inferno')) fail('inferno effect-to-item mapping requires semantic review');
aliases.inferno = { canonicalKey: null, aliasSource: 'mechanism', damageMechanism: 'fire' };

// English inventory display catalog remains separate, including ambiguous Knife.
const display = Object.create(null);
for (const [key, label] of sortedEntries(catalog.itemDisplayNames.en)) {
  if (Object.hasOwn(items, key)) (display[label.trim().toLowerCase()] ??= []).push(key);
}
const equipmentAliases = Object.fromEntries(sortedEntries(display).map(([label, keys]) => [
  label, entry(keys.length === 1 ? keys[0] : null, 'display'),
]));
const itemProvenance = Object.fromEntries(sortedEntries(items).map(([key, item]) => [
  key, { category: item.category, sourceRef: item.sourceRef, aliasSourceRef: item.fieldSources?.aliases ?? null },
]));
const provenance = {
  toolkitVersion: TOOLKIT_VERSION, toolkitCommit: COMMIT,
  revision, upstreamContentSha256: manifest.contentSha256,
  sourceSha256: sources, items: itemProvenance,
  ambiguousInventoryLabels: Object.fromEntries(sortedEntries(display).filter(([, keys]) => keys.length > 1)),
  mechanismPolicy: 'SPEC-021 §4.4: HE + fire, inferno effect-only; no guessed item identity',
};
const rules = { revision, aliases, equipmentAliases };
const envelope = { schemaVersion: 1, rules, provenance };
rules.snapshotId = 'cs2dak-game-data/1:' + hash(compact(envelope));
const output = Buffer.from(compact(envelope) + '\n');
if (args.check) {
  if (!readFileSync(OUTPUT).equals(output)) fail('snapshot differs from pinned source');
} else {
  writeFileSync(OUTPUT, output);
}
console.log(`${revision}: ${Object.keys(items).length} items, ${Object.keys(aliases).length} event aliases, ${Object.keys(equipmentAliases).length} inventory labels, ${output.length} bytes, ${rules.snapshotId}`);
