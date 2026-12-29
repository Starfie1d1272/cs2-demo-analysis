//! Attribution and capability derivation from already-checked official source rows.
use super::*;
use crate::quality::MAX_SAFE_INTEGER;

// A map-wide checked total bounds every nonnegative player/round/weapon
// subset that is later exported as a JSON integer or consumed by Stats.
fn accumulate_safe(total: &mut u64, value: u64) -> bool {
    if let Some(next) = total.checked_add(value).filter(|n| *n <= MAX_SAFE_INTEGER) {
        *total = next;
        true
    } else {
        false
    }
}

fn safe_observed(value: i64) -> bool {
    u64::try_from(value).is_ok_and(|v| v <= MAX_SAFE_INTEGER)
}

fn reference(stream: StreamKey, index: usize, round: i64, tick: Option<i64>) -> SourceRef {
    SourceRef {
        stream,
        index,
        round_seq: u32::try_from(round).unwrap_or(0),
        tick: tick.and_then(|n| u64::try_from(n).ok()),
    }
}

fn issue(
    code: IssueCode,
    severity: Severity,
    path: String,
    refs: Vec<SourceRef>,
    keys: &[CapabilityKey],
    next_action: &'static str,
) -> Issue {
    Issue {
        code,
        severity,
        path,
        refs,
        capabilities: keys.to_vec(),
        next_action,
    }
}

fn coverage(key: CapabilityKey, samples: usize, total: usize, reason: &'static str) -> Capability {
    Capability {
        key,
        state: if samples == total {
            CapabilityState::Available
        } else if samples == 0 {
            CapabilityState::Missing
        } else {
            CapabilityState::Partial
        },
        reason,
        samples,
        total,
    }
}

fn economy_type(value: wire::EconomyType) -> Economy {
    match value {
        wire::EconomyType::Pistol => Economy::Pistol,
        wire::EconomyType::Eco => Economy::Eco,
        wire::EconomyType::Semi => Economy::Semi,
        wire::EconomyType::Force => Economy::Force,
        wire::EconomyType::Full => Economy::Full,
    }
}

fn weapon_add(
    target: &mut PlayerWeaponFact,
    identity: WeaponIdentity,
    kill: &crate::facts::KillFact,
    source: &wire::KillRow,
    penetrated_objects: u64,
) {
    target.raw_aliases.insert(identity);
    target.evidence_refs.push(kill.reference);
    target.counts.kills += 1;
    target.counts.headshot_kills += u32::from(kill.headshot);
    target.counts.trade_kills += u32::from(kill.trade_kill);
    target.counts.no_scope_kills += u32::from(source.no_scope);
    target.counts.through_smoke_kills += u32::from(source.through_smoke);
    target.counts.wallbang_kills += u32::from(source.penetrated_objects > 0);
    target.counts.penetrated_objects += penetrated_objects;
}

fn weapon_row(player_index: usize, weapon: String) -> PlayerWeaponFact {
    PlayerWeaponFact {
        player_index,
        weapon,
        raw_aliases: BTreeSet::new(),
        counts: WeaponCounts::default(),
        evidence_refs: Vec::new(),
    }
}

/// Precondition: official FullStreams domain references/windows have been
/// validated, and combat is the already checked result for the same stream rows.
pub fn derive_full(
    combat: &CombatFacts,
    streams: &wire::FullStreams,
    rules: &ResolvedRules,
) -> FullDerivation {
    let width = combat.players.len();
    let total = combat.rounds.len() * width;
    let mut issues = Vec::new();
    if rules.snapshot_id.trim().is_empty()
        || rules.revision.trim().is_empty()
        || rules.aliases.is_empty()
    {
        issues.push(issue(
            IssueCode::FullObservationInvalid,
            Severity::Error,
            "gameData".into(),
            vec![],
            &[CapabilityKey::Utility, CapabilityKey::Weapons],
            "Provide the pinned versioned Game Data aliases and effect rules.",
        ));
    }
    // Defensive source keys are still necessary for callers of this pure seam.
    let cell = |round: i64, player: usize| -> Option<usize> {
        let n = usize::try_from(round).ok()?.checked_sub(1)?;
        (n < combat.rounds.len() && player < width).then(|| n * width + player)
    };
    let bad_ref = |r: SourceRef, key: CapabilityKey| {
        issue(
            IssueCode::FullObservationInvalid,
            Severity::Error,
            format!("{:?}[{}]", r.stream, r.index),
            vec![r],
            &[key],
            "Verify the source row or re-export.",
        )
    };
    let mut rows: Vec<_> = combat
        .player_rounds
        .iter()
        .map(|c| {
            let round = &combat.rounds[c.round_seq as usize - 1];
            let opposing = if c.team == Team::A {
                round.team_b_economy
            } else {
                round.team_a_economy
            };
            FullPlayerRoundFact {
                round_seq: c.round_seq,
                player_index: c.player_index,
                damage: 0,
                utility: UtilityFact::default(),
                equipment: None,
                economy_vs_full: opposing.map(|e| e == Economy::Full),
                clutch: None,
                plants: 0,
                defuses: 0,
                combat_deaths: 0,
                bomb_deaths: 0,
                evidence_refs: Vec::new(),
            }
        })
        .collect();
    let mut economy_round_samples = 0;
    for (i, round) in combat.rounds.iter().enumerate() {
        let seq = i + 1;
        let r = SourceRef::round(i, round.source_round_number, round.start_tick);
        let classes = [round.team_a_economy, round.team_b_economy];
        let pistol_round = matches!(seq, 1 | 13);
        let valid = classes.iter().all(Option::is_some)
            && if pistol_round {
                classes.iter().all(|e| *e == Some(Economy::Pistol))
            } else {
                classes.iter().all(|e| *e != Some(Economy::Pistol))
            }
            && (!matches!(seq, 2 | 14)
                || classes[combat.rounds[i - 1].winner.index()] == Some(Economy::Full));
        if valid {
            economy_round_samples += width;
        } else {
            issues.push(issue(
                IssueCode::EconomyClassificationConflict,
                Severity::Error,
                format!("rounds[{i}].economy"),
                vec![r],
                &[CapabilityKey::Economy, CapabilityKey::Stats],
                "Verify source round economy; preserve the observed classification.",
            ));
        }
    }
    let mut weapon_rows = BTreeMap::<(usize, String), PlayerWeaponFact>::new();
    let mut round_weapon_rows = BTreeMap::<(u32, usize, String), PlayerWeaponFact>::new();
    let mut damage_rows = BTreeMap::<(u32, usize, WeaponIdentity), DamageAttribution>::new();
    let mut rich_kills = Vec::new();
    let mut objectives = Vec::new();
    let mut man_states = Vec::new();
    let mut man_advantage = Vec::new();
    let mut unknown = BTreeMap::<String, Vec<SourceRef>>::new();
    let mut damage_known = 0;
    let mut weapon_known = 0;
    let mut rich_known = 0;
    let mut enemy_kills = 0;
    let mut total_penetrated_objects = 0;
    let mut alive = [0usize; 2];
    for p in &combat.players {
        alive[p.team.index()] += 1;
    }
    let mut current_round = 0;
    let mut current_alive = alive;
    let mut seen_states = BTreeSet::new();

    for k in &combat.kills {
        let r = k.reference;
        let Some(source) = streams.core.kills.get(r.index) else {
            issues.push(bad_ref(r, CapabilityKey::RichKills));
            continue;
        };
        let Some(penetrated_objects) = u64::try_from(source.penetrated_objects)
            .ok()
            .filter(|n| accumulate_safe(&mut total_penetrated_objects, *n))
        else {
            issues.push(issue(
                IssueCode::FullObservationInvalid,
                Severity::Error,
                format!("kills[{}].penetratedObjects", r.index),
                vec![r],
                &[
                    CapabilityKey::Weapons,
                    CapabilityKey::RichKills,
                    CapabilityKey::Stats,
                ],
                "Verify that the observed numbers and map totals fit safe JSON integers.",
            ));
            continue;
        };
        let Some(victim_cell) = cell(i64::from(r.round_seq), k.victim_index) else {
            issues.push(bad_ref(r, CapabilityKey::Combat));
            continue;
        };
        if k.killer_index.is_none() || k.killer_index == Some(k.victim_index) {
            rows[victim_cell].bomb_deaths += 1;
        } else {
            rows[victim_cell].combat_deaths += 1;
        }
        rows[victim_cell].evidence_refs.push(r);
        let identity = rules.resolve(&k.raw_weapon);
        let active = source
            .killer_active_weapon
            .as_deref()
            .map(|w| rules.resolve(w));
        if active.as_ref().is_some_and(|a| a.canonical_key.is_some()) {
            rich_known += 1;
        }
        rich_kills.push(RichKillFact {
            reference: r,
            weapon: identity.clone(),
            killer_active_weapon: active,
            victim_active_weapon: source
                .victim_active_weapon
                .as_deref()
                .map(|w| rules.resolve(w)),
            killer_blinded: source.killer_blinded,
            no_scope: source.no_scope,
            through_smoke: source.through_smoke,
            penetrated_objects: source.penetrated_objects,
        });
        if r.round_seq != current_round {
            current_round = r.round_seq;
            current_alive = alive;
            seen_states.clear();
        }
        let before = current_alive;
        let victim_team = combat.players[k.victim_index].team;
        current_alive[victim_team.index()] = current_alive[victim_team.index()].saturating_sub(1);
        if k.killer_index.is_some_and(|a| a != k.victim_index)
            && let Some(a) = k.flash_assister_index
        {
            if let Some(i) = cell(i64::from(r.round_seq), a) {
                rows[i].utility.flash_assists += 1;
                rows[i].evidence_refs.push(r);
            } else {
                issues.push(bad_ref(r, CapabilityKey::Utility));
            }
        }
        if !k.enemy_kill {
            continue;
        }
        let Some(p) = k.killer_index else {
            issues.push(bad_ref(r, CapabilityKey::Weapons));
            continue;
        };
        let Some(i) = cell(i64::from(r.round_seq), p) else {
            issues.push(bad_ref(r, CapabilityKey::Weapons));
            continue;
        };
        enemy_kills += 1;
        if identity.alias_source.is_some() {
            weapon_known += 1;
        } else {
            unknown.entry(identity.raw.clone()).or_default().push(r);
        }
        if matches!(
            identity.damage_mechanism,
            Some(DamageMechanism::He | DamageMechanism::Fire)
        ) {
            rows[i].utility.utility_kills += 1;
        }
        rows[i].evidence_refs.push(r);
        let key = identity.weapon.clone();
        weapon_add(
            weapon_rows
                .entry((p, key.clone()))
                .or_insert_with(|| weapon_row(p, key.clone())),
            identity.clone(),
            k,
            source,
            penetrated_objects,
        );
        weapon_add(
            round_weapon_rows
                .entry((r.round_seq, p, key.clone()))
                .or_insert_with(|| weapon_row(p, key)),
            identity,
            k,
            source,
            penetrated_objects,
        );
        man_states.push(ManStateFact {
            reference: r,
            team_a_before: before[0],
            team_b_before: before[1],
            team_a_alive: current_alive[0],
            team_b_alive: current_alive[1],
        });
        // Historical /3 team conversions are only 5v4 and 5v3 and their mirror.
        // Each oriented pair is counted at most once per round, both teams.
        let [a, b] = current_alive;
        let pair = (a.max(b), a.min(b));
        if matches!(pair, (5, 4) | (5, 3)) && seen_states.insert(pair) {
            let winner = combat.rounds[r.round_seq as usize - 1].winner;
            for (team, own, opponent) in [(Team::A, a, b), (Team::B, b, a)] {
                man_advantage.push(ManAdvantageFact {
                    reference: r,
                    team,
                    own_alive: own,
                    opponent_alive: opponent,
                    won: team == winner,
                });
            }
        }
    }

    let mut enemy_damages = 0;
    let mut total_enemy_damage = 0;
    for (index, d) in streams.core.damages.iter().enumerate() {
        let r = reference(StreamKey::Damages, index, d.round_number, Some(d.tick));
        let Some(p) = d.attacker_index else { continue };
        let (Some(i), Some(_)) = (
            cell(d.round_number, p),
            cell(d.round_number, d.victim_index),
        ) else {
            issues.push(bad_ref(r, CapabilityKey::Damage));
            continue;
        };
        if combat.players[p].team == combat.players[d.victim_index].team {
            continue;
        }
        let Ok(hp) = u64::try_from(d.health_damage) else {
            issues.push(bad_ref(r, CapabilityKey::Damage));
            continue;
        };
        if !accumulate_safe(&mut total_enemy_damage, hp) {
            issues.push(issue(
                IssueCode::FullObservationInvalid,
                Severity::Error,
                format!("damages[{index}].healthDamage"),
                vec![r],
                &[
                    CapabilityKey::Damage,
                    CapabilityKey::Utility,
                    CapabilityKey::Stats,
                ],
                "Verify that the observed numbers and map totals fit safe JSON integers.",
            ));
            continue;
        }
        enemy_damages += 1;
        let identity = rules.resolve(&d.weapon);
        if identity.alias_source.is_some() {
            damage_known += 1;
        } else {
            unknown.entry(identity.raw.clone()).or_default().push(r);
        }
        rows[i].damage += hp;
        rows[i].utility.damage(identity.damage_mechanism, hp);
        rows[i].evidence_refs.push(r);
        let item = damage_rows
            .entry((r.round_seq, p, identity.clone()))
            .or_insert_with(|| DamageAttribution {
                round_seq: r.round_seq,
                player_index: p,
                weapon: identity,
                health_damage: 0,
                evidence_refs: Vec::new(),
            });
        item.health_damage += hp;
        item.evidence_refs.push(r);
    }

    let mut equipment_seen = vec![Vec::<SourceRef>::new(); total];
    let mut unknown_equipment = BTreeMap::<String, Vec<SourceRef>>::new();
    for (index, e) in streams.core.player_economies.iter().enumerate() {
        let r = reference(StreamKey::PlayerEconomies, index, e.round_number, None);
        let Some(i) = cell(e.round_number, e.player_index) else {
            issues.push(bad_ref(r, CapabilityKey::Equipment));
            continue;
        };
        if ![e.start_money, e.money_spent, e.equipment_value]
            .into_iter()
            .all(safe_observed)
            || !u64::try_from(e.grenade_count).is_ok_and(|n| n <= MAX_SAFE_INTEGER)
        {
            issues.push(issue(
                IssueCode::FullObservationInvalid,
                Severity::Error,
                format!("playerEconomies[{index}]"),
                vec![r],
                &[
                    CapabilityKey::Equipment,
                    CapabilityKey::Economy,
                    CapabilityKey::Stats,
                ],
                "Verify that observed inventory numbers fit safe JSON integers.",
            ));
            continue;
        }
        let sample = EquipmentSample {
            start_money: e.start_money,
            money_spent: e.money_spent,
            equipment_value: e.equipment_value,
            economy_type: economy_type(e.eco_type),
            has_armor: e.has_armor,
            has_helmet: e.has_helmet,
            has_defuse_kit: e.has_defuse_kit,
            primary_weapon: e
                .primary_weapon
                .as_deref()
                .map(|w| rules.resolve_equipment(w)),
            secondary_weapon: e
                .secondary_weapon
                .as_deref()
                .map(|w| rules.resolve_equipment(w)),
            grenade_count: e.grenade_count,
            grenades: e.grenades.clone(),
        };
        for weapon in [&sample.primary_weapon, &sample.secondary_weapon]
            .into_iter()
            .flatten()
        {
            if weapon.canonical_key.is_none() {
                unknown_equipment
                    .entry(weapon.raw.clone())
                    .or_default()
                    .push(r);
            }
        }
        equipment_seen[i].push(r);
        rows[i].evidence_refs.push(r);
        if equipment_seen[i].len() == 1 {
            rows[i].equipment = Some(sample);
        } else if rows[i].equipment.as_ref() != Some(&sample) {
            rows[i].equipment = None;
        }
    }
    let mut equipment_samples = 0;
    for (i, refs) in equipment_seen.iter().enumerate() {
        let row = &rows[i];
        if row.equipment.is_some() {
            equipment_samples += 1;
        }
        if refs.len() != 1 {
            issues.push(issue(
                if refs.is_empty() {
                    IssueCode::EconomySampleMissing
                } else {
                    IssueCode::EconomySampleConflict
                },
                Severity::Warning,
                format!(
                    "playerEconomies[round={},player={}]",
                    row.round_seq, row.player_index
                ),
                refs.clone(),
                &[CapabilityKey::Equipment],
                "Retain matching duplicates once and absent/conflicting samples as null; verify upstream.",
            ));
        }
    }

    for (index, b) in streams.blinds.iter().enumerate() {
        let r = reference(StreamKey::Blinds, index, b.round_number, Some(b.tick));
        let (Some(i), Some(_)) = (
            cell(b.round_number, b.flasher_index),
            cell(b.round_number, b.flashed_index),
        ) else {
            issues.push(bad_ref(r, CapabilityKey::Utility));
            continue;
        };
        if !(0.0..=6.0).contains(&b.duration_seconds) {
            issues.push(bad_ref(r, CapabilityKey::Utility));
            continue;
        }
        if combat.players[b.flasher_index].team == combat.players[b.flashed_index].team {
            rows[i].utility.team_blind_seconds += b.duration_seconds;
        } else {
            rows[i].utility.enemy_blind_seconds += b.duration_seconds;
            rows[i].utility.enemy_blind_victims += 1;
        }
        rows[i].evidence_refs.push(r);
    }
    for (index, g) in streams.grenades.iter().enumerate() {
        let r = reference(
            StreamKey::Grenades,
            index,
            g.round_number,
            Some(g.throw_tick),
        );
        let Some(i) = cell(g.round_number, g.thrower_index) else {
            issues.push(bad_ref(r, CapabilityKey::Utility));
            continue;
        };
        let u = &mut rows[i].utility;
        u.grenades_thrown += 1;
        match g.grenade {
            wire::GrenadeType::Flashbang => u.flashes_thrown += 1,
            wire::GrenadeType::Smoke => u.smokes_thrown += 1,
            wire::GrenadeType::Molotov | wire::GrenadeType::Incendiary => u.fire_throws += 1,
            wire::GrenadeType::Hegrenade => u.he_throws += 1,
            wire::GrenadeType::Decoy => u.decoys_thrown += 1,
        };
        rows[i].evidence_refs.push(r);
    }

    let mut clutch_seen = vec![false; total];
    for (index, c) in streams.clutches.iter().enumerate() {
        let r = reference(StreamKey::Clutches, index, c.round_number, Some(c.tick));
        let Some(i) = cell(c.round_number, c.clutcher_index) else {
            issues.push(bad_ref(r, CapabilityKey::Clutches));
            continue;
        };
        if !(1..=5).contains(&c.opponent_count) || clutch_seen[i] {
            let refs = rows[i]
                .clutch
                .as_ref()
                .map_or(vec![r], |old| vec![old.reference, r]);
            issues.push(issue(
                IssueCode::ClutchConflict,
                Severity::Error,
                format!("clutches[{index}]"),
                refs,
                &[CapabilityKey::Clutches],
                "Verify the unique 1–5 opponent clutch observation.",
            ));
            rows[i].clutch = None;
            continue;
        }
        clutch_seen[i] = true;
        rows[i].clutch = Some(ClutchFact {
            reference: r,
            opponent_count: c.opponent_count,
            won: c.won,
            survived: c.survived,
            kill_count: c.kill_count,
        });
        rows[i].evidence_refs.push(r);
    }
    let mut order: Vec<_> = streams.bombs.iter().enumerate().collect();
    order.sort_unstable_by_key(|(i, b)| (b.round_number, b.tick, *i));
    let mut plant_by_round = BTreeMap::new();
    let mut resolved_bomb = BTreeSet::new();
    for (index, b) in order {
        let r = reference(StreamKey::Bombs, index, b.round_number, Some(b.tick));
        let target = b.actor_index.and_then(|a| cell(b.round_number, a));
        if b.actor_index.is_some() && target.is_none() {
            issues.push(bad_ref(r, CapabilityKey::Objectives));
            continue;
        }
        if matches!(
            b.event_type,
            wire::BombEventKind::PlantAbort | wire::BombEventKind::DefuseAbort
        ) {
            continue;
        }
        let valid = match b.event_type {
            wire::BombEventKind::Planted => {
                if let std::collections::btree_map::Entry::Vacant(e) =
                    plant_by_round.entry(b.round_number)
                {
                    e.insert(r);
                    true
                } else {
                    false
                }
            }
            wire::BombEventKind::Defused | wire::BombEventKind::Exploded => {
                plant_by_round.contains_key(&b.round_number) && resolved_bomb.insert(b.round_number)
            }
            _ => true,
        };
        if !valid {
            let refs = plant_by_round
                .get(&b.round_number)
                .map_or(vec![r], |p| vec![*p, r]);
            issues.push(issue(
                IssueCode::ObjectiveSequence,
                Severity::Error,
                format!("bombs[{index}]"),
                refs,
                &[CapabilityKey::Objectives],
                "Verify plant/defuse/explosion order; do not invent objectives.",
            ));
        }
        if let Some(i) = target {
            match b.event_type {
                wire::BombEventKind::Planted => rows[i].plants += 1,
                wire::BombEventKind::Defused => rows[i].defuses += 1,
                _ => {}
            }
            rows[i].evidence_refs.push(r);
        }
        objectives.push(ObjectiveFact {
            reference: r,
            event_type: b.event_type,
            actor_index: b.actor_index,
            site: b.site.as_ref().map(ToString::to_string),
        });
    }

    // Validate coverage of precomputed stats only. Never replace source-event
    // attribution with a preaggregated exporter count.
    let mut stats_seen = vec![false; width];
    for (index, s) in streams.player_stats.iter().enumerate() {
        let r = reference(StreamKey::PlayerStats, index, 0, None);
        if s.player_index >= width || stats_seen[s.player_index] || s.rounds != combat.rounds.len()
        {
            issues.push(issue(
                IssueCode::PlayerStatsCoverage,
                Severity::Error,
                format!("playerStats[{index}]"),
                vec![r],
                &[CapabilityKey::Stats],
                "Verify one covering stats observation per player; re-export if incomplete.",
            ));
        } else {
            stats_seen[s.player_index] = true;
        }
    }
    let stats_count = stats_seen.iter().filter(|&&v| v).count();
    if stats_count != width {
        issues.push(issue(
            IssueCode::PlayerStatsCoverage,
            Severity::Error,
            "playerStats".into(),
            vec![],
            &[CapabilityKey::Stats],
            "Verify one covering stats observation per player; re-export if incomplete.",
        ));
    }
    let unknown_equipment_aliases = !unknown_equipment.is_empty();
    for refs in unknown_equipment.into_values() {
        let first = refs[0];
        issues.push(issue(
            IssueCode::UnknownItemAlias,
            Severity::Warning,
            format!("playerEconomies[{}].weapon", first.index),
            refs,
            &[CapabilityKey::Equipment],
            "Resolve the observed inventory label using the pinned Game Data display catalog.",
        ));
    }
    for refs in unknown.into_values() {
        let first = refs[0];
        issues.push(issue(
            IssueCode::UnknownItemAlias,
            Severity::Warning,
            format!("{:?}[{}].weapon", first.stream, first.index),
            refs,
            &[CapabilityKey::Utility, CapabilityKey::Weapons],
            "Resolve this observed source alias against the versioned Game Data snapshot.",
        ));
    }
    for row in &mut rows {
        row.evidence_refs
            .sort_by_key(|r| (r.stream as u8, r.index, r.round_seq, r.tick));
        row.evidence_refs.dedup();
    }
    let has_fatal = issues.iter().any(|i| i.severity == Severity::Error);
    let mut capabilities = vec![
        coverage(
            CapabilityKey::Damage,
            enemy_damages,
            enemy_damages,
            "checked",
        ),
        coverage(
            CapabilityKey::Utility,
            damage_known + weapon_known,
            enemy_damages + enemy_kills,
            "observed_weapon_aliases",
        ),
        coverage(
            CapabilityKey::Economy,
            economy_round_samples,
            total,
            "observed_round_classifications",
        ),
        coverage(
            CapabilityKey::Equipment,
            equipment_samples,
            total,
            "observed_player_round_samples",
        ),
        coverage(
            CapabilityKey::Clutches,
            streams.clutches.len(),
            streams.clutches.len(),
            "checked",
        ),
        coverage(
            CapabilityKey::Objectives,
            objectives.len(),
            objectives.len(),
            "checked",
        ),
        coverage(
            CapabilityKey::Weapons,
            weapon_known,
            enemy_kills,
            "observed_weapon_aliases",
        ),
        // The three rich flags are required fields in the wire rows. A nonempty
        // source with no named active weapon is partial rather than missing.
        coverage(
            CapabilityKey::RichKills,
            rich_known,
            combat.kills.len(),
            "observed_named_active_weapon",
        ),
        coverage(
            CapabilityKey::Stats,
            stats_count,
            width,
            "checked_player_coverage",
        ),
    ];
    if unknown_equipment_aliases {
        let equipment = capabilities
            .iter_mut()
            .find(|c| c.key == CapabilityKey::Equipment)
            .unwrap();
        if equipment.state == CapabilityState::Available {
            equipment.state = CapabilityState::Partial;
        }
        equipment.reason = "unknown_inventory_alias";
    }
    if !combat.kills.is_empty() {
        let rich = capabilities
            .iter_mut()
            .find(|c| c.key == CapabilityKey::RichKills)
            .unwrap();
        rich.state = if rich_known > 0 {
            CapabilityState::Available
        } else {
            CapabilityState::Partial
        };
    }
    for issue in &issues {
        if issue.severity == Severity::Error {
            for c in &mut capabilities {
                if issue.capabilities.contains(&c.key) {
                    c.state = CapabilityState::Missing;
                    c.reason = "invalid_observation";
                }
            }
        }
    }
    let facts = (!has_fatal).then(|| FullFacts {
        facts_schema: "cs2dak-full-facts/1",
        game_data_snapshot_id: rules.snapshot_id.clone(),
        game_data_revision: rules.revision.clone(),
        combat: combat.clone(),
        player_rounds: rows,
        player_weapons: weapon_rows.into_values().collect(),
        player_round_weapons: round_weapon_rows
            .into_iter()
            .map(|((round_seq, _, _), weapon)| PlayerRoundWeaponFact { round_seq, weapon })
            .collect(),
        damage_attributions: damage_rows.into_values().collect(),
        rich_kills,
        objectives,
        man_states,
        man_advantage,
    });
    FullDerivation {
        facts,
        issues,
        capabilities,
    }
}
