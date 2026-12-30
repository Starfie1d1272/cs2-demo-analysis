//! Domain quality; format/schema validation remains with CS2DF.
use crate::input::{CombatInput, StreamKey, Team};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceRef {
    pub stream: StreamKey,
    pub index: usize,
    pub round_seq: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tick: Option<u64>,
}

impl SourceRef {
    pub const fn kill(index: usize, round_seq: u32, tick: u64) -> Self {
        Self {
            stream: StreamKey::Kills,
            index,
            round_seq,
            tick: Some(tick),
        }
    }
    pub const fn round(index: usize, round_seq: u32, tick: u64) -> Self {
        Self {
            stream: StreamKey::Rounds,
            index,
            round_seq,
            tick: Some(tick),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IssueCode {
    UnsupportedSchema,
    ForwardMinor,
    InvalidSourceHash,
    TickrateInvalid,
    PlayerIdentityUntrusted,
    RoundResultsUntrusted,
    EventOutsideWindow,
    InvalidPlayerReference,
    DuplicateDeath,
    FlashAssistConflict,
    SourceTradeFlagMismatch,
    FullNotEvaluated,
    InputUnavailable,
    InputLimit,
    StreamMissing,
    StreamInvalid,
    StreamRead,
    StreamDecode,
    StreamValidation,
    UnknownItemAlias,
    EconomySampleConflict,
    EconomySampleMissing,
    EconomyClassificationConflict,
    PlayerStatsCoverage,
    ObjectiveSequence,
    ClutchConflict,
    FullObservationInvalid,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CapabilityKey {
    Combat,
    Damage,
    Utility,
    Economy,
    Equipment,
    Clutches,
    Objectives,
    Weapons,
    RichKills,
    Stats,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CapabilityState {
    Available,
    Partial,
    Missing,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Capability {
    pub key: CapabilityKey,
    pub state: CapabilityState,
    pub reason: &'static str,
    pub samples: usize,
    pub total: usize,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub code: IssueCode,
    pub severity: Severity,
    pub path: String,
    pub refs: Vec<SourceRef>,
    pub capabilities: Vec<CapabilityKey>,
    pub next_action: &'static str,
}

impl Issue {
    pub fn error(code: IssueCode, path: impl Into<String>, refs: Vec<SourceRef>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            path: path.into(),
            refs,
            capabilities: vec![CapabilityKey::Combat, CapabilityKey::Stats],
            next_action: "Verify or re-export the source with the official reader.",
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Quality {
    pub capabilities: Vec<Capability>,
}

pub const MAX_PLAYER_ROUND_FACTS: usize = 100_000;
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

pub fn combat_quality(input: &CombatInput, trusted: bool, full_requested: bool) -> Quality {
    let count = if trusted {
        input.players.len().saturating_mul(input.rounds.len())
    } else {
        0
    };
    let total = input.players.len().saturating_mul(input.rounds.len());
    let mut capabilities = vec![Capability {
        key: CapabilityKey::Combat,
        state: if trusted {
            CapabilityState::Available
        } else {
            CapabilityState::Missing
        },
        reason: if trusted {
            "checked"
        } else {
            "input_untrusted"
        },
        samples: count,
        total,
    }];
    for key in [
        CapabilityKey::Damage,
        CapabilityKey::Utility,
        CapabilityKey::Economy,
        CapabilityKey::Equipment,
        CapabilityKey::Clutches,
        CapabilityKey::Objectives,
        CapabilityKey::Weapons,
        CapabilityKey::RichKills,
        CapabilityKey::Stats,
    ] {
        capabilities.push(Capability {
            key,
            state: CapabilityState::Missing,
            reason: if full_requested {
                "full_not_evaluated"
            } else {
                "not_requested"
            },
            samples: 0,
            total: 0,
        });
    }
    Quality { capabilities }
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn valid_player(id: &str) -> bool {
    id.len() == 17 && id.bytes().all(|b| b.is_ascii_digit()) && !id.bytes().all(|b| b == b'0')
}

pub(crate) fn forward_minor_issue(path: &str) -> Issue {
    Issue {
        code: IssueCode::ForwardMinor,
        severity: Severity::Warning,
        path: path.into(),
        refs: vec![],
        capabilities: vec![CapabilityKey::Stats],
        next_action: "Only known combat fields can be evaluated; use a supported format minor for full facts.",
    }
}

pub fn validate_combat(input: &CombatInput) -> Vec<Issue> {
    let mut issues = Vec::new();
    let minor = input
        .source
        .schema_version
        .strip_prefix("cs2-demo-format/3.")
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u32>().ok());
    if minor.is_some_and(|m| m > 2) {
        issues.push(forward_minor_issue("source.schemaVersion"));
    }
    let mut push = |code, path, refs| issues.push(Issue::error(code, path, refs));
    if minor.is_none() {
        push(
            IssueCode::UnsupportedSchema,
            "source.schemaVersion".into(),
            vec![],
        );
    }
    for (key, hash) in [
        ("source.archiveSha256", &input.source.archive_sha256),
        (
            "source.declaredDemoSha256",
            &input.source.declared_demo_sha256,
        ),
    ] {
        if hash.as_deref().is_some_and(|s| !valid_hash(s)) {
            push(IssueCode::InvalidSourceHash, key.into(), vec![]);
        }
    }
    if input.match_row.tick_rate_hz == 0 {
        push(
            IssueCode::TickrateInvalid,
            "match.tickRateHz".into(),
            vec![],
        );
    }
    if input
        .players
        .len()
        .checked_mul(input.rounds.len())
        .is_none_or(|n| n > MAX_PLAYER_ROUND_FACTS)
    {
        push(IssueCode::InputLimit, "playerRounds".into(), vec![]);
    }
    let mut ids = HashSet::new();
    if ![Team::A, Team::B]
        .iter()
        .all(|team| input.players.iter().any(|p| p.team == *team))
    {
        push(IssueCode::PlayerIdentityUntrusted, "players".into(), vec![]);
    }
    for (index, player) in input.players.iter().enumerate() {
        if !valid_player(&player.steam_id64) || !ids.insert(player.steam_id64.as_str()) {
            push(
                IssueCode::PlayerIdentityUntrusted,
                format!("players[{index}].steamId64"),
                vec![],
            );
        }
    }

    if input.rounds.is_empty() {
        push(IssueCode::RoundResultsUntrusted, "rounds".into(), vec![]);
    }
    let mut score = [0u32; 2];
    for (i, round) in input.rounds.iter().enumerate() {
        let valid = round.source_round_number == (i as u32 + 1)
            && round.result_tick <= MAX_SAFE_INTEGER
            && round.start_tick <= round.freeze_end_tick
            && round.freeze_end_tick <= round.result_tick
            && round.team_a_side != round.team_b_side
            && round.side(round.winner) == round.winner_side
            && [round.team_a_score_before, round.team_b_score_before] == score
            && input
                .rounds
                .get(i + 1)
                .is_none_or(|next| round.result_tick < next.start_tick);
        if !valid {
            push(
                IssueCode::RoundResultsUntrusted,
                format!("rounds[{i}]"),
                vec![SourceRef::round(
                    i,
                    round.source_round_number,
                    round.result_tick,
                )],
            );
        }
        score[round.winner.index()] += 1;
    }
    if score != [input.match_row.team_a_score, input.match_row.team_b_score] {
        push(
            IssueCode::RoundResultsUntrusted,
            "match.score".into(),
            vec![],
        );
    }
    let mut seen_deaths = HashSet::new();
    for (i, kill) in input.kills.iter().enumerate() {
        let reference = SourceRef::kill(i, kill.source_round_number, kill.tick);
        let round_index = kill.source_round_number.checked_sub(1).map(|n| n as usize);
        let valid_window = round_index
            .and_then(|n| input.rounds.get(n).map(|r| (n, r)))
            .is_some_and(|(n, r)| {
                kill.source_round_number == r.source_round_number
                    && kill.tick <= MAX_SAFE_INTEGER
                    && kill.tick >= r.freeze_end_tick
                    && match input.rounds.get(n + 1) {
                        Some(next) => kill.tick < next.start_tick,
                        None => kill.tick <= r.result_tick,
                    }
            });
        if !valid_window {
            push(
                IssueCode::EventOutsideWindow,
                format!("kills[{i}].tick"),
                vec![reference],
            );
        }
        for (field, index) in [
            ("victimIndex", Some(kill.victim_index)),
            ("killerIndex", kill.killer_index),
            ("assisterIndex", kill.assister_index),
            ("flashAssisterIndex", kill.flash_assister_index),
        ] {
            if index.is_some_and(|n| n >= input.players.len()) {
                push(
                    IssueCode::InvalidPlayerReference,
                    format!("kills[{i}].{field}"),
                    vec![reference],
                );
            }
        }
        if !seen_deaths.insert((kill.source_round_number, kill.victim_index)) {
            push(
                IssueCode::DuplicateDeath,
                format!("kills[{i}].victimIndex"),
                vec![reference],
            );
        }
        if kill.flash_assist != kill.flash_assister_index.is_some()
            || kill
                .flash_assister_index
                .is_some_and(|a| Some(a) != kill.assister_index)
        {
            push(
                IssueCode::FlashAssistConflict,
                format!("kills[{i}].flashAssisterIndex"),
                vec![reference],
            );
        }
    }
    issues
}
