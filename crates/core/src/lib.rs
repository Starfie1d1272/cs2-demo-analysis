//! Independent, deterministic CS2 single-map analysis. No filesystem/network/UI.
pub mod facts;
#[cfg(feature = "reader")]
pub mod full;
pub mod input;
pub mod quality;
#[cfg(feature = "reader")]
pub mod reader;
#[cfg(feature = "reader")]
pub mod rules;
#[cfg(feature = "reader")]
pub mod stats;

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

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum AnalysisResult {
    #[cfg(feature = "reader")]
    Ok {
        #[serde(flatten)]
        report: Report,
        facts: Box<full::FullFacts>,
    },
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

#[cfg(feature = "reader")]
pub const MAX_IDENTITY_BYTES: usize = 1024 * 1024;

/// Decode only the external identity, not the trusted facts. Both host
/// boundaries use this same bounded, strict decoder.
#[cfg(feature = "reader")]
pub fn parse_stats_identity(bytes: &[u8]) -> Result<stats::StatsIdentity, stats::StatsError> {
    use stats::{StatsError, StatsErrorCode};
    if bytes.len() > MAX_IDENTITY_BYTES {
        return Err(StatsError::new(StatsErrorCode::InvalidIdentity, "identity"));
    }
    serde_json::from_slice(bytes)
        .map_err(|_| StatsError::new(StatsErrorCode::InvalidIdentity, "identity"))
}

/// Owns only a trusted analyzed value, never the source ZIP or reader.
/// Sessions are created by analysis, not from caller-authored result values.
/// The immutable view can be serialized or cloned for display.
///
/// An externally constructed or edited result cannot create a session:
/// ```compile_fail
/// use cs2_demo_analysis::{AnalysisResult, AnalysisSession};
/// fn forge(result: AnalysisResult) -> AnalysisSession {
///     AnalysisSession { result }
/// }
/// ```
#[cfg(feature = "reader")]
pub struct AnalysisSession {
    result: AnalysisResult,
}

#[cfg(feature = "reader")]
impl AnalysisSession {
    /// Read-only analysis result view, with no mutable access to trusted facts.
    pub fn result(&self) -> &AnalysisResult {
        &self.result
    }

    /// Re-project with new caller-owned entity keys. Never accepts serialized
    /// facts, re-reads ZIPs, or promotes a partial analysis.
    pub fn to_stats(
        &self,
        identity: &stats::StatsIdentity,
    ) -> Result<stats::StatsProjection, stats::StatsError> {
        match &self.result {
            AnalysisResult::Ok { report, facts } => stats::derive_stats(report, facts, identity),
            _ => Err(stats::StatsError::new(
                stats::StatsErrorCode::UntrustedFullFacts,
                "quality",
            )),
        }
    }
}

/// Common serialized projection response for the native and WASM boundaries.
#[cfg(feature = "reader")]
#[derive(Serialize)]
#[serde(untagged)]
pub enum StatsResponse {
    Success {
        ok: bool,
        #[serde(flatten)]
        projection: Box<stats::StatsProjection>,
    },
    Failure {
        ok: bool,
        issues: Vec<stats::StatsError>,
    },
}

#[cfg(feature = "reader")]
impl From<Result<stats::StatsProjection, stats::StatsError>> for StatsResponse {
    fn from(value: Result<stats::StatsProjection, stats::StatsError>) -> Self {
        match value {
            Ok(projection) => Self::Success {
                ok: true,
                projection: Box::new(projection),
            },
            Err(issue) => Self::Failure {
                ok: false,
                issues: vec![issue],
            },
        }
    }
}
