export type Request = 'combat' | 'full';
export type StreamState = 'loaded' | 'unloaded' | 'missing' | 'failed';
export interface StreamObservation { key: string; state: StreamState; }
export interface SourceProvenance {
  schemaVersion: string; exporterVersion: string; parserVersion: string;
  archiveSha256: string | null; declaredDemoSha256: string | null;
}
export interface SourceRef { stream: string; index: number; roundSeq: number; tick?: number; }
export interface Issue { code: string; severity: 'warning' | 'error'; path: string; refs: SourceRef[]; capabilities: string[]; nextAction: string; }
export interface PlayerRoundFact {
  roundSeq: number; sourceRoundNumber: number; playerIndex: number; steamId64: string;
  team: 'teamA' | 'teamB'; side: 't' | 'ct'; teamWonRound: boolean;
  kills: number; deaths: number; assists: number; headshots: number; tradeKills: number;
  tradedDeaths: number; openingDuel: 'none' | 'won' | 'lost'; survived: boolean;
  kast: boolean; kastReasons: ('kill'|'assist'|'survive'|'traded')[];
}
export interface Report { resultSchema: 'cs2dak-analysis/1'; request: Request; analysisVersion: string; semanticProfile: string; provenance: SourceProvenance | null; streams: StreamObservation[]; quality: {capabilities: {key:string;state:'available'|'partial'|'missing';reason:string;samples:number;total:number}[]}; issues: Issue[]; }
export type AnalysisResult = (Report & {status:'partial';combat:CombatFacts}) | (Report & {status:'blocked'});
export interface Inspection {resultSchema:'cs2dak-inspect/1';provenance:SourceProvenance|null;mapName:string|null;tickrate:number|null;streams:StreamObservation[];issues:Issue[];}
export function initialize(input?: BufferSource | WebAssembly.Module | URL | RequestInfo): Promise<void>;
export function analyze(bytes: Uint8Array, request?: Request): AnalysisResult;
export function inspect(bytes: Uint8Array): Inspection;
export type Team = 'teamA' | 'teamB';
export type Side = 't' | 'ct';
export type Economy = 'pistol' | 'eco' | 'semi' | 'force' | 'full';
export interface MatchObservation { mapName: string; tickRateHz: number; teamAName: string|null; teamBName: string|null; teamAScore:number; teamBScore:number; }
export interface PlayerObservation {steamId64:string; name:string; team:Team;}
export interface RoundObservation {
  sourceRoundNumber:number; startTick:number; freezeEndTick:number; resultTick:number;
  teamASide:Side;teamBSide:Side;teamAScoreBefore:number;teamBScoreBefore:number;
  teamAEconomy:Economy|null;teamBEconomy:Economy|null;winner:Team;winnerSide:Side;
}
export interface KillFact {reference:SourceRef;killerIndex:number|null;victimIndex:number;assisterIndex:number|null;flashAssisterIndex:number|null;headshot:boolean;rawWeapon:string;enemyKill:boolean;tradeKill:boolean;tradedDeath:boolean;}
export interface TradeFact {tradeKill:SourceRef;teammateDeath:SourceRef;}
export interface OpeningFact {kill:SourceRef;killerIndex:number;victimIndex:number;}
export interface CombatFacts {
  factsSchema:'cs2dak-combat-facts/1'; playerRounds:PlayerRoundFact[];
  match:MatchObservation;players:PlayerObservation[];rounds:RoundObservation[];kills:KillFact[];trades:TradeFact[];openings:OpeningFact[];
}
