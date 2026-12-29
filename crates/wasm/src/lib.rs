//! The only WebAssembly boundary: no separate facts or parsing algorithm.
use cs2_demo_analysis::{input::Request, reader};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn analyze_zip(bytes: &[u8], request: &str) -> Result<String, JsValue> {
    let request = match request {
        "combat" => Request::Combat,
        "full" => Request::Full,
        _ => return Err(JsValue::from_str("INVALID_ARGUMENT")),
    };
    serde_json::to_string(&reader::analyze_zip(bytes, request))
        .map_err(|_| JsValue::from_str("INTERNAL_ERROR"))
}

#[wasm_bindgen]
pub fn inspect_zip(bytes: &[u8]) -> Result<String, JsValue> {
    serde_json::to_string(&reader::inspect_zip(bytes))
        .map_err(|_| JsValue::from_str("INTERNAL_ERROR"))
}
