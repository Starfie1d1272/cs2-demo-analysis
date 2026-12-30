//! The only WebAssembly boundary: no separate facts or parsing algorithm.
use cs2_demo_analysis::{
    AnalysisSession, StatsResponse, input::Request, parse_stats_identity, reader,
};
use wasm_bindgen::prelude::*;

fn parse_request(request: &str) -> Result<Request, JsValue> {
    match request {
        "combat" => Ok(Request::Combat),
        "full" => Ok(Request::Full),
        _ => Err(JsValue::from_str("INVALID_ARGUMENT")),
    }
}

#[wasm_bindgen]
pub fn required_streams(request: &str) -> Result<String, JsValue> {
    serde_json::to_string(cs2_demo_analysis::input::required_streams(parse_request(
        request,
    )?))
    .map_err(|_| JsValue::from_str("INTERNAL_ERROR"))
}

/// Owns the trusted analyzed Rust value only, never the ZIP or reader.
#[wasm_bindgen]
pub struct AnalysisHandle {
    session: AnalysisSession,
}

#[wasm_bindgen]
impl AnalysisHandle {
    pub fn to_stats(&self, identity_json: &str) -> Result<String, JsValue> {
        let result = parse_stats_identity(identity_json.as_bytes())
            .and_then(|identity| self.session.to_stats(&identity));
        serde_json::to_string(&StatsResponse::from(result))
            .map_err(|_| JsValue::from_str("INTERNAL_ERROR"))
    }

    pub fn result_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(self.session.result())
            .map_err(|_| JsValue::from_str("INTERNAL_ERROR"))
    }
}

#[wasm_bindgen]
pub fn analyze_session(bytes: &[u8], request: &str) -> Result<AnalysisHandle, JsValue> {
    Ok(AnalysisHandle {
        session: reader::analyze_session(bytes, parse_request(request)?),
    })
}

#[wasm_bindgen]
pub fn analyze_zip(bytes: &[u8], request: &str) -> Result<String, JsValue> {
    analyze_session(bytes, request)?.result_json()
}

#[wasm_bindgen]
pub fn inspect_zip(bytes: &[u8]) -> Result<String, JsValue> {
    serde_json::to_string(&reader::inspect_zip(bytes))
        .map_err(|_| JsValue::from_str("INTERNAL_ERROR"))
}
