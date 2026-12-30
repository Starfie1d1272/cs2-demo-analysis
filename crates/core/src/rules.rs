//! Versioned lightweight snapshot exported from the pinned Toolkit Game Data.
//! Runtime never uses Node, Git or filesystem; the generator is a build tool.
use crate::full::ResolvedRules;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemProvenance {
    pub category: String,
    pub source_ref: String,
    pub alias_source_ref: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RulesProvenance {
    pub toolkit_version: String,
    pub toolkit_commit: String,
    pub revision: String,
    pub upstream_content_sha256: String,
    pub source_sha256: BTreeMap<String, String>,
    pub items: BTreeMap<String, ItemProvenance>,
    pub ambiguous_inventory_labels: BTreeMap<String, Vec<String>>,
    pub mechanism_policy: String,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GameDataRulesSnapshot {
    pub schema_version: u32,
    pub rules: ResolvedRules,
    pub provenance: RulesProvenance,
}

pub fn built_in_snapshot() -> Result<GameDataRulesSnapshot, serde_json::Error> {
    serde_json::from_str(include_str!("../data/rules-snapshot.json"))
}
pub fn built_in_rules() -> Result<ResolvedRules, serde_json::Error> {
    built_in_snapshot().map(|snapshot| snapshot.rules)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::full::{AliasSource, DamageMechanism};
    #[test]
    fn pinned_snapshot_distinguishes_item_effect_and_inventory_sources() {
        let s = built_in_snapshot().unwrap();
        let r = &s.rules;
        assert_eq!(s.schema_version, 1);
        assert_eq!(s.provenance.revision, r.revision);
        assert_eq!(
            r.resolve("weapon_incgrenade").canonical_key.as_deref(),
            Some("weapon_incgrenade")
        );
        let fire = r.resolve(" INCENDIARY ");
        assert_eq!(fire.alias_source, Some(AliasSource::Short));
        assert_eq!(fire.damage_mechanism, Some(DamageMechanism::Fire));
        let effect = r.resolve("inferno");
        assert!(effect.canonical_key.is_none());
        assert_eq!(effect.damage_mechanism, Some(DamageMechanism::Fire));
        assert!(r.resolve("AK-47").canonical_key.is_none());
        assert_eq!(
            r.resolve_equipment("AK-47").canonical_key.as_deref(),
            Some("weapon_ak47")
        );
        assert_eq!(r.resolve("M4A4").alias_source, Some(AliasSource::Demo));
        assert_eq!(
            r.resolve_equipment("M4A4").alias_source,
            Some(AliasSource::Display)
        );
        assert!(r.resolve_equipment("Knife").canonical_key.is_none());
        assert_eq!(s.provenance.ambiguous_inventory_labels["knife"].len(), 2);
        assert_eq!(
            r.resolve("deserteagle").canonical_key.as_deref(),
            Some("weapon_deagle")
        );
        assert_eq!(
            r.resolve("hegrenade").damage_mechanism,
            Some(DamageMechanism::He)
        );
        for (raw, canonical) in [
            ("5e_smlz_ak47", "weapon_ak47"),
            ("5e_smlz_awp", "weapon_awp"),
            ("5e_smlz_deagle", "weapon_deagle"),
            ("5e_smlz_p90", "weapon_p90"),
        ] {
            let resolved = r.resolve(raw);
            assert_eq!(resolved.raw, raw);
            assert_eq!(resolved.weapon, raw);
            assert_eq!(resolved.canonical_key.as_deref(), Some(canonical));
            assert_eq!(resolved.alias_source, Some(AliasSource::Demo));
            assert_eq!(resolved.damage_mechanism, Some(DamageMechanism::Other));
        }
        assert!(r.resolve("5e_smlz_m4a1").canonical_key.is_none());
        assert!(r.resolve("unknown_weapon").canonical_key.is_none());
    }
}
