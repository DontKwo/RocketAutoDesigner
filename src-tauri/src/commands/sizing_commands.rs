use super::database_commands::cached_base_engines_map;
use crate::core::models::engine::{EngineSpec, ProvenanceEngine};
use crate::core::models::vehicle::{
    SizingRequest, SizingSweepResponse, TrajectorySimulationResult, VehicleConfiguration,
    VehicleSizingResult,
};
use crate::core::optimizer::{run_combinatorial_sizing as run_opt_sizing, run_sensitivity_sweep as run_opt_sweep, SensitivityCurveResponse};
use crate::core::physics::simulate_full_trajectory;
use crate::core::staging::evaluate_vehicle_configuration;
use std::borrow::Cow;
use std::collections::HashMap;

pub fn build_engines_map(custom_engines: &[ProvenanceEngine]) -> Result<HashMap<String, EngineSpec>, String> {
    let base = cached_base_engines_map()?;
    let mut map = base.clone();
    for eng in custom_engines {
        let spec = EngineSpec::from(eng);
        map.insert(spec.id.clone(), spec);
    }
    Ok(map)
}

fn resolve_engines_map(custom_engines: &[ProvenanceEngine]) -> Result<Cow<'static, HashMap<String, EngineSpec>>, String> {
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

#[tauri::command]
pub fn run_combinatorial_sizing(request: SizingRequest) -> Result<SizingSweepResponse, String> {
    let map = resolve_engines_map(&request.base_config.custom_engines)?;
    run_opt_sizing(&request, map.as_ref())
}

#[tauri::command]
pub fn evaluate_manual_architecture(config: VehicleConfiguration) -> Result<VehicleSizingResult, String> {
    let map = resolve_engines_map(&config.custom_engines)?;
    evaluate_vehicle_configuration(&config, map.as_ref())
}

#[tauri::command]
pub fn simulate_trajectory(config: VehicleConfiguration) -> Result<TrajectorySimulationResult, String> {
    let map = resolve_engines_map(&config.custom_engines)?;
    let sized = evaluate_vehicle_configuration(&config, map.as_ref())?;
    simulate_full_trajectory(
        &config,
        &sized.stages,
        &sized.fairing,
        map.as_ref(),
        sized.glow_kg,
        sized.total_dry_mass_kg,
    )
}

#[tauri::command]
pub fn run_sensitivity_sweep(
    baseline: VehicleConfiguration,
    sweep_parameter: String,
    range_min: f64,
    range_max: f64,
    steps: usize,
) -> Result<SensitivityCurveResponse, String> {
    let map = resolve_engines_map(&baseline.custom_engines)?;
    run_opt_sweep(&baseline, &sweep_parameter, range_min, range_max, steps, map.as_ref())
}
