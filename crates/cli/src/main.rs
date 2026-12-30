use cs2_demo_analysis::{
    ANALYSIS_VERSION, AnalysisResult, MAX_IDENTITY_BYTES, RESULT_SCHEMA, SEMANTIC_PROFILE,
    StatsResponse,
    input::Request,
    parse_stats_identity, reader,
    stats::{StatsError, StatsErrorCode},
};
use serde::Serialize;
use serde_json::json;
use std::{
    fs::File,
    io::{Read, Write},
    process::ExitCode,
};

fn emit<T: Serialize>(data: &T, code: u8) -> ExitCode {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    if serde_json::to_writer(&mut lock, data).is_err() || lock.write_all(b"\n").is_err() {
        return ExitCode::from(6);
    }
    ExitCode::from(code)
}
fn usage() -> ExitCode {
    emit(
        &json!({"resultSchema":"cs2dak-cli-error/1","code":"INVALID_ARGUMENT","usage":"dak inspect <zip> --json | dak analyze <zip> --request combat|full --json | dak stats <zip> --identity <identity.json> --json | dak schema | dak version --json"}),
        2,
    )
}
fn read_bounded(path: &str, limit: u64) -> std::io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}
fn read(path: &str) -> std::io::Result<Vec<u8>> {
    read_bounded(path, reader::max_archive_bytes())
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let Some(args): Option<Vec<&str>> = args.iter().map(|arg| arg.to_str()).collect() else {
        return usage();
    };
    match args.as_slice() {
        ["version", "--json"] => emit(
            &json!({"resultSchema":"cs2dak-version/1","version":ANALYSIS_VERSION,"analysisResultSchema":RESULT_SCHEMA,"semanticProfile":SEMANTIC_PROFILE}),
            0,
        ),
        ["schema"] => {
            let value: serde_json::Value = serde_json::from_str(include_str!(
                "../../../contracts/analysis-result-v1.schema.json"
            ))
            .expect("checked contract JSON");
            emit(&value, 0)
        }
        ["inspect", path, "--json"] => match read(path) {
            Ok(bytes) => {
                let result = reader::inspect_zip(&bytes);
                let code = if result
                    .issues
                    .iter()
                    .any(|i| i.severity == cs2_demo_analysis::quality::Severity::Error)
                {
                    2
                } else {
                    0
                };
                emit(&result, code)
            }
            Err(_) => emit(
                &json!({"resultSchema":"cs2dak-inspect/1","provenance":null,"mapName":null,"tickrate":null,"streams":[],"issues":[{"code":"INPUT_UNAVAILABLE","severity":"error","path":"archive","refs":[],"capabilities":["combat","stats"],"nextAction":"Verify that the ZIP is readable."}]}),
                2,
            ),
        },
        ["analyze", path, "--request", mode, "--json"] => {
            let request = match *mode {
                "combat" => Request::Combat,
                "full" => Request::Full,
                _ => return usage(),
            };
            let result = match read(path) {
                Ok(bytes) => reader::analyze_zip(&bytes, request),
                Err(_) => reader::unavailable(request),
            };
            let code = match result {
                AnalysisResult::Blocked { .. } => 2,
                AnalysisResult::Ok { .. } => 0,
                _ if request == Request::Full => 3,
                _ => 0,
            };
            emit(&result, code)
        }
        ["stats", path, "--identity", identity_path, "--json"] => {
            let identity = match read_bounded(identity_path, MAX_IDENTITY_BYTES as u64) {
                Ok(bytes) => parse_stats_identity(&bytes),
                Err(_) => Err(StatsError {
                    code: StatsErrorCode::InvalidIdentity,
                    path: "identity".into(),
                }),
            };
            let identity = match identity {
                Ok(value) => value,
                Err(error) => return emit(&StatsResponse::from(Err(error)), 2),
            };
            let session = match read(path) {
                Ok(bytes) => reader::analyze_session(&bytes, Request::Full),
                Err(_) => {
                    return emit(
                        &StatsResponse::from(Err(StatsError {
                            code: StatsErrorCode::UntrustedFullFacts,
                            path: "quality".into(),
                        })),
                        2,
                    );
                }
            };
            let projected = session.to_stats(&identity);
            let code = if projected.is_ok() {
                0
            } else if matches!(session.result(), AnalysisResult::Blocked { .. })
                || projected
                    .as_ref()
                    .is_err_and(|e| e.code == StatsErrorCode::InvalidIdentity)
            {
                2
            } else {
                3
            };
            emit(&StatsResponse::from(projected), code)
        }
        _ => usage(),
    }
}
