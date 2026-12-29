//! The only ZIP/wire adapter: the official CS2DF reader supplies validated rows.
use crate::{
    ANALYSIS_VERSION, AnalysisResult, RESULT_SCHEMA, Report, SEMANTIC_PROFILE, analyze_combat,
};
use crate::{input::*, quality::*};
use cs2df_reader as wire;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Seek};
fn archive_hash(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    Sha256::digest(bytes)
        .iter()
        .flat_map(|&b| {
            [
                char::from(HEX[(b >> 4) as usize]),
                char::from(HEX[(b & 15) as usize]),
            ]
        })
        .collect()
}

pub fn max_archive_bytes() -> u64 {
    wire::ReadLimits::default().max_archive_bytes
}

fn provenance(m: &wire::Manifest, archive_sha256: String) -> SourceProvenance {
    SourceProvenance {
        schema_version: m.schema_version.clone(),
        exporter_version: m.exporter.version.clone(),
        parser_version: m.parser.version.clone(),
        archive_sha256: Some(archive_sha256),
        declared_demo_sha256: m.demo.hash.clone(),
    }
}

fn streams<R: Read + Seek>(p: &wire::DemoPackage<R>) -> Vec<StreamObservation> {
    FULL_STREAMS
        .iter()
        .map(|&key| StreamObservation {
            key,
            state: match p.status(key.as_str()) {
                Some(wire::StreamStatus::Loaded) => StreamState::Loaded,
                Some(wire::StreamStatus::Failed) => StreamState::Failed,
                Some(wire::StreamStatus::Unloaded) => StreamState::Unloaded,
                _ => StreamState::Missing,
            },
        })
        .collect()
}

fn empty_quality() -> Quality {
    Quality {
        capabilities: [
            CapabilityKey::Combat,
            CapabilityKey::Damage,
            CapabilityKey::Utility,
            CapabilityKey::Economy,
            CapabilityKey::Equipment,
            CapabilityKey::Clutches,
            CapabilityKey::Objectives,
            CapabilityKey::Weapons,
            CapabilityKey::RichKills,
            CapabilityKey::Stats,
        ]
        .into_iter()
        .map(|key| Capability {
            key,
            state: CapabilityState::Missing,
            reason: "input_untrusted",
            samples: 0,
            total: 0,
        })
        .collect(),
    }
}

fn wire_issue(e: &wire::ReaderError) -> Issue {
    let code = match e.phase {
        wire::Phase::UnsupportedVersion => IssueCode::UnsupportedSchema,
        wire::Phase::Missing => IssueCode::StreamMissing,
        wire::Phase::Limit => IssueCode::InputLimit,
        wire::Phase::Archive => IssueCode::InputUnavailable,
        _ => IssueCode::StreamInvalid,
    };
    // Only controlled keys, never a path, raw row or host error.
    let key = if FULL_STREAMS.iter().any(|k| k.as_str() == e.key) {
        e.key.as_str()
    } else {
        "archive"
    };
    Issue::error(code, key, vec![])
}

fn blocked(
    request: Request,
    provenance: Option<SourceProvenance>,
    streams: Vec<StreamObservation>,
    issue: Issue,
) -> AnalysisResult {
    AnalysisResult::Blocked {
        report: Report {
            result_schema: RESULT_SCHEMA,
            request,
            analysis_version: ANALYSIS_VERSION,
            semantic_profile: SEMANTIC_PROFILE,
            provenance,
            streams,
            quality: empty_quality(),
            issues: vec![issue],
        },
    }
}

pub fn unavailable(request: Request) -> AnalysisResult {
    blocked(
        request,
        None,
        vec![],
        Issue::error(IssueCode::InputUnavailable, "archive", vec![]),
    )
}

fn team(v: wire::TeamKey) -> Team {
    match v {
        wire::TeamKey::TeamA => Team::A,
        wire::TeamKey::TeamB => Team::B,
    }
}
fn side(v: wire::Side) -> Side {
    match v {
        wire::Side::T => Side::T,
        wire::Side::Ct => Side::Ct,
    }
}
fn economy(v: wire::EconomyType) -> Economy {
    match v {
        wire::EconomyType::Pistol => Economy::Pistol,
        wire::EconomyType::Eco => Economy::Eco,
        wire::EconomyType::Semi => Economy::Semi,
        wire::EconomyType::Force => Economy::Force,
        wire::EconomyType::Full => Economy::Full,
    }
}
fn number<T: TryFrom<i64>>(v: i64, path: &str) -> Result<T, Issue> {
    T::try_from(v).map_err(|_| Issue::error(IssueCode::StreamInvalid, path, vec![]))
}

/// Public narrow conversion seam, shared by combat and later full derivation.
pub fn combat_input(
    source: SourceProvenance,
    rows: &wire::CombatStreams,
) -> Result<CombatInput, Issue> {
    let m = &rows.match_row;
    let match_row = MatchObservation {
        map_name: m.map_name.clone(),
        tick_rate_hz: number(m.tickrate, "match.tickrate")?,
        team_a_name: m.team_a.name.clone(),
        team_b_name: m.team_b.name.clone(),
        team_a_score: number(m.team_a.score, "match.teamA.score")?,
        team_b_score: number(m.team_b.score, "match.teamB.score")?,
    };
    let players = rows
        .players
        .iter()
        .map(|p| PlayerObservation {
            steam_id64: p.steam_id64.clone(),
            name: p.name.clone(),
            team: team(p.team_key),
        })
        .collect();
    let rounds = rows
        .rounds
        .iter()
        .map(|r| {
            Ok(RoundObservation {
                source_round_number: number(r.round_number, "rounds.roundNumber")?,
                start_tick: number(r.start_tick, "rounds.startTick")?,
                freeze_end_tick: number(r.freeze_end_tick, "rounds.freezeEndTick")?,
                result_tick: number(r.end_tick, "rounds.endTick")?,
                team_a_side: side(r.team_a_side),
                team_b_side: side(r.team_b_side),
                team_a_score_before: number(r.team_a_score_before, "rounds.teamAScoreBefore")?,
                team_b_score_before: number(r.team_b_score_before, "rounds.teamBScoreBefore")?,
                team_a_economy: Some(economy(r.team_a_economy)),
                team_b_economy: Some(economy(r.team_b_economy)),
                winner: team(r.winner_team_key),
                winner_side: side(r.winner_side),
            })
        })
        .collect::<Result<Vec<_>, Issue>>()?;
    let kills = rows
        .kills
        .iter()
        .map(|k| {
            Ok(KillObservation {
                source_round_number: number(k.round_number, "kills.roundNumber")?,
                tick: number(k.tick, "kills.tick")?,
                killer_index: k.killer_index,
                victim_index: k.victim_index,
                assister_index: k.assister_index,
                flash_assister_index: k.flash_assister_index,
                flash_assist: k.flash_assist,
                headshot: k.headshot,
                weapon: k.weapon.clone(),
                source_trade_kill: k.trade_kill,
                source_trade_death: k.trade_death,
            })
        })
        .collect::<Result<Vec<_>, Issue>>()?;
    Ok(CombatInput {
        source,
        match_row,
        players,
        rounds,
        kills,
    })
}

pub fn analyze_zip(bytes: &[u8], request: Request) -> AnalysisResult {
    let mut package = match wire::DemoPackage::from_bytes(bytes, wire::ReadLimits::default()) {
        Ok(p) => p,
        Err(e) => return blocked(request, None, vec![], wire_issue(&e)),
    };
    let source = provenance(package.manifest(), archive_hash(bytes));
    let rows = match package.read_combat() {
        Ok(v) => v,
        Err(e) => return blocked(request, Some(source), streams(&package), wire_issue(&e)),
    };
    if let Err(e) = rows.validate(package.manifest()) {
        return blocked(request, Some(source), streams(&package), wire_issue(&e));
    }
    let input = match combat_input(source.clone(), &rows) {
        Ok(i) => i,
        Err(issue) => return blocked(request, Some(source), streams(&package), issue),
    };
    let mut result = analyze_combat(&input, request);
    match &mut result {
        AnalysisResult::Partial { report, .. } | AnalysisResult::Blocked { report } => {
            report.streams = streams(&package)
        }
    }
    result
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub result_schema: &'static str,
    pub provenance: Option<SourceProvenance>,
    pub map_name: Option<String>,
    pub tickrate: Option<i64>,
    pub streams: Vec<StreamObservation>,
    pub issues: Vec<Issue>,
}

/// Inspect only the manifest/directory. "Unloaded" never implies validated rows.
pub fn inspect_zip(bytes: &[u8]) -> Inspection {
    match wire::DemoPackage::from_bytes(bytes, wire::ReadLimits::default()) {
        Ok(p) => Inspection {
            result_schema: "cs2dak-inspect/1",
            provenance: Some(provenance(p.manifest(), archive_hash(bytes))),
            map_name: Some(p.manifest().map_name.clone()),
            tickrate: Some(p.manifest().tickrate),
            streams: streams(&p),
            issues: vec![],
        },
        Err(e) => Inspection {
            result_schema: "cs2dak-inspect/1",
            provenance: None,
            map_name: None,
            tickrate: None,
            streams: vec![],
            issues: vec![wire_issue(&e)],
        },
    }
}
