use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::models::engine::{EngineSpec, ProvenanceEngine};
use crate::models::vehicle::ProvenanceVehicle;

static CACHED_VEHICLES: OnceLock<Result<Vec<ProvenanceVehicle>, String>> = OnceLock::new();
static CACHED_ENGINES: OnceLock<Result<Vec<ProvenanceEngine>, String>> = OnceLock::new();
static CACHED_ENGINE_MAP: OnceLock<Result<HashMap<String, EngineSpec>, String>> = OnceLock::new();

/// Return cached embedded heritage launch vehicles.
pub fn cached_heritage_vehicles() -> Result<&'static [ProvenanceVehicle], String> {
    CACHED_VEHICLES
        .get_or_init(|| {
            let raw_json = include_str!("../data/vehicles.json");
            let mut vehicles: Vec<ProvenanceVehicle> =
                serde_json::from_str(raw_json).map_err(|err| format!("Failed to parse vehicles.json: {err}"))?;
            for veh in &mut vehicles {
                if veh.launch_success_rate.value > 1.0 {
                    veh.launch_success_rate.value = (veh.launch_success_rate.value / 100.0).clamp(0.0, 1.0);
                }
            }
            Ok(vehicles)
        })
        .as_deref()
        .map_err(|err| err.clone())
}

/// Return cached embedded heritage rocket engines.
pub fn cached_heritage_engines() -> Result<&'static [ProvenanceEngine], String> {
    CACHED_ENGINES
        .get_or_init(|| {
            let raw_json = include_str!("../data/engines.json");
            serde_json::from_str(raw_json).map_err(|err| format!("Failed to parse engines.json: {err}"))
        })
        .as_deref()
        .map_err(|err| err.clone())
}

/// Return cached EngineSpec map keyed by engine ID.
pub fn cached_base_engines_map() -> Result<&'static HashMap<String, EngineSpec>, String> {
    CACHED_ENGINE_MAP
        .get_or_init(|| {
            let engines = cached_heritage_engines()?;
            let mut map = HashMap::with_capacity(engines.len());
            for eng in engines {
                let spec = EngineSpec::from(eng);
                map.insert(spec.id.clone(), spec);
            }
            Ok(map)
        })
        .as_ref()
        .map_err(|err| err.clone())
}

/// Merge custom user engines onto the cached base engine map.
pub fn resolve_engines_map(custom_engines: &[ProvenanceEngine]) -> Result<Cow<'static, HashMap<String, EngineSpec>>, String> {
    let base = cached_base_engines_map()?;
    if custom_engines.is_empty() {
        return Ok(Cow::Borrowed(base));
    }
    let mut map = base.clone();
    for eng in custom_engines {
        let spec = EngineSpec::from(eng);
        map.insert(spec.id.clone(), spec);
    }
    Ok(Cow::Owned(map))
}
