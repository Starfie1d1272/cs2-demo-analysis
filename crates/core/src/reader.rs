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
        exporter_name: Some(m.exporter.name.clone()),
        exporter_version: m.exporter.version.clone(),
        parser_name: Some(m.parser.name.clone()),
        parser_version: m.parser.version.clone(),
        exported_at: Some(m.exported_at.clone()),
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
        wire::Phase::Read => IssueCode::StreamRead,
        wire::Phase::Decode => IssueCode::StreamDecode,
        wire::Phase::Validate => IssueCode::StreamValidation,
    };
    // Only controlled keys, never a path, raw row or host error.
    let key = if FULL_STREAMS.iter().any(|k| k.as_str() == e.key) || e.key == "manifest" {
        e.key.as_str()
    } else {
        "archive"
    };
    let caps: &[CapabilityKey] = match key {
        "damages" => &[
            CapabilityKey::Damage,
            CapabilityKey::Utility,
            CapabilityKey::Stats,
        ],
        "playerEconomies" => &[
            CapabilityKey::Economy,
            CapabilityKey::Equipment,
            CapabilityKey::Stats,
        ],
        "playerStats" => &[CapabilityKey::Stats],
        "blinds" | "grenades" => &[CapabilityKey::Utility, CapabilityKey::Stats],
        "bombs" => &[CapabilityKey::Objectives, CapabilityKey::Stats],
        "clutches" => &[CapabilityKey::Clutches, CapabilityKey::Stats],
        _ => &[CapabilityKey::Combat, CapabilityKey::Stats],
    };
    let mut issue = Issue::error(code, key, vec![]);
    issue.capabilities = caps.to_vec();
    issue
}

fn blocked(
    request: Request,
    provenance: Option<SourceProvenance>,
    streams: Vec<StreamObservation>,
    issue: Issue,
    forward_minor: bool,
) -> AnalysisResult {
    let mut issues = vec![issue];
    if forward_minor {
        issues.push(forward_minor_issue("source.schemaVersion"));
    }
    AnalysisResult::Blocked {
        report: Report {
            result_schema: RESULT_SCHEMA,
            request,
            analysis_version: ANALYSIS_VERSION,
            semantic_profile: SEMANTIC_PROFILE,
            provenance,
            streams,
            quality: empty_quality(),
            issues,
        },
    }
}

pub fn unavailable(request: Request) -> AnalysisResult {
    blocked(
        request,
        None,
        vec![],
        Issue::error(IssueCode::InputUnavailable, "archive", vec![]),
        false,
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
fn checked_tickrate(v: i64, path: &str) -> Result<u32, Issue> {
    u32::try_from(v)
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| Issue::error(IssueCode::TickrateInvalid, path, vec![]))
}

fn number<T: TryFrom<i64>>(v: i64, path: &str) -> Result<T, Issue> {
    if v > MAX_SAFE_INTEGER as i64 {
        return Err(Issue::error(IssueCode::StreamInvalid, path, vec![]));
    }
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
        tick_rate_hz: checked_tickrate(m.tickrate, "match.tickrate")?,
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
                end_reason: Some(r.end_reason.clone()),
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

/// Analyze once with the built-in versioned Game Data snapshot for full requests.
pub fn analyze_zip(bytes: &[u8], request: Request) -> AnalysisResult {
    analyze_zip_with_rules(bytes, request, None)
}

/// Analyze once into an opaque trusted session for identity rebinding.
/// The session owns the result value, not ZIP bytes or a reader.
pub fn analyze_session(bytes: &[u8], request: Request) -> crate::AnalysisSession {
    crate::AnalysisSession {
        result: analyze_zip(bytes, request),
    }
}

/// Callers may explicitly provide a versioned rules snapshot instead of the
/// embedded default. Combat never evaluates rules or reads noncombat streams.
pub fn analyze_zip_with_rules(
    bytes: &[u8],
    request: Request,
    rules: Option<&crate::full::ResolvedRules>,
) -> AnalysisResult {
    let mut package = match wire::DemoPackage::from_bytes(bytes, wire::ReadLimits::default()) {
        Ok(p) => p,
        Err(e) => return blocked(request, None, vec![], wire_issue(&e), false),
    };
    let source = provenance(package.manifest(), archive_hash(bytes));
    let forward_minor = package.is_forward_minor();
    if let Err(issue) = checked_tickrate(package.manifest().tickrate, "manifest.tickrate") {
        return blocked(
            request,
            Some(source),
            streams(&package),
            issue,
            forward_minor,
        );
    }
    let rows = match package.read_combat() {
        Ok(v) => v,
        Err(e) => {
            return blocked(
                request,
                Some(source),
                streams(&package),
                wire_issue(&e),
                forward_minor,
            );
        }
    };
    if let Err(e) = rows.validate(package.manifest()) {
        return blocked(
            request,
            Some(source),
            streams(&package),
            wire_issue(&e),
            forward_minor,
        );
    }
    let input = match combat_input(source.clone(), &rows) {
        Ok(i) => i,
        Err(issue) => {
            return blocked(
                request,
                Some(source),
                streams(&package),
                issue,
                forward_minor,
            );
        }
    };
    let (mut report, combat) = match analyze_combat(&input, request) {
        AnalysisResult::Partial { report, combat } => (report, combat),
        AnalysisResult::Blocked { mut report } => {
            report.streams = streams(&package);
            return AnalysisResult::Blocked { report };
        }
        AnalysisResult::Ok { .. } => unreachable!("combat never creates a full result"),
    };
    report.streams = streams(&package);
    if request == Request::Combat || forward_minor {
        return AnalysisResult::Partial { report, combat };
    }
    // The pure combat entrypoint deliberately reports that full was not
    // evaluated. This path actually attempts full; replace that placeholder.
    report
        .issues
        .retain(|i| i.code != IssueCode::FullNotEvaluated);

    // The same selective reader and original combat rows are reused. All seven
    // remaining streams are attempted once, even when one fails, to preserve
    // actual per-stream observations under the reader's shared limits.
    let mut errors = Vec::new();
    macro_rules! read {
        ($method:ident) => {
            match package.$method() {
                Ok(v) => Some(v),
                Err(e) => {
                    errors.push(wire_issue(&e));
                    None
                }
            }
        };
    }
    let damages = read!(read_damages);
    let player_economies = read!(read_player_economies);
    let player_stats = read!(read_player_stats);
    let blinds = read!(read_blinds);
    let bombs = read!(read_bombs);
    let grenades = read!(read_grenades);
    let clutches = read!(read_clutches);
    report.streams = streams(&package);
    let (
        Some(damages),
        Some(player_economies),
        Some(player_stats),
        Some(blinds),
        Some(bombs),
        Some(grenades),
        Some(clutches),
    ) = (
        damages,
        player_economies,
        player_stats,
        blinds,
        bombs,
        grenades,
        clutches,
    )
    else {
        full_failure(&mut report, errors);
        return AnalysisResult::Partial { report, combat };
    };
    let full = wire::FullStreams {
        core: wire::CoreStreams {
            match_row: rows.match_row,
            players: rows.players,
            rounds: rows.rounds,
            kills: rows.kills,
            damages,
            player_economies,
        },
        player_stats,
        blinds,
        bombs,
        grenades,
        clutches,
    };
    if let Err(e) = full.validate(package.manifest()) {
        full_failure(&mut report, vec![wire_issue(&e)]);
        return AnalysisResult::Partial { report, combat };
    }
    let built_in;
    let rules = match rules {
        Some(r) => r,
        None => {
            built_in = match crate::rules::built_in_rules() {
                Ok(r) => r,
                Err(_) => {
                    full_failure(
                        &mut report,
                        vec![Issue {
                            code: IssueCode::FullObservationInvalid,
                            severity: Severity::Error,
                            path: "gameData".into(),
                            refs: vec![],
                            capabilities: vec![
                                CapabilityKey::Utility,
                                CapabilityKey::Equipment,
                                CapabilityKey::Weapons,
                                CapabilityKey::Stats,
                            ],
                            next_action: "Provide the pinned versioned Game Data rules.",
                        }],
                    );
                    return AnalysisResult::Partial { report, combat };
                }
            };
            &built_in
        }
    };
    let derived = crate::full::derive_full(&combat, &full, rules);
    for capability in derived.capabilities {
        if let Some(old) = report
            .quality
            .capabilities
            .iter_mut()
            .find(|c| c.key == capability.key)
        {
            *old = capability;
        }
    }
    report.issues.extend(derived.issues);
    match derived.facts {
        Some(facts) => AnalysisResult::Ok {
            report,
            facts: Box::new(facts),
        },
        None => {
            // Only combat is returned in the partial union. Observed stream
            // coverage does not make withheld full-domain facts consumable.
            for cap in &mut report.quality.capabilities {
                if cap.key != CapabilityKey::Combat {
                    cap.state = CapabilityState::Missing;
                    cap.reason = "full_facts_unavailable";
                    cap.samples = 0;
                }
            }
            AnalysisResult::Partial { report, combat }
        }
    }
}

fn full_failure(report: &mut Report, errors: Vec<Issue>) {
    // Loaded is a reader observation, not a claim of validated full facts.
    // Unchecked noncombat capabilities remain unavailable. Preserve trusted
    // combat and identify only the capabilities actually affected by each error.
    for cap in &mut report.quality.capabilities {
        if cap.key == CapabilityKey::Combat {
            continue;
        }
        cap.state = CapabilityState::Missing;
        cap.reason = if errors.iter().any(|e| e.capabilities.contains(&cap.key)) {
            "invalid_observation"
        } else {
            "full_validation_incomplete"
        };
        cap.samples = 0;
    }
    report.issues.extend(errors);
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub result_schema: &'static str,
    pub provenance: Option<SourceProvenance>,
    pub map_name: Option<String>,
    pub tickrate: Option<u32>,
    pub streams: Vec<StreamObservation>,
    pub issues: Vec<Issue>,
}

/// Inspect only the manifest/directory. "Unloaded" never implies validated rows.
pub fn inspect_zip(bytes: &[u8]) -> Inspection {
    match wire::DemoPackage::from_bytes(bytes, wire::ReadLimits::default()) {
        Ok(p) => {
            let mut issues = Vec::new();
            let tickrate = match checked_tickrate(p.manifest().tickrate, "manifest.tickrate") {
                Ok(n) => Some(n),
                Err(issue) => {
                    issues.push(issue);
                    None
                }
            };
            if p.is_forward_minor() {
                issues.push(forward_minor_issue("manifest.schemaVersion"));
            }
            Inspection {
                result_schema: "cs2dak-inspect/1",
                provenance: Some(provenance(p.manifest(), archive_hash(bytes))),
                map_name: Some(p.manifest().map_name.clone()),
                tickrate,
                streams: streams(&p),
                issues,
            }
        }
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
