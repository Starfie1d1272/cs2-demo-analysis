// Read only caller-selected projection JSON. No production submission or
// private sample fixtures in the repository. Use the published Toolkit API.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const args = process.argv.slice(2);
const explicit = args[0] === '--stats-package' ? resolve(args.splice(0, 2)[1]) : null;
if (args.length === 0) throw Error('usage: verify-stats.mjs [--stats-package DIR] PROJECTION.json ...');
const entry = explicit ? null : createRequire(import.meta.url).resolve('@cs2-toolkit/stats');
const root = explicit ?? resolve(dirname(entry), '..');
const pkg = JSON.parse(await readFile(resolve(root, 'package.json'), 'utf8'));
assert.equal(pkg.name, '@cs2-toolkit/stats');
assert.equal(pkg.version, '1.0.0');
const toolkit = await import(pathToFileURL(entry ?? resolve(root, pkg.exports['.'].import)).href);
// Official Toolkit CONTRACT.md requires integer counts exact and float
// values within 1e-10; map-then-merge can change IEEE addition order. Never
// print the full private analytics object when a validation fails.
let maxFloatDelta = 0;
function compareAnalytics(a, b) {
  if (typeof a === 'number' && typeof b === 'number') {
    const delta = Math.abs(a - b);
    if (!Number.isFinite(delta) || (Number.isInteger(a) && Number.isInteger(b) ? a !== b : delta > 1e-10)) throw Error('SDK numeric contract mismatch');
    maxFloatDelta = Math.max(maxFloatDelta, delta);
    return;
  }
  if (a === b) return;
  if (!a || !b || typeof a !== 'object' || typeof b !== 'object' || Array.isArray(a) !== Array.isArray(b)) throw Error('SDK value contract mismatch');
  const left = Object.keys(a).sort(), right = Object.keys(b).sort();
  if (left.length !== right.length || left.some((key, i) => key !== right[i])) throw Error('SDK shape contract mismatch');
  for (const key of left) compareAnalytics(a[key], b[key]);
}
const facts = [];
const persisted = [];
const count = (analytics) => analytics.players.reduce((total, player) => {
  const s = player.slices.overall;
  total.kills += s.combat.kills;
  total.deaths += s.combat.deaths;
  total.assists += s.combat.assists;
  total.damage += s.combat.damage;
  total.headshots += s.combat.headshots;
  total.kast += s.kast.numerator;
  total.playerRounds += s.sample.rounds;
  return total;
}, { kills: 0, deaths: 0, assists: 0, damage: 0, headshots: 0, kast: 0, playerRounds: 0 });
for (const path of args) {
  const v = JSON.parse(await readFile(path, 'utf8'));
  assert.equal(v.adapterVersion, 'cs2dak-toolkit-stats/1');
  assert.equal(v.toolkitStatsVersion, pkg.version);
  assert.equal(v.tournament.mapKey, v.performance.mapKey);
  const rounds = toolkit.collectRoundStats(v.tournament.rounds);
  assert.equal(rounds.roundCount, v.tournament.rounds.length);
  const projection = toolkit.collectPerformanceProjection(v.performance);
  assert.equal(projection.version, 1);
  const actual = toolkit.aggregatePerformanceProjections([JSON.parse(JSON.stringify(projection))]);
  compareAnalytics(actual, toolkit.aggregatePerformanceStats([v.performance]));
  assert.equal(actual.totals.roundCount, rounds.roundCount);
  const sums = count(actual);
  assert.equal(sums.playerRounds, v.performance.playerRounds.length);
  facts.push(v);
  persisted.push(projection);
  console.log(JSON.stringify({ map: facts.length, rounds: rounds.roundCount, ...sums }));
}
const rounds = toolkit.aggregateMapStats(facts.map(v => v.tournament));
const merged = toolkit.aggregatePerformanceProjections(persisted.map(p => JSON.parse(JSON.stringify(p))));
compareAnalytics(merged, toolkit.aggregatePerformanceStats(facts.map(v => v.performance)));
assert.equal(rounds.totals.roundCount, merged.totals.roundCount);
assert.equal(merged.totals.mapCount, facts.length);
console.log(JSON.stringify({ maps: merged.totals.mapCount, rounds: merged.totals.roundCount, ...count(merged), maxFloatDelta }));
