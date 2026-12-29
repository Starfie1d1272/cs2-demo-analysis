//! Authoritative dak-stable/3 combat facts. Inputs are checked before deriving.
use crate::input::{
    CombatInput, MatchObservation, PlayerObservation, RoundObservation, Side, Team,
};
use crate::quality::{CapabilityKey, Issue, IssueCode, Severity, SourceRef};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OpeningDuel {
    None,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum KastReason {
    Kill,
    Assist,
    Survive,
    Traded,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundFact {
    pub round_seq: u32,
    pub source_round_number: u32,
    pub player_index: usize,
    pub steam_id64: String,
    pub team: Team,
    pub side: Side,
    pub team_won_round: bool,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub headshots: u32,
    pub trade_kills: u32,
    pub traded_deaths: u32,
    pub opening_duel: OpeningDuel,
    pub survived: bool,
    pub kast: bool,
    pub kast_reasons: Vec<KastReason>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KillFact {
    pub reference: SourceRef,
    pub killer_index: Option<usize>,
    pub victim_index: usize,
    pub assister_index: Option<usize>,
    pub flash_assister_index: Option<usize>,
    pub headshot: bool,
    pub raw_weapon: String,
    pub enemy_kill: bool,
    pub trade_kill: bool,
    pub traded_death: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TradeFact {
    pub trade_kill: SourceRef,
    pub teammate_death: SourceRef,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpeningFact {
    pub kill: SourceRef,
    pub killer_index: usize,
    pub victim_index: usize,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CombatFacts {
    pub facts_schema: &'static str,
    #[serde(rename = "match")]
    pub match_row: MatchObservation,
    pub players: Vec<PlayerObservation>,
    pub rounds: Vec<RoundObservation>,
    pub player_rounds: Vec<PlayerRoundFact>,
    pub kills: Vec<KillFact>,
    pub trades: Vec<TradeFact>,
    pub openings: Vec<OpeningFact>,
}

#[derive(Clone, Debug)]
struct OrderedKill {
    index: usize,
    enemy: bool,
}

pub(crate) fn derive_combat(input: &CombatInput) -> (CombatFacts, Vec<Issue>) {
    let width = input.players.len();
    let mut by_round = Vec::with_capacity(input.rounds.len());
    by_round.resize_with(input.rounds.len(), Vec::<OrderedKill>::new);
    for (index, kill) in input.kills.iter().enumerate() {
        let enemy = kill.killer_index.is_some_and(|k| {
            k != kill.victim_index && input.players[k].team != input.players[kill.victim_index].team
        });
        by_round[kill.source_round_number as usize - 1].push(OrderedKill { index, enemy });
    }
    let mut report = CombatFacts {
        facts_schema: "cs2dak-combat-facts/1",
        match_row: input.match_row.clone(),
        players: input.players.clone(),
        rounds: input.rounds.clone(),
        player_rounds: Vec::with_capacity(width * input.rounds.len()),
        kills: Vec::with_capacity(input.kills.len()),
        trades: Vec::new(),
        openings: Vec::new(),
    };
    let mut diffs = Vec::new();
    let window = u64::from(input.match_row.tick_rate_hz) * 6;
    for (round_index, (round, kills)) in input.rounds.iter().zip(by_round.iter_mut()).enumerate() {
        let number = round_index as u32 + 1;
        let mut players: Vec<_> = input
            .players
            .iter()
            .enumerate()
            .map(|(index, p)| PlayerRoundFact {
                round_seq: number,
                source_round_number: round.source_round_number,
                player_index: index,
                steam_id64: p.steam_id64.clone(),
                team: p.team,
                side: round.side(p.team),
                team_won_round: round.winner == p.team,
                kills: 0,
                deaths: 0,
                assists: 0,
                headshots: 0,
                trade_kills: 0,
                traded_deaths: 0,
                opening_duel: OpeningDuel::None,
                survived: true,
                kast: false,
                kast_reasons: Vec::new(),
            })
            .collect();
        kills.sort_unstable_by_key(|k| (input.kills[k.index].tick, k.index));
        let mut traded = vec![false; kills.len()];
        let mut trade_kill = vec![false; kills.len()];
        let mut previous_enemy_positions: Vec<usize> = Vec::new();
        for (pos, entry) in kills.iter().enumerate() {
            let kill = &input.kills[entry.index];
            let victim = kill.victim_index;
            players[victim].deaths += 1;
            players[victim].survived = false;
            let Some(killer) = kill.killer_index else {
                continue;
            };
            if killer != victim
                && let Some(a) = kill.assister_index
            {
                players[a].assists += 1;
            }
            if !entry.enemy {
                continue;
            }
            players[killer].kills += 1;
            players[killer].headshots += u32::from(kill.headshot);
            let reference = SourceRef::kill(entry.index, number, kill.tick);
            if previous_enemy_positions.is_empty() {
                players[killer].opening_duel = OpeningDuel::Won;
                players[victim].opening_duel = OpeningDuel::Lost;
                report.openings.push(OpeningFact {
                    kill: reference,
                    killer_index: killer,
                    victim_index: victim,
                });
            }
            for &old_pos in previous_enemy_positions.iter().rev() {
                let old_entry = &kills[old_pos];
                let old = &input.kills[old_entry.index];
                if kill.tick - old.tick > window {
                    break;
                }
                if old.killer_index != Some(victim)
                    || input.players[old.victim_index].team != input.players[killer].team
                {
                    continue;
                }
                trade_kill[pos] = true;
                players[killer].trade_kills += 1;
                if !traded[old_pos] {
                    traded[old_pos] = true;
                    players[old.victim_index].traded_deaths += 1;
                }
                report.trades.push(TradeFact {
                    trade_kill: reference,
                    teammate_death: SourceRef::kill(old_entry.index, number, old.tick),
                });
                break;
            }
            previous_enemy_positions.push(pos);
        }
        for (pos, k) in kills.iter().enumerate() {
            let kill = &input.kills[k.index];
            let reference = SourceRef::kill(k.index, number, kill.tick);
            if kill.source_trade_kill != trade_kill[pos] || kill.source_trade_death != traded[pos] {
                diffs.push(Issue {
                    code: IssueCode::SourceTradeFlagMismatch, severity: Severity::Warning,
                    path: format!("kills[{}].tradeFlags", k.index), refs: vec![reference],
                    capabilities: vec![CapabilityKey::Combat],
                    next_action: "Use canonical derived trades; retain source flags for diagnostics.",
                });
            }
            report.kills.push(KillFact {
                reference,
                killer_index: kill.killer_index,
                victim_index: kill.victim_index,
                assister_index: kill.assister_index,
                flash_assister_index: kill.flash_assister_index,
                headshot: kill.headshot,
                raw_weapon: kill.weapon.clone(),
                enemy_kill: k.enemy,
                trade_kill: trade_kill[pos],
                traded_death: traded[pos],
            });
        }
        for player in &mut players {
            if player.kills > 0 {
                player.kast_reasons.push(KastReason::Kill);
            }
            if player.assists > 0 {
                player.kast_reasons.push(KastReason::Assist);
            }
            if player.survived {
                player.kast_reasons.push(KastReason::Survive);
            }
            if player.traded_deaths > 0 {
                player.kast_reasons.push(KastReason::Traded);
            }
            player.kast = !player.kast_reasons.is_empty();
        }
        report.player_rounds.extend(players);
    }
    (report, diffs)
}
