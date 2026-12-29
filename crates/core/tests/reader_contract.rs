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
