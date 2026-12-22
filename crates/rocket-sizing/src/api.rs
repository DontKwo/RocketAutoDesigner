use std::collections::HashMap;

use rocket_catalog::{
    cached_base_engines_map, cached_heritage_engines, cached_heritage_vehicles, resolve_engines_map,
    EngineSpec, HeritageValidationSummary, ProvenanceEngine, ProvenanceVehicle, RecoveryMode,
    SizingRequest, SizingSweepResponse, TankMaterialPreset, TrajectorySimulationResult,
    VehicleConfiguration, VehicleCostBreakdown, VehicleSizingResult,
};

use crate::cost_engine::{compute_vehicle_cost_breakdown, CostModelParameters};
use crate::optimizer::{
    run_combinatorial_sizing as run_opt_sizing, run_sensitivity_sweep as run_opt_sweep,
    SensitivityCurveResponse,
};
use crate::packaging::{
    solve_engine_circle_packing as solve_pack, BaseLayoutResult, EnginePlacementInput,
    PackingConstraints,
};
use crate::physics::simulate_full_trajectory;
use crate::rubber_engine::scale_rubber_engine_spec as scale_rubber_core;
use crate::staging::evaluate_vehicle_configuration;
pub use crate::validation::validate_heritage_models_with_options;

/// Return all embedded heritage launch vehicles.
pub fn get_heritage_vehicles() -> Result<Vec<ProvenanceVehicle>, String> {
    cached_heritage_vehicles().map(|items| items.to_vec())
}

/// Return all embedded heritage rocket engines.
pub fn get_heritage_engines() -> Result<Vec<ProvenanceEngine>, String> {
    cached_heritage_engines().map(|items| items.to_vec())
}

/// Validate models with default calibration terms enabled.
pub fn validate_heritage_models() -> Result<HeritageValidationSummary, String> {
    validate_heritage_models_with_options(true)
}

/// Validate models with explicit calibration toggle.
pub fn validate_heritage_models_opts(use_calibration: bool) -> Result<HeritageValidationSummary, String> {
    validate_heritage_models_with_options(use_calibration)
}

/// Merge custom engines onto base heritage engine specs.
pub fn build_engines_map(custom_engines: &[ProvenanceEngine]) -> Result<HashMap<String, EngineSpec>, String> {
    let base = cached_base_engines_map()?;
    let mut merged = base.clone();
    for eng in custom_engines {
        let spec = EngineSpec::from(eng);
        merged.insert(spec.id.clone(), spec);
    }
    Ok(merged)
}

/// Run multi-architecture combinatorial launch vehicle sweep.
pub fn run_combinatorial_sizing(request: SizingRequest) -> Result<SizingSweepResponse, String> {
    let map = resolve_engines_map(&request.base_config.custom_engines)?;
    run_opt_sizing(&request, map.as_ref())
}

/// Evaluate a single explicit vehicle configuration.
pub fn evaluate_manual_architecture(config: VehicleConfiguration) -> Result<VehicleSizingResult, String> {
    let map = resolve_engines_map(&config.custom_engines)?;
    evaluate_vehicle_configuration(&config, map.as_ref())
}

/// Simulate ascent trajectory from liftoff through SECO.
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

/// Sweep a single parameter across a bounded range for trade studies.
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

/// Solve non-overlapping engine circle packing within stage aft base.
pub fn solve_engine_circle_packing(
    stage_diameter: f64,
    engines: Vec<EnginePlacementInput>,
    constraints: PackingConstraints,
) -> Result<BaseLayoutResult, String> {
    solve_pack(stage_diameter, &engines, &constraints)
}

/// Compute DDT&E and recurring flight cost breakdown.
pub fn compute_cost_model(
    vehicle: VehicleSizingResult,
    parameters: CostModelParameters,
) -> Result<VehicleCostBreakdown, String> {
    let map = cached_base_engines_map()?;
    let materials = vec![TankMaterialPreset::AlLi2195; vehicle.stages.len()];
    let recoveries: Vec<RecoveryMode> = vehicle
        .stages
        .iter()
        .map(|st| {
            if st.recovery_propellant_kg > 0.0 {
                RecoveryMode::DownrangeLandingAsds
            } else {
                RecoveryMode::Expendable
            }
        })
        .collect();
    Ok(compute_vehicle_cost_breakdown(
        &vehicle,
        map,
        &materials,
        &recoveries,
        &parameters,
    ))
}

/// Scale a reference engine using Bartz/chamber-pressure scaling laws.
pub fn scale_rubber_engine(
    reference_engine: ProvenanceEngine,
    target_thrust_vac_n: f64,
    chamber_pressure_override_bar: Option<f64>,
) -> Result<ProvenanceEngine, String> {
    scale_rubber_core(&reference_engine, target_thrust_vac_n, chamber_pressure_override_bar)
}
