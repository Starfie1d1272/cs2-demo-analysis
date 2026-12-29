//! Full single-map facts. The official reader owns the wire model and windows;
//! this domain enriches combat facts without recalculating combat or reading ZIPs.
use crate::facts::CombatFacts;
use crate::input::{Economy, StreamKey, Team};
use crate::quality::{
    Capability, CapabilityKey, CapabilityState, Issue, IssueCode, Severity, SourceRef,
};
use cs2df_reader as wire;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum AliasSource {
    Demo,
    Valve,
    Short,
    Exporter,
    Display,
    Mechanism,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum DamageMechanism {
    Other,
    He,
    Fire,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ItemAlias {
    /// Canonical Game Data identity; None for effect-only aliases such as inferno.
    pub canonical_key: Option<String>,
    pub alias_source: AliasSource,
    pub damage_mechanism: DamageMechanism,
}

/// A versioned, source-specific lookup prepared by the Game Data consumer.
/// Keys are trimmed ASCII-lowercase source spellings; no implicit prefix stripping
/// or guessing prior to lookup. The exporter/effect aliases are explicit rows.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedRules {
    pub snapshot_id: String,
    pub revision: String,
    pub aliases: BTreeMap<String, ItemAlias>,
    /// English inventory labels as observed from the exporter, from Game Data's
    /// separate verified display catalog. Not aliases for damage or kills.
    #[serde(default)]
    pub equipment_aliases: BTreeMap<String, ItemAlias>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct WeaponIdentity {
    pub raw: String,
    /// The historical dak-stable/3 key is separate from the item identity.
    pub weapon: String,
    pub canonical_key: Option<String>,
    pub alias_source: Option<AliasSource>,
    pub damage_mechanism: Option<DamageMechanism>,
}

impl ResolvedRules {
    pub fn resolve(&self, raw: &str) -> WeaponIdentity {
        self.resolve_source(raw, false)
    }
    pub fn resolve_equipment(&self, raw: &str) -> WeaponIdentity {
        self.resolve_source(raw, true)
    }
    fn resolve_source(&self, raw: &str, inventory: bool) -> WeaponIdentity {
        let normalized = raw.trim().to_ascii_lowercase();
        let weapon = normalized
            .strip_prefix("weapon_")
            .unwrap_or(&normalized)
            .to_owned();
        let alias = inventory
            .then(|| self.equipment_aliases.get(&normalized))
            .flatten()
            .or_else(|| self.aliases.get(&normalized));
        WeaponIdentity {
            raw: raw.to_owned(),
            weapon,
            canonical_key: alias.and_then(|a| a.canonical_key.clone()),
            alias_source: alias.map(|a| a.alias_source),
            damage_mechanism: alias.map(|a| a.damage_mechanism),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UtilityFact {
    pub utility_damage: u64,
    pub he_damage: u64,
    pub fire_damage: u64,
    pub utility_kills: u32,
    pub flash_assists: u32,
    pub enemy_blind_seconds: f64,
    pub team_blind_seconds: f64,
    pub enemy_blind_victims: u32,
    pub grenades_thrown: u32,
    pub flashes_thrown: u32,
    pub he_throws: u32,
    pub fire_throws: u32,
    pub smokes_thrown: u32,
    pub decoys_thrown: u32,
}

impl UtilityFact {
    fn damage(&mut self, mechanism: Option<DamageMechanism>, hp: u64) {
        // An event has exactly one mechanism. In particular inferno doesn't
        // augment a separate molotov attribution or imply any grenade throw.
        match mechanism {
            Some(DamageMechanism::He) => self.he_damage += hp,
            Some(DamageMechanism::Fire) => self.fire_damage += hp,
            _ => return,
        }
        self.utility_damage += hp;
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSample {
    pub start_money: i64,
    pub money_spent: i64,
    pub equipment_value: i64,
    pub economy_type: Economy,
    pub has_armor: bool,
    pub has_helmet: bool,
    pub has_defuse_kit: bool,
    pub primary_weapon: Option<WeaponIdentity>,
    pub secondary_weapon: Option<WeaponIdentity>,
    pub grenade_count: usize,
    pub grenades: Option<Vec<wire::GrenadeType>>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClutchFact {
    pub reference: SourceRef,
    pub opponent_count: usize,
    pub won: bool,
    pub survived: bool,
    pub kill_count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullPlayerRoundFact {
    pub round_seq: u32,
    pub player_index: usize,
    pub damage: u64,
    pub utility: UtilityFact,
    pub equipment: Option<EquipmentSample>,
    pub economy_vs_full: Option<bool>,
    pub clutch: Option<ClutchFact>,
    pub plants: u32,
    pub defuses: u32,
    pub combat_deaths: u32,
    pub bomb_deaths: u32,
    pub evidence_refs: Vec<SourceRef>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponCounts {
    pub kills: u32,
    pub headshot_kills: u32,
    pub trade_kills: u32,
    pub no_scope_kills: u32,
    pub through_smoke_kills: u32,
    pub wallbang_kills: u32,
    pub penetrated_objects: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerWeaponFact {
    pub player_index: usize,
    pub weapon: String,
    pub raw_aliases: BTreeSet<WeaponIdentity>,
    #[serde(flatten)]
    pub counts: WeaponCounts,
    pub evidence_refs: Vec<SourceRef>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundWeaponFact {
    pub round_seq: u32,
    #[serde(flatten)]
    pub weapon: PlayerWeaponFact,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageAttribution {
    pub round_seq: u32,
    pub player_index: usize,
    pub weapon: WeaponIdentity,
    pub health_damage: u64,
    pub evidence_refs: Vec<SourceRef>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RichKillFact {
    pub reference: SourceRef,
    pub weapon: WeaponIdentity,
    pub killer_active_weapon: Option<WeaponIdentity>,
    pub victim_active_weapon: Option<WeaponIdentity>,
    pub killer_blinded: Option<bool>,
    pub no_scope: bool,
    pub through_smoke: bool,
    pub penetrated_objects: i64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectiveFact {
    pub reference: SourceRef,
    #[serde(rename = "type")]
    pub event_type: wire::BombEventKind,
    pub actor_index: Option<usize>,
    pub site: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManStateFact {
    pub reference: SourceRef,
    pub team_a_before: usize,
    pub team_b_before: usize,
    pub team_a_alive: usize,
    pub team_b_alive: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManAdvantageFact {
    pub reference: SourceRef,
    pub team: Team,
    pub own_alive: usize,
    pub opponent_alive: usize,
    pub won: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullFacts {
    pub facts_schema: &'static str,
    pub game_data_snapshot_id: String,
    pub game_data_revision: String,
    pub combat: CombatFacts,
    pub player_rounds: Vec<FullPlayerRoundFact>,
    pub player_weapons: Vec<PlayerWeaponFact>,
    pub player_round_weapons: Vec<PlayerRoundWeaponFact>,
    pub damage_attributions: Vec<DamageAttribution>,
    pub rich_kills: Vec<RichKillFact>,
    pub objectives: Vec<ObjectiveFact>,
    pub man_states: Vec<ManStateFact>,
    pub man_advantage: Vec<ManAdvantageFact>,
}

pub struct FullDerivation {
    pub facts: Option<FullFacts>,
    pub issues: Vec<Issue>,
    pub capabilities: Vec<Capability>,
}

mod derive;
pub use derive::derive_full;

#[cfg(test)]
mod tests;
