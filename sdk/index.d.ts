import type { StatsIdentity, StatsOutcome } from './stats.js';
export type { StatsIdentity, StatsOutcome } from './stats.js';
export type Request = 'combat' | 'full';
export type StreamKey = 'match'|'players'|'rounds'|'kills'|'playerStats'|'playerEconomies'|'damages'|'blinds'|'bombs'|'grenades'|'clutches';
export type StreamState = 'loaded' | 'unloaded' | 'missing' | 'failed';
export interface StreamObservation { key: StreamKey; state: StreamState; }
export interface SourceProvenance {
  schemaVersion: string; exporterName: string | null; exporterVersion: string;
  parserName: string | null; parserVersion: string; exportedAt: string | null;
  archiveSha256: string | null; declaredDemoSha256: string | null;
}
export interface SourceRef { stream: StreamKey; index: number; roundSeq: number; tick?: number; }
export interface Issue { code: string; severity: 'warning' | 'error'; path: string; refs: SourceRef[]; capabilities: string[]; nextAction: string; }
export interface PlayerRoundFact {
  roundSeq: number; sourceRoundNumber: number; playerIndex: number; steamId64: string;
  team: 'teamA' | 'teamB'; side: 't' | 'ct'; teamWonRound: boolean;
  kills: number; deaths: number; assists: number; headshots: number; tradeKills: number;
  tradedDeaths: number; openingDuel: 'none' | 'won' | 'lost'; survived: boolean;
  kast: boolean; kastReasons: ('kill'|'assist'|'survive'|'traded')[];
}
export interface Report { resultSchema: 'cs2dak-analysis/1'; request: Request; analysisVersion: string; semanticProfile: string; provenance: SourceProvenance | null; streams: StreamObservation[]; quality: {capabilities: {key:string;state:'available'|'partial'|'missing';reason:string;samples:number;total:number}[]}; issues: Issue[]; }
export type AnalysisResult = (Report & {status:'ok';request:'full';facts:FullFacts}) | (Report & {status:'partial';combat:CombatFacts}) | (Report & {status:'blocked'});
export interface Inspection {resultSchema:'cs2dak-inspect/1';provenance:SourceProvenance|null;mapName:string|null;tickrate:number|null;streams:StreamObservation[];issues:Issue[];}
export function initialize(input?: ArrayBuffer | ArrayBufferView | string | URL): Promise<void>;
export function requiredStreams(request: Request): readonly StreamKey[];
export interface AnalysisSession { readonly result: AnalysisResult; toStats(identity:StatsIdentity):StatsOutcome; dispose():void; }
export function analyzeSession(bytes:Uint8Array, request?:Request):AnalysisSession;
export function analyze(bytes: Uint8Array, request?: Request): AnalysisResult;
export function inspect(bytes: Uint8Array): Inspection;
export type Team = 'teamA' | 'teamB';
export type Side = 't' | 'ct';
export type Economy = 'pistol' | 'eco' | 'semi' | 'force' | 'full';
export interface MatchObservation { mapName: string; tickRateHz: number; teamAName: string|null; teamBName: string|null; teamAScore:number; teamBScore:number; }
export interface PlayerObservation {steamId64:string; name:string; team:Team;}
export interface RoundObservation {
  sourceRoundNumber:number; startTick:number; freezeEndTick:number; resultTick:number; endReason:string|null;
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
export type AliasSource = 'demo'|'valve'|'short'|'exporter'|'display'|'mechanism';
export type DamageMechanism = 'other'|'he'|'fire';
export type GrenadeType = 'flashbang'|'smoke'|'molotov'|'incendiary'|'hegrenade'|'decoy';
export interface WeaponIdentity {raw:string;weapon:string;canonicalKey:string|null;aliasSource:AliasSource|null;damageMechanism:DamageMechanism|null;}
export interface UtilityFact {
  utilityDamage:number;heDamage:number;fireDamage:number;utilityKills:number;flashAssists:number;
  enemyBlindSeconds:number;teamBlindSeconds:number;enemyBlindVictims:number;
  grenadesThrown:number;flashesThrown:number;heThrows:number;fireThrows:number;smokesThrown:number;decoysThrown:number;
}
export interface EquipmentSample {
  startMoney:number;moneySpent:number;equipmentValue:number;economyType:Economy;
  hasArmor:boolean;hasHelmet:boolean;hasDefuseKit:boolean;primaryWeapon:WeaponIdentity|null;
  secondaryWeapon:WeaponIdentity|null;grenadeCount:number;grenades:GrenadeType[]|null;
}
export interface ClutchFact {reference:SourceRef;opponentCount:number;won:boolean;survived:boolean;killCount:number;}
export interface FullPlayerRoundFact {
  roundSeq:number;playerIndex:number;damage:number;utility:UtilityFact;equipment:EquipmentSample|null;
  economyVsFull:boolean|null;clutch:ClutchFact|null;plants:number;defuses:number;combatDeaths:number;bombDeaths:number;evidenceRefs:SourceRef[];
}
export interface PlayerWeaponFact {
  playerIndex:number;weapon:string;rawAliases:WeaponIdentity[];kills:number;headshotKills:number;tradeKills:number;
  noScopeKills:number;throughSmokeKills:number;wallbangKills:number;penetratedObjects:number;evidenceRefs:SourceRef[];
}
export interface PlayerRoundWeaponFact extends PlayerWeaponFact {roundSeq:number;}
export interface DamageAttribution {roundSeq:number;playerIndex:number;weapon:WeaponIdentity;healthDamage:number;evidenceRefs:SourceRef[];}
export interface RichKillFact {
  reference:SourceRef;weapon:WeaponIdentity;killerActiveWeapon:WeaponIdentity|null;victimActiveWeapon:WeaponIdentity|null;
  killerBlinded:boolean|null;noScope:boolean;throughSmoke:boolean;penetratedObjects:number;
}
export type BombEventKind = 'plant_begin'|'plant_abort'|'planted'|'defuse_begin'|'defuse_abort'|'defused'|'exploded'|'dropped'|'picked_up';
export interface ObjectiveFact {reference:SourceRef;type:BombEventKind;actorIndex:number|null;site:string|null;}
export interface ManStateFact {reference:SourceRef;teamABefore:number;teamBBefore:number;teamAAlive:number;teamBAlive:number;}
export interface ManAdvantageFact {reference:SourceRef;team:Team;ownAlive:number;opponentAlive:number;won:boolean;}
export interface FullFacts {
  factsSchema:'cs2dak-full-facts/1';gameDataSnapshotId:string;gameDataRevision:string;combat:CombatFacts;
  playerRounds:FullPlayerRoundFact[];playerWeapons:PlayerWeaponFact[];playerRoundWeapons:PlayerRoundWeaponFact[];
  damageAttributions:DamageAttribution[];richKills:RichKillFact[];objectives:ObjectiveFact[];manStates:ManStateFact[];manAdvantage:ManAdvantageFact[];
}
