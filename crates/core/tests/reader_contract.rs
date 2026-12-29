#![cfg(feature = "reader")]
use cs2_demo_analysis::{AnalysisResult, input::Request, quality::IssueCode, reader};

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
    use std::io::{Cursor, Read, Write};
    let bytes = std::fs::read(std::env::var_os("DAK_PUBLIC_FIXTURE").expect("public fixture path"))
        .expect("public fixture readable");
    let baseline = reader::analyze_zip(&bytes, Request::Combat);
    let AnalysisResult::Partial {
        combat: expected, ..
    } = baseline
    else {
        panic!("public combat baseline untrusted")
    };
    let corrupt = |stream: &str| {
        let mut source = zip::ZipArchive::new(Cursor::new(&bytes)).expect("fixture ZIP");
        let manifest: cs2df_reader::Manifest =
            serde_json::from_reader(source.by_name("manifest.json").unwrap()).unwrap();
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
            if name == manifest.files[stream] {
                target.write_all(b"{ malformed stream").unwrap();
            } else {
                let mut content = Vec::new();
                entry.read_to_end(&mut content).unwrap();
                target.write_all(&content).unwrap();
            }
        }
        target.finish().unwrap().into_inner()
    };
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
