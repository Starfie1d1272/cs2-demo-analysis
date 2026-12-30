//! Narrow observed combat input. This is an analysis-domain view, not a ZIP schema
//! or a second DemoPackage. The official CS2DF reader supplies the wire rows.
//! All indices are into the selected players/rounds/kills in original source order.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Team {
    #[serde(rename = "teamA")]
    A,
    #[serde(rename = "teamB")]
    B,
}

impl Team {
    pub const fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    T,
    Ct,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Economy {
    Pistol,
    Eco,
    Semi,
    Force,
    Full,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceProvenance {
    pub schema_version: String,
    /// Exact manifest tool names, absent for caller-provided combat observations.
    pub exporter_name: Option<String>,
    pub exporter_version: String,
    pub parser_name: Option<String>,
    pub parser_version: String,
    /// Exact manifest exportedAt spelling; never the analysis time or a guessed timestamp.
    pub exported_at: Option<String>,
    /// Hash of the exact archive bytes, if calculated by the file host.
    pub archive_sha256: Option<String>,
    /// CS2DF manifest's declaration, not proof that the original DEM was verified.
    pub declared_demo_sha256: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MatchObservation {
    pub map_name: String,
    pub tick_rate_hz: u32,
    pub team_a_name: Option<String>,
    pub team_b_name: Option<String>,
    pub team_a_score: u32,
    pub team_b_score: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlayerObservation {
    pub steam_id64: String,
    pub name: String,
    pub team: Team,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RoundObservation {
    pub source_round_number: u32,
    pub start_tick: u64,
    pub freeze_end_tick: u64,
    /// Exact CS2DF endTick (winner determination), not the ordinary event-window ceiling.
    pub result_tick: u64,
    /// Exact source endReason spelling, if the caller supplied an observation.
    pub end_reason: Option<String>,
    pub team_a_side: Side,
    pub team_b_side: Side,
    pub team_a_score_before: u32,
    pub team_b_score_before: u32,
    pub team_a_economy: Option<Economy>,
    pub team_b_economy: Option<Economy>,
    pub winner: Team,
    pub winner_side: Side,
}

impl RoundObservation {
    pub const fn side(&self, team: Team) -> Side {
        match team {
            Team::A => self.team_a_side,
            Team::B => self.team_b_side,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KillObservation {
    pub source_round_number: u32,
    pub tick: u64,
    pub killer_index: Option<usize>,
    pub victim_index: usize,
    pub assister_index: Option<usize>,
    pub flash_assister_index: Option<usize>,
    pub flash_assist: bool,
    pub headshot: bool,
    /// Exact source spelling. Normalization requires the versioned Game Data rules.
    pub weapon: String,
    /// Exporter observations only; canonical trade membership is computed in facts.
    pub source_trade_kill: bool,
    pub source_trade_death: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CombatInput {
    pub source: SourceProvenance,
    #[serde(rename = "match")]
    pub match_row: MatchObservation,
    pub players: Vec<PlayerObservation>,
    pub rounds: Vec<RoundObservation>,
    pub kills: Vec<KillObservation>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Request {
    Combat,
    Full,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StreamKey {
    Match,
    Players,
    Rounds,
    Kills,
    PlayerStats,
    PlayerEconomies,
    Damages,
    Blinds,
    Bombs,
    Grenades,
    Clutches,
}

pub const COMBAT_STREAMS: &[StreamKey] = &[
    StreamKey::Match,
    StreamKey::Players,
    StreamKey::Rounds,
    StreamKey::Kills,
];
pub const FULL_STREAMS: &[StreamKey] = &[
    StreamKey::Match,
    StreamKey::Players,
    StreamKey::Rounds,
    StreamKey::Kills,
    StreamKey::PlayerStats,
    StreamKey::PlayerEconomies,
    StreamKey::Damages,
    StreamKey::Blinds,
    StreamKey::Bombs,
    StreamKey::Grenades,
    StreamKey::Clutches,
];

#[must_use]
pub const fn required_streams(request: Request) -> &'static [StreamKey] {
    match request {
        Request::Combat => COMBAT_STREAMS,
        Request::Full => FULL_STREAMS,
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StreamState {
    Loaded,
    Unloaded,
    Missing,
    Failed,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StreamObservation {
    pub key: StreamKey,
    pub state: StreamState,
}

impl StreamKey {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Match => "match",
            Self::Players => "players",
            Self::Rounds => "rounds",
            Self::Kills => "kills",
            Self::PlayerStats => "playerStats",
            Self::PlayerEconomies => "playerEconomies",
            Self::Damages => "damages",
            Self::Blinds => "blinds",
            Self::Bombs => "bombs",
            Self::Grenades => "grenades",
            Self::Clutches => "clutches",
        }
    }
}
