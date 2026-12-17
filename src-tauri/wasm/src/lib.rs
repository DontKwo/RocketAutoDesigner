use rocket_sizer_core::commands::{
    cost_commands,
    database_commands::{self, ValidationOptionsArgs},
    geometry_commands, propulsion_commands, sizing_commands,
};
use rocket_sizer_core::core::cost_engine::CostModelParameters;
use rocket_sizer_core::core::models::engine::ProvenanceEngine;
use rocket_sizer_core::core::models::vehicle::{
    SizingRequest, VehicleConfiguration, VehicleSizingResult,
};
use rocket_sizer_core::core::packaging::{EnginePlacementInput, PackingConstraints};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
struct EvalManualArgs {
    config: VehicleConfiguration,
}

#[derive(Deserialize)]
struct CombSizingArgs {
    request: SizingRequest,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SensitivityArgs {
    baseline: VehicleConfiguration,
    sweep_parameter: String,
    range_min: f64,
    range_max: f64,
    steps: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackingArgs {
    stage_diameter: f64,
    engines: Vec<EnginePlacementInput>,
    constraints: PackingConstraints,
}

#[derive(Deserialize)]
struct CostArgs {
    vehicle: VehicleSizingResult,
    parameters: CostModelParameters,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RubberArgs {
    reference_engine: ProvenanceEngine,
    target_thrust_vac_n: f64,
    chamber_pressure_override_bar: Option<f64>,
}

fn parse_args<T: for<'de> Deserialize<'de>>(body_json: &str) -> Result<T, JsValue> {
    serde_json::from_str(body_json).map_err(|err| JsValue::from_str(&err.to_string()))
}

fn serialize_response<T: Serialize>(result: Result<T, String>) -> Result<String, JsValue> {
    let value = result.map_err(|err| JsValue::from_str(&err))?;
    serde_json::to_string(&value).map_err(|err| JsValue::from_str(&err.to_string()))
}

/// Dispatch a RocketSizer API command from JSON arguments inside WebAssembly.
#[wasm_bindgen]
pub fn dispatch_api(cmd: &str, body_json: &str) -> Result<String, JsValue> {
    match cmd {
        "get_heritage_vehicles" => serialize_response(database_commands::get_heritage_vehicles()),
        "get_heritage_engines" => serialize_response(database_commands::get_heritage_engines()),
        "validate_heritage_models" => serialize_response(database_commands::validate_heritage_models()),
        "validate_heritage_models_with_options" => {
            let args: ValidationOptionsArgs = parse_args(body_json)?;
            serialize_response(database_commands::validate_heritage_models_with_options(
                args.use_calibration,
            ))
        }
        "evaluate_manual_architecture" => {
            let args: EvalManualArgs = parse_args(body_json)?;
            serialize_response(sizing_commands::evaluate_manual_architecture(args.config))
        }
        "simulate_trajectory" => {
            let args: EvalManualArgs = parse_args(body_json)?;
            serialize_response(sizing_commands::simulate_trajectory(args.config))
        }
        "run_combinatorial_sizing" => {
            let args: CombSizingArgs = parse_args(body_json)?;
            serialize_response(sizing_commands::run_combinatorial_sizing(args.request))
        }
        "run_sensitivity_sweep" => {
            let args: SensitivityArgs = parse_args(body_json)?;
            serialize_response(sizing_commands::run_sensitivity_sweep(
                args.baseline,
                args.sweep_parameter,
                args.range_min,
                args.range_max,
                args.steps,
            ))
        }
        "solve_engine_circle_packing" => {
            let args: PackingArgs = parse_args(body_json)?;
            serialize_response(geometry_commands::solve_engine_circle_packing(
                args.stage_diameter,
                args.engines,
                args.constraints,
            ))
        }
        "compute_cost_model" => {
            let args: CostArgs = parse_args(body_json)?;
            serialize_response(cost_commands::compute_cost_model(args.vehicle, args.parameters))
        }
        "scale_rubber_engine" => {
            let args: RubberArgs = parse_args(body_json)?;
            serialize_response(propulsion_commands::scale_rubber_engine(
                args.reference_engine,
                args.target_thrust_vac_n,
                args.chamber_pressure_override_bar,
            ))
        }
        _ => Err(JsValue::from_str(&format!("Unknown API command: {cmd}"))),
    }
}
