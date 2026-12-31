use wasm_bindgen::prelude::*;

/// Unified WASM JSON command dispatcher across launch-vehicle sizing and OpenFOAM aero/CFD.
#[wasm_bindgen]
pub fn dispatch_api(cmd: &str, body_json: &str) -> Result<String, JsValue> {
    rocket_cfd::dispatch::dispatch_api(cmd, body_json)
        .map_err(|err| JsValue::from_str(&err))
}
