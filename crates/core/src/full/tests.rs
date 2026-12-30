use super::*;
use crate::facts::derive_combat;
use crate::input::{
    CombatInput, KillObservation, MatchObservation, PlayerObservation, RoundObservation, Side,
    SourceProvenance,
};
fn pos() -> wire::Pos3 {
    wire::Pos3 { x: 0, y: 0, z: 0 }
}
fn item(key: &str, mechanism: DamageMechanism, source: AliasSource) -> ItemAlias {
    ItemAlias {
        canonical_key: Some(key.into()),
        alias_source: source,
        damage_mechanism: mechanism,
    }
}
fn rules() -> ResolvedRules {
    let fire = ItemAlias {
        canonical_key: None,
        alias_source: AliasSource::Mechanism,
        damage_mechanism: DamageMechanism::Fire,
    };
    ResolvedRules {
        snapshot_id: "fixture-game-data".into(),
        revision: "fixture-1".into(),
        aliases: BTreeMap::from([
            (
                "ak47".into(),
                item("weapon_ak47", DamageMechanism::Other, AliasSource::Demo),
            ),
            (
                "weapon_ak47".into(),
                item("weapon_ak47", DamageMechanism::Other, AliasSource::Demo),
            ),
            (
                "hegrenade".into(),
                item("weapon_hegrenade", DamageMechanism::He, AliasSource::Demo),
            ),
            (
                "incendiary".into(),
                item(
                    "weapon_incgrenade",
                    DamageMechanism::Fire,
                    AliasSource::Short,
                ),
            ),
            ("inferno".into(), fire),
        ]),
        equipment_aliases: BTreeMap::from([(
            "ak-47".into(),
            item("weapon_ak47", DamageMechanism::Other, AliasSource::Display),
        )]),
    }
}
fn stats(i: usize) -> wire::PlayerStatsRow {
    wire::PlayerStatsRow {
        player_index: i,
        rounds: 1,
        kills: 0,
        deaths: 0,
        assists: 0,
        damage_health: 0,
        damage_armor: 0,
        utility_damage: 0,
        headshot_count: 0,
        first_kill_count: 0,
        first_death_count: 0,
        trade_kill_count: 0,
        trade_death_count: 0,
        no_scope_kill_count: 0,
        wallbang_kill_count: 0,
        collateral_kill_count: 0,
        bomb_plant_count: 0,
        bomb_defuse_count: 0,
        one_kill_count: 0,
        two_kill_count: 0,
        three_kill_count: 0,
        four_kill_count: 0,
        five_kill_count: 0,
        vs_one_count: 0,
        vs_one_won_count: 0,
        vs_one_lost_count: 0,
        vs_two_count: 0,
        vs_two_won_count: 0,
        vs_two_lost_count: 0,
        vs_three_count: 0,
        vs_three_won_count: 0,
        vs_three_lost_count: 0,
        vs_four_count: 0,
        vs_four_won_count: 0,
        vs_four_lost_count: 0,
        vs_five_count: 0,
        vs_five_won_count: 0,
        vs_five_lost_count: 0,
        kast_rounds: 0,
        flash_assist_count: 0,
        enemy_flash_duration_seconds: 0.0,
        team_flash_duration_seconds: 0.0,
        combat_death_count: 0,
        bomb_death_count: 0,
        adr: 0.0,
        kast: 0.0,
        average_utility_damage_per_round: 0.0,
    }
}
fn kill(tick: i64, killer: usize, victim: usize, weapon: &str) -> wire::KillRow {
    wire::KillRow {
        round_number: 1,
        tick,
        killer_index: Some(killer),
        victim_index: victim,
        assister_index: None,
        flash_assister_index: None,
        weapon: weapon.into(),
        killer_active_weapon: Some("ak47".into()),
        victim_active_weapon: None,
        headshot: true,
        flash_assist: false,
        trade_kill: false,
        trade_death: false,
        through_smoke: false,
        no_scope: false,
        penetrated_objects: 0,
        killer_position: Some(pos()),
        victim_position: pos(),
        killer_blinded: None,
    }
}
fn damage(tick: i64, attacker: usize, victim: usize, weapon: &str, hp: i64) -> wire::DamageRow {
    wire::DamageRow {
        round_number: 1,
        tick,
        attacker_index: Some(attacker),
        victim_index: victim,
        weapon: weapon.into(),
        hitgroup: "generic".into(),
        health_damage: hp,
        health_damage_raw: hp,
        armor_damage: 0,
        victim_health_before: 100,
        victim_armor_after: 0,
        attacker_position: Some(pos()),
        victim_position: pos(),
    }
}
fn equipment(player: usize, value: i64) -> wire::EconomyRow {
    wire::EconomyRow {
        round_number: 1,
        player_index: player,
        start_money: 800,
        money_spent: 0,
        equipment_value: value,
        eco_type: wire::EconomyType::Pistol,
        has_armor: false,
        has_helmet: false,
        has_defuse_kit: false,
        primary_weapon: Some("AK-47".into()),
        secondary_weapon: None,
        grenade_count: 0,
        grenades: Some(vec![]),
    }
}
fn fixture() -> (CombatFacts, wire::FullStreams) {
    let players: Vec<_> = (0..10)
        .map(|i| PlayerObservation {
            steam_id64: format!("{:017}", 76561198000000000u64 + i),
            name: format!("p{i}"),
            team: if i < 5 { Team::A } else { Team::B },
        })
        .collect();
    let kills = vec![
        kill(20, 5, 6, "ak47"),
        kill(30, 0, 7, "weapon_AK47"),
        kill(40, 0, 8, "AK47"),
    ];
    let input = CombatInput {
        source: SourceProvenance {
            schema_version: "cs2-demo-format/3.2".into(),
            exporter_name: None,
            exporter_version: "fixture".into(),
            parser_name: None,
            parser_version: "fixture".into(),
            exported_at: None,
            archive_sha256: None,
            declared_demo_sha256: None,
        },
        match_row: MatchObservation {
            map_name: "de_ancient".into(),
            tick_rate_hz: 64,
            team_a_name: Some("A".into()),
            team_b_name: Some("B".into()),
            team_a_score: 1,
            team_b_score: 0,
        },
        players: players.clone(),
        rounds: vec![RoundObservation {
            source_round_number: 1,
            start_tick: 0,
            freeze_end_tick: 10,
            end_reason: None,
            result_tick: 500,
            team_a_side: Side::T,
            team_b_side: Side::Ct,
            team_a_score_before: 0,
            team_b_score_before: 0,
            team_a_economy: Some(Economy::Pistol),
            team_b_economy: Some(Economy::Pistol),
            winner: Team::A,
            winner_side: Side::T,
        }],
        kills: kills
            .iter()
            .map(|k| KillObservation {
                source_round_number: 1,
                tick: k.tick as u64,
                killer_index: k.killer_index,
                victim_index: k.victim_index,
                assister_index: None,
                flash_assister_index: None,
                flash_assist: false,
                headshot: k.headshot,
                weapon: k.weapon.clone(),
                source_trade_kill: false,
                source_trade_death: false,
            })
            .collect(),
    };
    let (combat, _) = derive_combat(&input);
    let wire = wire::FullStreams {
        core: wire::CoreStreams {
            match_row: wire::MatchRow {
                map_name: "de_ancient".into(),
                tickrate: 64,
                duration_seconds: 10.0,
                server_name: None,
                source: "demo".into(),
                team_a: wire::TeamMatchInfo {
                    team_key: wire::TeamKey::TeamA,
                    name: Some("A".into()),
                    score: 1,
                },
                team_b: wire::TeamMatchInfo {
                    team_key: wire::TeamKey::TeamB,
                    name: Some("B".into()),
                    score: 0,
                },
            },
            players: players
                .iter()
                .map(|p| wire::PlayerRow {
                    steam_id64: p.steam_id64.clone(),
                    name: p.name.clone(),
                    team_key: if p.team == Team::A {
                        wire::TeamKey::TeamA
                    } else {
                        wire::TeamKey::TeamB
                    },
                    crosshair_code: None,
                })
                .collect(),
            rounds: vec![wire::RoundRow {
                round_number: 1,
                start_tick: 0,
                freeze_end_tick: 10,
                end_tick: 500,
                team_a_side: wire::Side::T,
                team_b_side: wire::Side::Ct,
                team_a_score_before: 0,
                team_b_score_before: 0,
                team_a_economy: wire::EconomyType::Pistol,
                team_b_economy: wire::EconomyType::Pistol,
                winner_team_key: wire::TeamKey::TeamA,
                winner_side: wire::Side::T,
                end_reason: "elimination".into(),
            }],
            kills,
            damages: vec![
                damage(5, 0, 5, "inferno", 20),
                damage(30, 0, 6, "hegrenade", 5),
                damage(40, 0, 7, "incendiary", 40),
                damage(40, 0, 1, "inferno", 100),
                damage(40, 0, 8, "future_unknown", 3),
            ],
            player_economies: vec![equipment(0, 0), equipment(1, 1), equipment(1, 2)],
        },
        player_stats: (0..10).map(stats).collect(),
        blinds: vec![
            wire::BlindRow {
                round_number: 1,
                tick: 40,
                flash_id: None,
                flasher_index: 0,
                flashed_index: 5,
                duration_seconds: 1.25,
            },
            wire::BlindRow {
                round_number: 1,
                tick: 40,
                flash_id: None,
                flasher_index: 0,
                flashed_index: 1,
                duration_seconds: 0.5,
            },
        ],
        bombs: vec![],
        grenades: vec![],
        clutches: vec![],
    };
    (combat, wire)
}
#[test]
fn full_attributes_aliases_without_guessing_throw_and_preserves_missing_samples() {
    let (combat, wire) = fixture();
    let output = derive_full(&combat, &wire, &rules());
    let full = output
        .facts
        .expect("valid full derivation despite equipment/alias warnings");
    let p = &full.player_rounds[0];
    assert_eq!(
        (
            p.damage,
            p.utility.he_damage,
            p.utility.fire_damage,
            p.utility.utility_damage
        ),
        (68, 5, 60, 65)
    );
    assert_eq!((p.utility.fire_throws, p.utility.grenades_thrown), (0, 0));
    assert_eq!(
        (p.utility.enemy_blind_seconds, p.utility.team_blind_seconds),
        (1.25, 0.5)
    );
    assert_eq!(p.equipment.as_ref().unwrap().equipment_value, 0);
    assert_eq!(p.equipment.as_ref().unwrap().grenades, Some(vec![]));
    assert_eq!(
        p.equipment
            .as_ref()
            .unwrap()
            .primary_weapon
            .as_ref()
            .unwrap()
            .alias_source,
        Some(AliasSource::Display)
    );
    assert_eq!(rules().resolve("AK-47").canonical_key, None); // no display name guessing for events
    assert_eq!(
        rules().resolve_equipment("AK-47").canonical_key.as_deref(),
        Some("weapon_ak47")
    );
    assert!(full.player_rounds[1].equipment.is_none());
    assert!(full.player_rounds[2].equipment.is_none());
    let w = &full.player_weapons[0];
    assert_eq!(
        (
            w.weapon.as_str(),
            w.counts.kills,
            w.counts.headshot_kills,
            w.raw_aliases.len()
        ),
        ("ak47", 2, 2, 2)
    );
    assert!(
        w.raw_aliases
            .iter()
            .all(|a| a.canonical_key.as_deref() == Some("weapon_ak47"))
    );
    let inferno = full
        .damage_attributions
        .iter()
        .find(|a| a.weapon.raw == "inferno")
        .unwrap();
    assert_eq!(inferno.weapon.canonical_key, None);
    assert_eq!(inferno.health_damage, 20);
    assert_eq!(inferno.evidence_refs[0].tick, Some(5)); // legitimate freeze damage
    assert_eq!(full.man_advantage.len(), 2); // teamkill updates alive, not an opportunity
    assert_eq!(
        (
            full.man_advantage[0].own_alive,
            full.man_advantage[0].opponent_alive
        ),
        (5, 3)
    );
    assert_eq!(full.combat, combat); // no recomputed combat facts
    assert!(
        output
            .issues
            .iter()
            .any(|i| i.code == IssueCode::UnknownItemAlias)
    );
    assert!(
        output
            .issues
            .iter()
            .any(|i| i.code == IssueCode::EconomySampleConflict && i.refs.len() == 2)
    );
    assert!(
        output
            .issues
            .iter()
            .any(|i| i.code == IssueCode::EconomySampleMissing)
    );
    assert_eq!(
        output
            .capabilities
            .iter()
            .find(|c| c.key == CapabilityKey::Equipment)
            .unwrap()
            .samples,
        1
    );
}
#[test]
fn contradictory_source_cannot_return_full_facts() {
    let (combat, mut wire) = fixture();
    wire.bombs.push(wire::BombRow {
        round_number: 1,
        tick: 40,
        event_type: wire::BombEventKind::Defused,
        site: Some("a".into()),
        actor_index: Some(5),
        position: pos(),
    });
    wire.clutches = vec![
        wire::ClutchRow {
            round_number: 1,
            tick: 30,
            clutcher_index: 5,
            opponent_count: 1,
            won: false,
            survived: false,
            kill_count: 0,
        },
        wire::ClutchRow {
            round_number: 1,
            tick: 40,
            clutcher_index: 5,
            opponent_count: 2,
            won: true,
            survived: true,
            kill_count: 2,
        },
    ];
    wire.player_stats.pop();
    let output = derive_full(&combat, &wire, &rules());
    assert!(output.facts.is_none());
    for code in [
        IssueCode::ObjectiveSequence,
        IssueCode::ClutchConflict,
        IssueCode::PlayerStatsCoverage,
    ] {
        assert!(
            output
                .issues
                .iter()
                .any(|i| i.code == code && i.severity == Severity::Error)
        );
    }
}

#[test]
fn unsafe_numeric_observations_never_emit_full_facts() {
    use crate::quality::MAX_SAFE_INTEGER;
    let (combat, mut wire) = fixture();
    let half = (MAX_SAFE_INTEGER / 2 + 1) as i64;
    // Individual rows fit the wire i64 and JS integer contract; their
    // nonnegative map-wide sum does not. Reject rather than round or panic.
    wire.core.kills[1].penetrated_objects = half;
    wire.core.kills[2].penetrated_objects = half;
    wire.core.damages[0].health_damage = half;
    wire.core.damages[1].health_damage = half;
    wire.core.player_economies[0].start_money = MAX_SAFE_INTEGER as i64 + 1;
    let result = derive_full(&combat, &wire, &rules());
    assert!(result.facts.is_none());
    for (path, stream) in [
        ("kills[2].penetratedObjects", StreamKey::Kills),
        ("damages[1].healthDamage", StreamKey::Damages),
        ("playerEconomies[0]", StreamKey::PlayerEconomies),
    ] {
        assert!(
            result
                .issues
                .iter()
                .any(|issue| issue.code == IssueCode::FullObservationInvalid
                    && issue.severity == Severity::Error
                    && issue.path == path
                    && issue.refs.iter().any(|r| r.stream == stream))
        );
    }
}
