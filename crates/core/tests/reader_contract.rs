#![cfg(feature = "reader")]
use cs2_demo_analysis::{AnalysisResult, input::Request, quality::IssueCode, reader};
use std::io::{Cursor, Read, Write};

fn public_fixture() -> Vec<u8> {
    std::fs::read(std::env::var_os("DAK_PUBLIC_FIXTURE").expect("public fixture path"))
        .expect("public fixture readable")
}

fn read_entry(bytes: &[u8], name: &str) -> Vec<u8> {
    let mut source = zip::ZipArchive::new(Cursor::new(bytes)).expect("fixture ZIP");
    let mut entry = source.by_name(name).expect("fixture entry");
    let mut content = Vec::new();
    entry
        .read_to_end(&mut content)
        .expect("fixture entry readable");
    content
}

fn replace_entry(bytes: &[u8], replaced: &str, replacement: &[u8]) -> Vec<u8> {
    let mut source = zip::ZipArchive::new(Cursor::new(bytes)).expect("fixture ZIP");
    let mut target = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..source.len() {
        let mut entry = source.by_index(i).unwrap();
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().unwrap().into_owned();
        target
            .start_file(&name, zip::write::SimpleFileOptions::default())
            .unwrap();
        if name == replaced {
            target.write_all(replacement).unwrap();
        } else {
            let mut content = Vec::new();
            entry.read_to_end(&mut content).unwrap();
            target.write_all(&content).unwrap();
        }
    }
    target.finish().unwrap().into_inner()
}

#[test]
fn malformed_zip_is_blocked_without_fabricated_metadata() {
    let result = reader::analyze_zip(b"not a zip", Request::Combat);
    let AnalysisResult::Blocked { report } = result else {
        panic!("invalid archive was accepted")
    };
    assert!(report.provenance.is_none());
    assert!(report.streams.is_empty());
    assert_eq!(report.issues[0].code, IssueCode::InputUnavailable);
    let inspection = reader::inspect_zip(b"not a zip");
    assert!(inspection.map_name.is_none());
    assert!(!inspection.issues.is_empty());
}

/// Real public baseline, copied only in memory into an adversarial ZIP.
/// This dev-only ZIP writer is not part of the runtime reader or SDK.
#[test]
#[ignore = "requires the checksum-verified public fixture from CI"]
fn noncombat_decode_failure_preserves_only_verified_combat() {
    use cs2_demo_analysis::{
        input::{StreamKey, StreamState},
        quality::{CapabilityKey, CapabilityState},
    };
    let bytes = public_fixture();
    let baseline = reader::analyze_zip(&bytes, Request::Combat);
    let AnalysisResult::Partial {
        combat: expected, ..
    } = baseline
    else {
        panic!("public combat baseline untrusted")
    };
    let manifest: cs2df_reader::Manifest =
        serde_json::from_slice(&read_entry(&bytes, "manifest.json")).unwrap();
    let corrupt =
        |stream: &str| replace_entry(&bytes, &manifest.files[stream], b"{ malformed stream");
    let damaged = corrupt("damages");
    let AnalysisResult::Partial { report, combat } = reader::analyze_zip(&damaged, Request::Full)
    else {
        panic!("noncombat failure must preserve trusted combat only")
    };
    assert_eq!(*combat, *expected);
    assert_eq!(
        report
            .streams
            .iter()
            .find(|s| s.key == StreamKey::Damages)
            .unwrap()
            .state,
        StreamState::Failed
    );
    assert_eq!(
        report
            .streams
            .iter()
            .filter(|s| s.state == StreamState::Loaded)
            .count(),
        10
    );
    let damage = report
        .issues
        .iter()
        .find(|i| i.code == IssueCode::StreamDecode)
        .unwrap();
    assert_eq!(damage.path, "damages");
    assert!(!damage.capabilities.contains(&CapabilityKey::Combat));
    assert_eq!(
        report
            .quality
            .capabilities
            .iter()
            .find(|c| c.key == CapabilityKey::Combat)
            .unwrap()
            .state,
        CapabilityState::Available
    );
    assert_eq!(
        report
            .quality
            .capabilities
            .iter()
            .find(|c| c.key == CapabilityKey::Stats)
            .unwrap()
            .state,
        CapabilityState::Missing
    );
    assert!(matches!(
        reader::analyze_zip(&corrupt("kills"), Request::Full),
        AnalysisResult::Blocked { .. }
    ));
}

/// Actual public fixture: public Rust API owns trusted facts while views remain
/// independent, unknown format minors retain only checked combat, and domain
/// partial results expose no consumer-available full capabilities.
#[test]
#[ignore = "requires the checksum-verified public fixture from CI"]
fn trusted_session_and_manifest_capability_boundaries() {
    use cs2_demo_analysis::{
        input::StreamState,
        quality::{CapabilityKey, CapabilityState, MAX_SAFE_INTEGER, Severity},
        stats::{StatsErrorCode, StatsIdentity, TeamEntityKeys},
    };
    let bytes = public_fixture();
    let session = reader::analyze_session(&bytes, Request::Full);
    let AnalysisResult::Ok { report, facts } = session.result() else {
        panic!("public full baseline untrusted")
    };
    // Independently read the fixture's actual wire rows (only in this test).
    let manifest: serde_json::Value =
        serde_json::from_slice(&read_entry(&bytes, "manifest.json")).unwrap();
    let provenance = report.provenance.as_ref().unwrap();
    assert_eq!(
        provenance.exporter_name.as_deref(),
        manifest["exporter"]["name"].as_str()
    );
    assert_eq!(
        Some(provenance.exporter_version.as_str()),
        manifest["exporter"]["version"].as_str()
    );
    assert_eq!(
        provenance.parser_name.as_deref(),
        manifest["parser"]["name"].as_str()
    );
    assert_eq!(
        Some(provenance.parser_version.as_str()),
        manifest["parser"]["version"].as_str()
    );
    assert_eq!(
        provenance.exported_at.as_deref(),
        manifest["exportedAt"].as_str()
    );
    assert_eq!(
        reader::inspect_zip(&bytes).provenance.as_ref(),
        Some(provenance)
    );
    let rounds_path = manifest["files"]["rounds"].as_str().unwrap();
    let raw_rounds: Vec<serde_json::Value> =
        serde_json::from_slice(&read_entry(&bytes, rounds_path)).unwrap();
    assert_eq!(raw_rounds.len(), facts.combat.rounds.len());
    for (raw, observed) in raw_rounds.iter().zip(&facts.combat.rounds) {
        assert_eq!(
            Some(u64::from(observed.source_round_number)),
            raw["roundNumber"].as_u64()
        );
        assert_eq!(Some(observed.result_tick), raw["endTick"].as_u64());
        assert_eq!(observed.end_reason.as_deref(), raw["endReason"].as_str());
    }
    let mut identity = StatsIdentity {
        map_key: "fixture:map".into(),
        match_key: "fixture:match".into(),
        team_entity_keys: TeamEntityKeys {
            team_a: "fixture:a".into(),
            team_b: "fixture:b".into(),
        },
        player_entity_keys: facts
            .combat
            .players
            .iter()
            .map(|p| (p.steam_id64.clone(), format!("fixture:{}", p.steam_id64)))
            .collect(),
    };
    let expected = serde_json::to_value(session.to_stats(&identity).unwrap()).unwrap();

    // Raw metadata remains observable even when a consumer cannot use it.
    // No fabricated date/reason, nor changes to the Stats trust/meaning.
    let mut raw_manifest = manifest.clone();
    raw_manifest["exportedAt"] = "not-a-timestamp".into();
    let mut raw_metadata_rounds = raw_rounds.clone();
    raw_metadata_rounds[0]["endReason"] = "".into();
    let changed = replace_entry(
        &bytes,
        "manifest.json",
        &serde_json::to_vec(&raw_manifest).unwrap(),
    );
    let changed = replace_entry(
        &changed,
        rounds_path,
        &serde_json::to_vec(&raw_metadata_rounds).unwrap(),
    );
    let metadata_session = reader::analyze_session(&changed, Request::Full);
    let AnalysisResult::Ok { report, facts } = metadata_session.result() else {
        panic!("non-statistical metadata changed trust")
    };
    assert_eq!(
        report.provenance.as_ref().unwrap().exported_at.as_deref(),
        Some("not-a-timestamp")
    );
    assert_eq!(facts.combat.rounds[0].end_reason.as_deref(), Some(""));
    assert_eq!(
        serde_json::to_value(metadata_session.to_stats(&identity).unwrap()).unwrap(),
        expected
    );

    raw_manifest.as_object_mut().unwrap().remove("exportedAt");
    let missing_manifest = replace_entry(
        &bytes,
        "manifest.json",
        &serde_json::to_vec(&raw_manifest).unwrap(),
    );
    let AnalysisResult::Blocked { report } = reader::analyze_zip(&missing_manifest, Request::Full)
    else {
        panic!("missing required manifest field accepted")
    };
    assert!(report.provenance.is_none());
    raw_metadata_rounds[0]
        .as_object_mut()
        .unwrap()
        .remove("endReason");
    let missing_round = replace_entry(
        &bytes,
        rounds_path,
        &serde_json::to_vec(&raw_metadata_rounds).unwrap(),
    );
    assert!(matches!(
        reader::analyze_zip(&missing_round, Request::Full),
        AnalysisResult::Blocked { .. }
    ));

    let mut untrusted = session.result().clone();
    let AnalysisResult::Ok { facts, .. } = &mut untrusted else {
        unreachable!()
    };
    facts.player_rounds[0].damage += 10000;
    assert_eq!(
        serde_json::to_value(session.to_stats(&identity).unwrap()).unwrap(),
        expected
    );
    identity.map_key = "fixture:rebound".into();
    let rebound = serde_json::to_value(session.to_stats(&identity).unwrap()).unwrap();
    assert_eq!(rebound["performance"]["mapKey"], "fixture:rebound");

    let mut forward = manifest.clone();
    forward["schemaVersion"] = "cs2-demo-format/3.3".into();
    let forward_zip = replace_entry(
        &bytes,
        "manifest.json",
        &serde_json::to_vec(&forward).unwrap(),
    );
    let inspected = reader::inspect_zip(&forward_zip);
    assert!(
        inspected
            .issues
            .iter()
            .any(|i| i.code == IssueCode::ForwardMinor && i.severity == Severity::Warning)
    );
    assert_eq!(inspected.tickrate, Some(64));
    let forward_session = reader::analyze_session(&forward_zip, Request::Full);
    let AnalysisResult::Partial { report, .. } = forward_session.result() else {
        panic!("unknown minor promoted to full")
    };
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == IssueCode::ForwardMinor && i.severity == Severity::Warning)
    );
    assert_eq!(
        report
            .streams
            .iter()
            .filter(|s| s.state == StreamState::Loaded)
            .count(),
        4
    );
    assert_eq!(
        forward_session.to_stats(&identity).unwrap_err().code,
        StatsErrorCode::UntrustedFullFacts
    );

    let mut unsafe_tick = manifest.clone();
    unsafe_tick["tickrate"] = serde_json::json!(MAX_SAFE_INTEGER + 1);
    let unsafe_zip = replace_entry(
        &bytes,
        "manifest.json",
        &serde_json::to_vec(&unsafe_tick).unwrap(),
    );
    let inspected = reader::inspect_zip(&unsafe_zip);
    assert_eq!(inspected.tickrate, None);
    assert!(
        inspected
            .issues
            .iter()
            .any(|i| i.code == IssueCode::TickrateInvalid && i.severity == Severity::Error)
    );
    assert!(matches!(
        reader::analyze_zip(&unsafe_zip, Request::Full),
        AnalysisResult::Blocked { .. }
    ));

    let stats_path = manifest["files"]["playerStats"].as_str().unwrap();
    let mut rows: Vec<serde_json::Value> =
        serde_json::from_slice(&read_entry(&bytes, stats_path)).unwrap();
    assert!(rows.pop().is_some());
    let domain_failure = replace_entry(&bytes, stats_path, &serde_json::to_vec(&rows).unwrap());
    let AnalysisResult::Partial { report, .. } =
        reader::analyze_zip(&domain_failure, Request::Full)
    else {
        panic!("incomplete player stats promoted")
    };
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == IssueCode::PlayerStatsCoverage && i.severity == Severity::Error)
    );
    assert_eq!(
        report
            .streams
            .iter()
            .filter(|s| s.state == StreamState::Loaded)
            .count(),
        11
    );
    assert!(
        report
            .quality
            .capabilities
            .iter()
            .all(|c| c.key == CapabilityKey::Combat || c.state == CapabilityState::Missing)
    );
}
