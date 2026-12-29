//! Projection to the published @cs2-toolkit/stats 1.0.0 input contracts.
//! This adapter maps frozen facts and caller-confirmed identities. It does not
//! recompute combat, quality, weapon aliases, ratios, ratings or accumulators.
use crate::Report;
use crate::facts::OpeningDuel;
use crate::full::FullFacts;
use crate::input::{Economy, Request, Side, Team};
use crate::quality::{CapabilityKey, CapabilityState, Severity};
use cs2df_reader::BombEventKind;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const STATS_ADAPTER_VERSION: &str = "cs2dak-toolkit-stats/1";
pub const TOOLKIT_STATS_VERSION: &str = "1.0.0";
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TeamEntityKeys {
    pub team_a: String,
    pub team_b: String,
}
impl TeamEntityKeys {
    fn key(&self, team: Team) -> &str {
        match team {
            Team::A => &self.team_a,
            Team::B => &self.team_b,
        }
    }
}

/// External identities, not names or file-derived guesses. Caller maps exactly
/// the observed Steam64 strings to distinct verified player entities.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatsIdentity {
    pub map_key: String,
    pub match_key: String,
    pub team_entity_keys: TeamEntityKeys,
    #[serde(deserialize_with = "unique_player_keys")]
    pub player_entity_keys: BTreeMap<String, String>,
}

fn unique_player_keys<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<String, String>, D::Error> {
    struct Unique;
    impl<'de> serde::de::Visitor<'de> for Unique {
        type Value = BTreeMap<String, String>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a unique observed-player identity map")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, String>()? {
                if out.insert(key, value).is_some() {
                    return Err(serde::de::Error::custom(
                        "duplicate observed player identity key",
                    ));
                }
            }
            Ok(out)
        }
    }
    d.deserialize_map(Unique)
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StatsErrorCode {
    UntrustedFullFacts,
    InvalidIdentity,
    IncompleteProjection,
    InvalidNumericValue,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StatsError {
    pub code: StatsErrorCode,
    pub path: String,
}
impl StatsError {
    pub(crate) fn new(code: StatsErrorCode, path: impl Into<String>) -> Self {
        Self {
            code,
            path: path.into(),
        }
    }
}
impl std::fmt::Display for StatsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.path)
    }
}
impl std::error::Error for StatsError {}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatsProjection {
    pub adapter_version: &'static str,
    pub toolkit_stats_version: &'static str,
    pub tournament: MapRoundFacts,
    pub performance: PerformanceMapFacts,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RoundFact {
    pub round_number: u32,
    pub team_a_economy: Economy,
    pub team_b_economy: Economy,
    pub winner_team_key: Team,
    pub winner_side: Side,
}
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
pub struct WinLossCount {
    pub opportunities: u64,
    pub wins: u64,
}
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct ManAdvantageCounts {
    #[serde(rename = "5v4")]
    pub five_v_four: WinLossCount,
    #[serde(rename = "4v5")]
    pub four_v_five: WinLossCount,
    #[serde(rename = "5v3")]
    pub five_v_three: WinLossCount,
    #[serde(rename = "3v5")]
    pub three_v_five: WinLossCount,
}
impl ManAdvantageCounts {
    fn bucket(&mut self, own: usize, opponent: usize) -> Option<&mut WinLossCount> {
        match (own, opponent) {
            (5, 4) => Some(&mut self.five_v_four),
            (4, 5) => Some(&mut self.four_v_five),
            (5, 3) => Some(&mut self.five_v_three),
            (3, 5) => Some(&mut self.three_v_five),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TeamManAdvantage {
    pub team_a: ManAdvantageCounts,
    pub team_b: ManAdvantageCounts,
}
impl TeamManAdvantage {
    fn team(&mut self, t: Team) -> &mut ManAdvantageCounts {
        match t {
            Team::A => &mut self.team_a,
            Team::B => &mut self.team_b,
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MapRoundFacts {
    pub semantic_profile: &'static str,
    pub analysis_version: &'static str,
    pub map_key: String,
    pub match_key: String,
    pub map_name: String,
    pub team_entity_keys: TeamEntityKeys,
    pub rounds: Vec<RoundFact>,
    pub man_advantage: TeamManAdvantage,
}
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceUtilityFact {
    pub flashes_thrown: u32,
    pub enemy_blind_seconds: f64,
    pub team_blind_seconds: f64,
    pub enemy_blind_victims: u32,
    pub flash_assists: u32,
    pub he_throws: u32,
    pub he_damage: u64,
    pub fire_throws: u32,
    pub fire_damage: u64,
    pub smokes_thrown: u32,
    pub utility_kills: u32,
    pub utility_damage: u64,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceClutchFact {
    pub opponent_count: usize,
    pub won: bool,
}
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerformancePlayerRoundFact {
    pub round_seq: u32,
    pub player_entity_key: String,
    pub team_entity_key: String,
    pub side: Side,
    pub team_won_round: bool,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub damage: u64,
    pub headshots: u32,
    pub survived: bool,
    pub kast: bool,
    pub trade_kills: u32,
    pub traded_deaths: u32,
    pub opening_duel: OpeningDuel,
    pub clutch: Option<PerformanceClutchFact>,
    pub utility: PerformanceUtilityFact,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceObjectiveFact {
    pub round_seq: u32,
    #[serde(rename = "type")]
    pub event_type: &'static str,
    pub player_entity_key: Option<String>,
    pub team_entity_key: Option<String>,
    pub side: Option<Side>,
    pub team_won_round: Option<bool>,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PerformancePlayerWeaponFact {
    pub player_entity_key: String,
    pub team_entity_key: String,
    pub weapon: String,
    pub kills: u32,
    pub headshot_kills: u32,
}
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceMapFacts {
    pub semantic_profile: &'static str,
    pub analysis_version: &'static str,
    pub map_key: String,
    pub match_key: String,
    pub map_name: String,
    pub team_entity_keys: TeamEntityKeys,
    pub player_rounds: Vec<PerformancePlayerRoundFact>,
    pub objectives: Vec<PerformanceObjectiveFact>,
    pub player_weapons: Vec<PerformancePlayerWeaponFact>,
}

fn verify_identity(facts: &FullFacts, identity: &StatsIdentity) -> Result<Vec<String>, StatsError> {
    let fail = |p| StatsError::new(StatsErrorCode::InvalidIdentity, p);
    let meaningful = |s: &str| !s.is_empty() && s.trim() == s;
    if !meaningful(&identity.map_key) || !meaningful(&identity.match_key) {
        return Err(fail("identity.mapKey/matchKey"));
    }
    let teams = &identity.team_entity_keys;
    if !meaningful(&teams.team_a) || !meaningful(&teams.team_b) || teams.team_a == teams.team_b {
        return Err(fail("identity.teamEntityKeys"));
    }
    if identity.player_entity_keys.len() != facts.combat.players.len() {
        return Err(fail("identity.playerEntityKeys.coverage"));
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(facts.combat.players.len());
    for p in &facts.combat.players {
        let key = identity
            .player_entity_keys
            .get(&p.steam_id64)
            .ok_or_else(|| fail("identity.playerEntityKeys.coverage"))?;
        if !meaningful(key) || !seen.insert(key) {
            return Err(fail("identity.playerEntityKeys.unique"));
        }
        out.push(key.clone());
    }
    Ok(out)
}

/// Called by the integrated public `to_stats` only after matching a verified
/// full `AnalysisResult::Ok`. Never construct official Stats from partial rows.
pub(crate) fn derive_stats(
    report: &Report,
    facts: &FullFacts,
    identity: &StatsIdentity,
) -> Result<StatsProjection, StatsError> {
    let required = [
        CapabilityKey::Combat,
        CapabilityKey::Damage,
        CapabilityKey::Utility,
        CapabilityKey::Economy,
        CapabilityKey::Clutches,
        CapabilityKey::Objectives,
        CapabilityKey::Weapons,
        CapabilityKey::Stats,
    ];
    if report.request != Request::Full
        || report.issues.iter().any(|i| i.severity == Severity::Error)
        || required.iter().any(|k| {
            !report
                .quality
                .capabilities
                .iter()
                .any(|c| c.key == *k && c.state == CapabilityState::Available)
        })
    {
        return Err(StatsError::new(
            StatsErrorCode::UntrustedFullFacts,
            "quality",
        ));
    }
    let keys = verify_identity(facts, identity)?;
    let incomplete = |p| StatsError::new(StatsErrorCode::IncompleteProjection, p);
    let bad_num = |p| StatsError::new(StatsErrorCode::InvalidNumericValue, p);
    let combat = &facts.combat;
    let width = combat.players.len();
    let count = combat.rounds.len();
    if width == 0 || count == 0 || combat.match_row.map_name.trim().is_empty() {
        return Err(incomplete("facts.match/rounds/players"));
    }
    let expected = width
        .checked_mul(count)
        .ok_or_else(|| incomplete("facts.playerRounds"))?;
    if combat.player_rounds.len() != expected || facts.player_rounds.len() != expected {
        return Err(incomplete("facts.playerRounds.coverage"));
    }
    let mut rounds = Vec::with_capacity(count);
    for (i, row) in combat.rounds.iter().enumerate() {
        let seq = u32::try_from(i + 1).map_err(|_| bad_num("facts.rounds"))?;
        if row.source_round_number != seq {
            return Err(incomplete("facts.rounds.order"));
        }
        rounds.push(RoundFact {
            round_number: seq,
            team_a_economy: row
                .team_a_economy
                .ok_or_else(|| incomplete("facts.rounds.teamAEconomy"))?,
            team_b_economy: row
                .team_b_economy
                .ok_or_else(|| incomplete("facts.rounds.teamBEconomy"))?,
            winner_team_key: row.winner,
            winner_side: row.winner_side,
        });
    }
    let full_rows: BTreeMap<_, _> = facts
        .player_rounds
        .iter()
        .map(|r| ((r.round_seq, r.player_index), r))
        .collect();
    let combat_rows: BTreeMap<_, _> = combat
        .player_rounds
        .iter()
        .map(|r| ((r.round_seq, r.player_index), r))
        .collect();
    if full_rows.len() != expected || combat_rows.len() != expected {
        return Err(incomplete("facts.playerRounds.duplicates"));
    }
    let mut player_rounds = Vec::with_capacity(expected);
    for seq in 1..=rounds.len() as u32 {
        for (idx, player) in combat.players.iter().enumerate() {
            let c = combat_rows
                .get(&(seq, idx))
                .ok_or_else(|| incomplete("facts.playerRounds.combat"))?;
            let f = full_rows
                .get(&(seq, idx))
                .ok_or_else(|| incomplete("facts.playerRounds.full"))?;
            let r = &combat.rounds[seq as usize - 1];
            if c.team != player.team
                || c.steam_id64 != player.steam_id64
                || c.side != r.side(player.team)
                || c.team_won_round != (r.winner == player.team)
                || c.headshots > c.kills
                || c.trade_kills > c.kills
                || c.traded_deaths > c.deaths
            {
                return Err(incomplete("facts.playerRounds.relation"));
            }
            let u = &f.utility;
            if [f.damage, u.he_damage, u.fire_damage, u.utility_damage]
                .into_iter()
                .any(|n| n > MAX_SAFE_INTEGER)
                || ![u.enemy_blind_seconds, u.team_blind_seconds]
                    .into_iter()
                    .all(|n| n.is_finite() && n >= 0.)
            {
                return Err(bad_num("facts.playerRounds.damage/utility"));
            }
            let clutch = f.clutch.as_ref().map(|c| PerformanceClutchFact {
                opponent_count: c.opponent_count,
                won: c.won,
            });
            if clutch
                .as_ref()
                .is_some_and(|c| !(1..=5).contains(&c.opponent_count))
            {
                return Err(incomplete("facts.playerRounds.clutch"));
            }
            player_rounds.push(PerformancePlayerRoundFact {
                round_seq: seq,
                player_entity_key: keys[idx].clone(),
                team_entity_key: identity.team_entity_keys.key(player.team).to_owned(),
                side: c.side,
                team_won_round: c.team_won_round,
                kills: c.kills,
                deaths: c.deaths,
                assists: c.assists,
                damage: f.damage,
                headshots: c.headshots,
                survived: c.survived,
                kast: c.kast,
                trade_kills: c.trade_kills,
                traded_deaths: c.traded_deaths,
                opening_duel: c.opening_duel,
                clutch,
                utility: PerformanceUtilityFact {
                    flashes_thrown: u.flashes_thrown,
                    enemy_blind_seconds: u.enemy_blind_seconds,
                    team_blind_seconds: u.team_blind_seconds,
                    enemy_blind_victims: u.enemy_blind_victims,
                    flash_assists: u.flash_assists,
                    he_throws: u.he_throws,
                    he_damage: u.he_damage,
                    fire_throws: u.fire_throws,
                    fire_damage: u.fire_damage,
                    smokes_thrown: u.smokes_thrown,
                    utility_kills: u.utility_kills,
                    utility_damage: u.utility_damage,
                },
            });
        }
    }
    let mut man_advantage = TeamManAdvantage::default();
    let mut seen = BTreeSet::new();
    for row in &facts.man_advantage {
        let seq = row.reference.round_seq;
        let r = combat
            .rounds
            .get(
                seq.checked_sub(1)
                    .ok_or_else(|| incomplete("facts.manAdvantage.round"))?
                    as usize,
            )
            .ok_or_else(|| incomplete("facts.manAdvantage.round"))?;
        if row.won != (r.winner == row.team)
            || !seen.insert((seq, row.team.index(), row.own_alive, row.opponent_alive))
        {
            return Err(incomplete("facts.manAdvantage.relation"));
        }
        let bucket = man_advantage
            .team(row.team)
            .bucket(row.own_alive, row.opponent_alive)
            .ok_or_else(|| incomplete("facts.manAdvantage.state"))?;
        bucket.opportunities += 1;
        bucket.wins += u64::from(row.won);
    }
    let mut objectives = Vec::new();
    for row in &facts.objectives {
        let event_type = match row.event_type {
            BombEventKind::Planted => "planted",
            BombEventKind::Defused => "defused",
            _ => continue,
        };
        let seq = row.reference.round_seq;
        let r = combat
            .rounds
            .get(
                seq.checked_sub(1)
                    .ok_or_else(|| incomplete("facts.objectives.round"))? as usize,
            )
            .ok_or_else(|| incomplete("facts.objectives.round"))?;
        let (p, t, side, won) = match row.actor_index {
            None => (None, None, None, None),
            Some(i) => {
                let player = combat
                    .players
                    .get(i)
                    .ok_or_else(|| incomplete("facts.objectives.actor"))?;
                (
                    Some(keys[i].clone()),
                    Some(identity.team_entity_keys.key(player.team).to_owned()),
                    Some(r.side(player.team)),
                    Some(r.winner == player.team),
                )
            }
        };
        objectives.push(PerformanceObjectiveFact {
            round_seq: seq,
            event_type,
            player_entity_key: p,
            team_entity_key: t,
            side,
            team_won_round: won,
        });
    }
    let mut player_weapons = Vec::with_capacity(facts.player_weapons.len());
    let mut weapon_keys = BTreeSet::new();
    for row in &facts.player_weapons {
        let player = combat
            .players
            .get(row.player_index)
            .ok_or_else(|| incomplete("facts.playerWeapons.player"))?;
        if row.weapon.trim().is_empty()
            || row.counts.headshot_kills > row.counts.kills
            || !weapon_keys.insert((row.player_index, row.weapon.as_str()))
        {
            return Err(incomplete("facts.playerWeapons.relation"));
        }
        player_weapons.push(PerformancePlayerWeaponFact {
            player_entity_key: keys[row.player_index].clone(),
            team_entity_key: identity.team_entity_keys.key(player.team).to_owned(),
            weapon: row.weapon.clone(),
            kills: row.counts.kills,
            headshot_kills: row.counts.headshot_kills,
        });
    }
    player_weapons.sort_by(|a, b| {
        a.player_entity_key
            .cmp(&b.player_entity_key)
            .then(a.weapon.cmp(&b.weapon))
    });
    let tournament = MapRoundFacts {
        semantic_profile: report.semantic_profile,
        analysis_version: report.analysis_version,
        map_key: identity.map_key.clone(),
        match_key: identity.match_key.clone(),
        map_name: combat.match_row.map_name.clone(),
        team_entity_keys: identity.team_entity_keys.clone(),
        rounds,
        man_advantage,
    };
    let performance = PerformanceMapFacts {
        semantic_profile: report.semantic_profile,
        analysis_version: report.analysis_version,
        map_key: identity.map_key.clone(),
        match_key: identity.match_key.clone(),
        map_name: combat.match_row.map_name.clone(),
        team_entity_keys: identity.team_entity_keys.clone(),
        player_rounds,
        objectives,
        player_weapons,
    };
    Ok(StatsProjection {
        adapter_version: STATS_ADAPTER_VERSION,
        toolkit_stats_version: TOOLKIT_STATS_VERSION,
        tournament,
        performance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn external_identity_rejects_duplicate_observed_key_and_unknown_fields() {
        let valid = r#"{"mapKey":"map:1","matchKey":"match:1","teamEntityKeys":{"teamA":"team:1","teamB":"team:2"},"playerEntityKeys":{"76561198000000001":"player:1"}}"#;
        assert!(serde_json::from_str::<StatsIdentity>(valid).is_ok());
        let duplicate = valid.replace(
            "\"player:1\"}",
            "\"player:1\",\"76561198000000001\":\"player:2\"}",
        );
        assert!(serde_json::from_str::<StatsIdentity>(&duplicate).is_err());
        let extra = valid.replace("\"mapKey\":", "\"invented\":true,\"mapKey\":");
        assert!(serde_json::from_str::<StatsIdentity>(&extra).is_err());
    }
}
