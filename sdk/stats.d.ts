/** Wire contract only. Consumers aggregate the frozen facts with the published
 * @cs2-toolkit/stats@1.0.0 API, not a second SDK implementation. */
import type { MapRoundFacts, PerformanceMapFacts } from '@cs2-toolkit/stats';
export type { MapRoundFacts, PerformanceMapFacts } from '@cs2-toolkit/stats';

export interface StatsIdentity {
  mapKey: string;
  matchKey: string;
  teamEntityKeys: { teamA: string; teamB: string };
  playerEntityKeys: Record<string, string>;
}
export interface StatsProjection {
  adapterVersion: 'cs2dak-toolkit-stats/1';
  toolkitStatsVersion: '1.0.0';
  tournament: MapRoundFacts;
  performance: PerformanceMapFacts;
}
export type StatsErrorCode =
  | 'UNTRUSTED_FULL_FACTS'
  | 'INVALID_IDENTITY'
  | 'INCOMPLETE_PROJECTION'
  | 'INVALID_NUMERIC_VALUE';
export interface StatsError { code: StatsErrorCode; path: string }
export type StatsOutcome = ({ ok: true } & StatsProjection) | { ok: false; issues: StatsError[] };
