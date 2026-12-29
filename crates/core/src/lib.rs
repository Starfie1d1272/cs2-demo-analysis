//! Independent, deterministic CS2 single-map analysis. No filesystem/network/UI.
pub mod facts;
pub mod input;
pub mod quality;
#[cfg(feature = "reader")]
pub mod reader;

use facts::CombatFacts;
use input::{CombatInput, Request, SourceProvenance};
use quality::{CapabilityKey, Issue, IssueCode, Quality, Severity};
use serde::Serialize;

pub const RESULT_SCHEMA: &str = "cs2dak-analysis/1";
pub const ANALYSIS_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SEMANTIC_PROFILE: &str = "dak-stable/3";

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub result_schema: &'static str,
    pub request: Request,
    pub analysis_version: &'static str,
    pub semantic_profile: &'static str,
    pub provenance: Option<SourceProvenance>,
    pub streams: Vec<input::StreamObservation>,
    pub quality: Quality,
    pub issues: Vec<Issue>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum AnalysisResult {
    Partial {
        #[serde(flatten)]
        report: Report,
        combat: Box<CombatFacts>,
    },
    Blocked {
        #[serde(flatten)]
        report: Report,
    },
}

/// The first supported slice is combat. A request for complete analysis cannot
/// pretend to provide full/official Evidence solely from combat observations.
pub fn analyze_combat(input: &CombatInput, request: Request) -> AnalysisResult {
    let mut issues = quality::validate_combat(input);
    let trusted = !issues.iter().any(|issue| issue.severity == Severity::Error);
    let mut report = Report {
        result_schema: RESULT_SCHEMA,
        request,
        analysis_version: ANALYSIS_VERSION,
        semantic_profile: SEMANTIC_PROFILE,
        provenance: Some(input.source.clone()),
        streams: input::FULL_STREAMS
            .iter()
            .map(|&key| input::StreamObservation {
                key,
                state: if input::COMBAT_STREAMS.contains(&key) {
                    input::StreamState::Loaded
                } else {
                    input::StreamState::Unloaded
                },
            })
            .collect(),
        quality: quality::combat_quality(input, trusted, request == Request::Full),
        issues: Vec::new(),
    };
    if !trusted {
        report.issues = issues;
        return AnalysisResult::Blocked { report };
    }
    let (combat, warnings) = facts::derive_combat(input);
    issues.extend(warnings);
    if request == Request::Full {
        issues.push(Issue {
            code: IssueCode::FullNotEvaluated, severity: Severity::Warning,
            path: "request".into(), refs: Vec::new(),
            capabilities: vec![CapabilityKey::Stats],
            next_action: "Complete analysis requires the remaining streams and validated full analysis.",
        });
    }
    report.issues = issues;
    AnalysisResult::Partial {
        report,
        combat: Box::new(combat),
    }
}
