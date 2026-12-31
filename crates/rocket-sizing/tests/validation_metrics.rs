use rocket_sizing::api::validate_heritage_models;
use serde_json::{Map, Value};
use std::path::PathBuf;

fn metrics_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/validation_metrics.json")
}

fn rounded_metrics() -> Map<String, Value> {
    let summary = validate_heritage_models().expect("validation runs");
    let mut value = serde_json::to_value(&summary).expect("summary serializes");
    let object = value.as_object_mut().expect("summary is an object");
    let entry_count = object.get("entries").and_then(Value::as_array).map_or(0, Vec::len);
    let mut out = Map::new();
    out.insert("vehicle_count".to_string(), Value::from(entry_count));
    for (key, val) in object.iter() {
        if let Some(num) = val.as_f64() {
            out.insert(key.clone(), Value::from((num * 100.0).round() / 100.0));
        }
    }
    out
}

#[test]
fn published_validation_metrics_match_the_model() {
    let current = rounded_metrics();
    if std::env::var("UPDATE_VALIDATION_METRICS").is_ok() {
        let text = serde_json::to_string_pretty(&Value::Object(current)).expect("metrics serialize");
        std::fs::write(metrics_path(), text + "\n").expect("metrics file writes");
        return;
    }
    let raw = std::fs::read_to_string(metrics_path()).expect("docs/validation_metrics.json exists");
    let published: Map<String, Value> = serde_json::from_str(&raw).expect("metrics file parses");
    assert_eq!(
        published.keys().collect::<Vec<_>>(),
        current.keys().collect::<Vec<_>>(),
        "metric keys changed: rerun with UPDATE_VALIDATION_METRICS=1"
    );
    for (key, val) in &current {
        let now = val.as_f64().expect("metric is a number");
        let then = published[key].as_f64().expect("published metric is a number");
        assert!(
            (now - then).abs() <= 0.05,
            "{key}: model gives {now}, docs/validation_metrics.json says {then}. Rerun with UPDATE_VALIDATION_METRICS=1 and update docs/MODEL_VALIDATION.md"
        );
    }
}
