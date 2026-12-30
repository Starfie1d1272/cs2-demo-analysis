use cs2_demo_analysis::facts::{KastReason, OpeningDuel};
use cs2_demo_analysis::input::{
    CombatInput, Economy, KillObservation, MatchObservation, PlayerObservation, Request,
    RoundObservation, Side, SourceProvenance, Team, required_streams,
};
use cs2_demo_analysis::quality::IssueCode;
use cs2_demo_analysis::{AnalysisResult, analyze_combat};

fn kill(tick: u64, killer: Option<usize>, victim: usize) -> KillObservation {
    KillObservation {
        source_round_number: 1,
        tick,
        killer_index: killer,
        victim_index: victim,
        assister_index: None,
        flash_assister_index: None,
        flash_assist: false,
        headshot: false,
        weapon: "ak47".into(),
        source_trade_kill: false,
        source_trade_death: false,
    }
}

fn input(kills: Vec<KillObservation>) -> CombatInput {
    let players = (0..4)
        .map(|i| PlayerObservation {
            steam_id64: (76561198000000001u64 + i).to_string(),
            name: format!("fixture-{i}"),
            team: if i < 2 { Team::A } else { Team::B },
        })
        .collect();
    CombatInput {
        source: SourceProvenance {
            schema_version: "cs2-demo-format/3.2".into(),
            exporter_name: None,
            exporter_version: "6.2.0".into(),
            parser_name: None,
            parser_version: "fixture".into(),
            exported_at: None,
            archive_sha256: None,
            declared_demo_sha256: None,
        },
        match_row: MatchObservation {
            map_name: "de_fixture".into(),
            tick_rate_hz: 64,
            team_a_name: Some("A".into()),
            team_b_name: Some("B".into()),
            team_a_score: 1,
            team_b_score: 0,
        },
        players,
        rounds: vec![RoundObservation {
            source_round_number: 1,
            start_tick: 1,
            freeze_end_tick: 50,
            end_reason: None,
            result_tick: 1000,
            team_a_side: Side::T,
            team_b_side: Side::Ct,
            team_a_score_before: 0,
            team_b_score_before: 0,
            team_a_economy: Some(Economy::Pistol),
            team_b_economy: Some(Economy::Pistol),
            winner: Team::A,
            winner_side: Side::T,
        }],
        kills,
    }
}

#[test]
fn six_second_inclusive_trade_uses_canonical_membership_and_kast() {
    // World flags were false: derive from two events, preserve inputs, and explain disagreement.
    for (tickrate, delta) in [(64, 0), (64, 1), (128, 0), (128, 1)] {
        let mut data = input(vec![
            kill(100, Some(0), 2),
            kill(100 + 6 * tickrate + delta, Some(3), 0),
        ]);
        data.match_row.tick_rate_hz = tickrate as u32;
        let AnalysisResult::Partial { report, combat } = analyze_combat(&data, Request::Combat)
        else {
            panic!("valid combat blocked")
        };
        assert_eq!(combat.trades.len(), usize::from(delta == 0));
        assert_eq!(combat.player_rounds[3].trade_kills, u32::from(delta == 0));
        assert_eq!(combat.player_rounds[2].traded_deaths, u32::from(delta == 0));
        assert_eq!(combat.player_rounds[2].kast, delta == 0);
        if delta == 0 {
            assert_eq!(combat.trades[0].teammate_death.index, 0);
            assert_eq!(combat.trades[0].trade_kill.index, 1);
            assert!(
                combat.player_rounds[2]
                    .kast_reasons
                    .contains(&KastReason::Traded)
            );
            assert!(
                report
                    .issues
                    .iter()
                    .any(|i| i.code == IssueCode::SourceTradeFlagMismatch)
            );
        }
        assert!(
            data.kills
                .iter()
                .all(|k| !k.source_trade_kill && !k.source_trade_death)
        );
    }
}

#[test]
fn same_tick_uses_source_order_not_player_id() {
    let a = kill(100, Some(0), 2);
    let b = kill(100, Some(3), 0);
    let AnalysisResult::Partial { combat: first, .. } =
        analyze_combat(&input(vec![a.clone(), b.clone()]), Request::Combat)
    else {
        panic!("blocked")
    };
    let AnalysisResult::Partial {
        combat: reversed, ..
    } = analyze_combat(&input(vec![b, a]), Request::Combat)
    else {
        panic!("blocked")
    };
    assert_eq!(first.trades.len(), 1);
    assert!(reversed.trades.is_empty());
    assert_eq!(first.player_rounds[0].opening_duel, OpeningDuel::Won);
    assert_eq!(reversed.player_rounds[3].opening_duel, OpeningDuel::Won);
}

#[test]
fn non_enemy_events_count_death_and_canonical_non_suicide_assist_only() {
    let mut teamkill = kill(102, Some(0), 1);
    teamkill.assister_index = Some(2);
    let mut suicide = kill(103, Some(0), 0);
    suicide.assister_index = Some(2);
    let world = kill(100, None, 2);
    let enemy = kill(101, Some(0), 3);
    let AnalysisResult::Partial { combat, .. } = analyze_combat(
        &input(vec![world, enemy, teamkill, suicide]),
        Request::Combat,
    ) else {
        panic!("blocked")
    };
    assert_eq!(combat.player_rounds.iter().map(|p| p.kills).sum::<u32>(), 1);
    assert_eq!(
        combat.player_rounds.iter().map(|p| p.deaths).sum::<u32>(),
        4
    );
    assert_eq!(
        combat.player_rounds.iter().map(|p| p.assists).sum::<u32>(),
        1
    );
    assert_eq!(combat.openings[0].kill.index, 1);
    assert!(combat.trades.is_empty());
}

#[test]
fn result_tick_tail_kept_but_next_round_start_excluded() {
    let mut data = input(vec![kill(1050, Some(0), 2)]);
    let mut next = data.rounds[0].clone();
    next.source_round_number = 2;
    next.start_tick = 1100;
    next.freeze_end_tick = 1200;
    next.result_tick = 2000;
    next.team_a_score_before = 1;
    next.winner = Team::B;
    next.winner_side = Side::Ct;
    data.rounds.push(next);
    data.match_row.team_b_score = 1;
    assert!(matches!(
        analyze_combat(&data, Request::Combat),
        AnalysisResult::Partial { .. }
    ));
    data.kills[0].tick = 1100;
    let AnalysisResult::Blocked { report } = analyze_combat(&data, Request::Combat) else {
        panic!("bad window accepted")
    };
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == IssueCode::EventOutsideWindow)
    );
}

#[test]
fn invalid_map_returns_no_partial_facts() {
    let mut data = input(vec![kill(100, Some(0), 2), kill(101, Some(1), 2)]);
    data.match_row.team_a_score = 99;
    let result = analyze_combat(&data, Request::Full);
    let AnalysisResult::Blocked { ref report } = result else {
        panic!("invalid map accepted")
    };
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == IssueCode::DuplicateDeath)
    );
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == IssueCode::RoundResultsUntrusted)
    );
    let json = serde_json::to_value(result).unwrap();
    assert_eq!(json["status"], "blocked");
    assert!(json.get("combat").is_none());
}

#[test]
fn full_request_cannot_masquerade_as_complete() {
    let result = analyze_combat(&input(vec![]), Request::Full);
    let AnalysisResult::Partial { ref report, .. } = result else {
        panic!("valid combat blocked")
    };
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == IssueCode::FullNotEvaluated)
    );
    assert_eq!(required_streams(Request::Combat).len(), 4);
    assert_eq!(required_streams(Request::Full).len(), 11);
    let json = serde_json::to_value(result).unwrap();
    assert_eq!(json["status"], "partial");
    assert!(json.get("facts").is_none());
}

#[test]
fn derived_cardinality_and_json_tick_limits_block_before_derivation() {
    use cs2_demo_analysis::quality::MAX_SAFE_INTEGER;
    let mut data = input(vec![]);
    let template = data.rounds[0].clone();
    data.players = (0..317)
        .map(|i| PlayerObservation {
            steam_id64: (76561198000000001u64 + i as u64).to_string(),
            name: format!("fixture-{i}"),
            team: if i % 2 == 0 { Team::A } else { Team::B },
        })
        .collect();
    data.rounds = (0..316)
        .map(|i| RoundObservation {
            source_round_number: i + 1,
            start_tick: u64::from(i) * 1000 + 1,
            freeze_end_tick: u64::from(i) * 1000 + 50,
            result_tick: u64::from(i) * 1000 + 1000,
            team_a_score_before: i,
            ..template.clone()
        })
        .collect();
    data.match_row.team_a_score = 316;
    let AnalysisResult::Blocked { report } = analyze_combat(&data, Request::Combat) else {
        panic!("derived allocation limit ignored")
    };
    assert_eq!(report.issues.len(), 1);
    assert_eq!(report.issues[0].code, IssueCode::InputLimit);

    let mut data = input(vec![kill(MAX_SAFE_INTEGER + 1, Some(0), 2)]);
    data.rounds[0].result_tick = MAX_SAFE_INTEGER + 1;
    let AnalysisResult::Blocked { report } = analyze_combat(&data, Request::Combat) else {
        panic!("unsafe JS integer accepted")
    };
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == IssueCode::EventOutsideWindow)
    );
}
