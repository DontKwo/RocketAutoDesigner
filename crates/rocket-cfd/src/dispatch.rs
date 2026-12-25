use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use rocket_aero::analytical::{
    evaluate_flight_condition, GeometryParams,
};
use rocket_aero::importers::{import_cad_bytes, import_ork_bytes};
use rocket_aero::mesh::serialize_panel_mesh_3d;
use rocket_aero::parametric::{build_parametric_rocket, build_validation_svg_profile, NOSECONE_SHAPES};
use rocket_aero::reference_data::build_validation_benchmarks;
use rocket_aero::sizing_bridge::geometry_params_from_sized_vehicle;
use rocket_catalog::{
    ProvenanceEngine, SizingRequest, VehicleConfiguration, VehicleSizingResult,
};
use rocket_physics::calc_us_standard_atmosphere;
use rocket_sizing::api::{
    compute_cost_model, evaluate_manual_architecture, get_heritage_engines, get_heritage_vehicles,
    run_combinatorial_sizing, run_sensitivity_sweep, scale_rubber_engine, simulate_trajectory,
    solve_engine_circle_packing, validate_heritage_models, validate_heritage_models_opts,
};
use rocket_sizing::cost_engine::CostModelParameters;
use rocket_sizing::packaging::{EnginePlacementInput, PackingConstraints};
use serde::{Deserialize, Serialize};

use crate::case_builder::{build_export_bundle_files, build_export_bundle_zip};
use crate::samples::{build_sample_result, list_sample_datasets};
use crate::settings::{mesh_settings_for_preset, Dialect, SolverSettings, TURBULENCE_MODELS};
use crate::tacc::{generate_slurm_script, TaccSettings};

#[derive(Deserialize)]
struct ValidationOptionsArgs {
    #[serde(alias = "useCalibration", default = "rocket_physics::serde_default_true")]
    use_calibration: bool,
}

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

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CfdGeometryArgs {
    geometry: GeometryParams,
    theme: String,
}

impl Default for CfdGeometryArgs {
    fn default() -> Self {
        Self {
            geometry: GeometryParams::default(),
            theme: "dark".to_string(),
        }
    }
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CfdConditionArgs {
    geometry: GeometryParams,
    altitude_m: f64,
    velocity_mps: f64,
    alpha_deg: f64,
    beta_deg: f64,
    mesh_preset: String,
}

impl Default for CfdConditionArgs {
    fn default() -> Self {
        Self {
            geometry: GeometryParams::default(),
            altitude_m: 1500.0,
            velocity_mps: 420.0,
            alpha_deg: 2.5,
            beta_deg: 0.0,
            mesh_preset: "Medium".to_string(),
        }
    }
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CfdExportArgs {
    geometry: GeometryParams,
    altitude_m: f64,
    velocity_mps: f64,
    alpha_deg: f64,
    mesh_preset: String,
    turbulence_model: String,
    max_iterations: usize,
    dialect: String,
}

impl Default for CfdExportArgs {
    fn default() -> Self {
        Self {
            geometry: GeometryParams::default(),
            altitude_m: 1500.0,
            velocity_mps: 420.0,
            alpha_deg: 2.5,
            mesh_preset: "Medium".to_string(),
            turbulence_model: "kOmegaSST".to_string(),
            max_iterations: 1000,
            dialect: "esi".to_string(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CfdImportArgs {
    filename: String,
    content_base64: String,
    #[serde(default = "default_one")]
    unit_scale: f64,
    #[serde(default = "default_dark")]
    theme: String,
}

fn default_one() -> f64 {
    1.0
}

fn default_dark() -> String {
    "dark".to_string()
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CfdSampleArgs {
    sample_id: String,
    geometry: GeometryParams,
}

impl Default for CfdSampleArgs {
    fn default() -> Self {
        Self {
            sample_id: "subsonic_simplefoam".to_string(),
            geometry: GeometryParams::default(),
        }
    }
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CfdValidationArgs {
    mach: f64,
    reynolds: f64,
}

impl Default for CfdValidationArgs {
    fn default() -> Self {
        Self {
            mach: 1.8,
            reynolds: 1.5e6,
        }
    }
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CfdTaccArgs {
    job_name: String,
    remote_case_dir: String,
    application: String,
    settings: TaccSettings,
}

impl Default for CfdTaccArgs {
    fn default() -> Self {
        Self {
            job_name: "rocket_cfd".to_string(),
            remote_case_dir: "/scratch/rocket_autodesigner/case_01".to_string(),
            application: "rhoCentralFoam".to_string(),
            settings: TaccSettings::default(),
        }
    }
}

fn to_json<T: Serialize>(res: Result<T, String>) -> Result<String, String> {
    let result_value = res?;
    serde_json::to_string(&result_value).map_err(|err| err.to_string())
}

fn parse_body<T: for<'de> Deserialize<'de>>(body: &str) -> Result<T, String> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        serde_json::from_str("{}").map_err(|e| e.to_string())
    } else {
        serde_json::from_str(trimmed).map_err(|e| e.to_string())
    }
}

/// Dispatch all RocketAutoDesigner sizing and CFD API commands from JSON inputs.
pub fn dispatch_api(cmd: &str, body_json: &str) -> Result<String, String> {
    match cmd {
        "get_heritage_vehicles" => to_json(get_heritage_vehicles()),
        "get_heritage_engines" => to_json(get_heritage_engines()),
        "validate_heritage_models" => to_json(validate_heritage_models()),
        "validate_heritage_models_with_options" => {
            let args: ValidationOptionsArgs = parse_body(body_json)?;
            to_json(validate_heritage_models_opts(args.use_calibration))
        }
        "evaluate_manual_architecture" => {
            let args: EvalManualArgs = parse_body(body_json)?;
            to_json(evaluate_manual_architecture(args.config))
        }
        "simulate_trajectory" => {
            let args: EvalManualArgs = parse_body(body_json)?;
            to_json(simulate_trajectory(args.config))
        }
        "run_combinatorial_sizing" => {
            let args: CombSizingArgs = parse_body(body_json)?;
            to_json(run_combinatorial_sizing(args.request))
        }
        "run_sensitivity_sweep" => {
            let args: SensitivityArgs = parse_body(body_json)?;
            to_json(run_sensitivity_sweep(
                args.baseline,
                args.sweep_parameter,
                args.range_min,
                args.range_max,
                args.steps,
            ))
        }
        "solve_engine_circle_packing" => {
            let args: PackingArgs = parse_body(body_json)?;
            to_json(solve_engine_circle_packing(
                args.stage_diameter,
                args.engines,
                args.constraints,
            ))
        }
        "compute_cost_model" => {
            let args: CostArgs = parse_body(body_json)?;
            to_json(compute_cost_model(args.vehicle, args.parameters))
        }
        "scale_rubber_engine" => {
            let args: RubberArgs = parse_body(body_json)?;
            to_json(scale_rubber_engine(
                args.reference_engine,
                args.target_thrust_vac_n,
                args.chamber_pressure_override_bar,
            ))
        }
        "sizer_to_cfd_params" => {
            let args: EvalManualArgs = parse_body(body_json)?;
            let sized = evaluate_manual_architecture(args.config.clone())?;
            to_json(Ok(geometry_params_from_sized_vehicle(&args.config, &sized)))
        }
        "cfd_defaults" => {
            let samples = list_sample_datasets();
            let payload = serde_json::json!({
                "ok": true,
                "geometry": GeometryParams::default(),
                "noseconeShapes": NOSECONE_SHAPES,
                "meshPresets": ["Coarse", "Medium", "Fine"],
                "turbulenceModels": TURBULENCE_MODELS,
                "dialects": ["esi", "foundation"],
                "samples": samples,
            });
            Ok(payload.to_string())
        }
        "cfd_geometry" => {
            let args: CfdGeometryArgs = parse_body(body_json)?;
            let geom = args.geometry.normalized();
            let panel = build_parametric_rocket(&geom)?;
            let bounds = panel.bounds();
            let svg = build_validation_svg_profile(&panel, args.theme != "light");
            let mesh3d = serialize_panel_mesh_3d(&panel, 12_000);
            let payload = serde_json::json!({
                "ok": true,
                "message": format!("Built parametric rocket assembly ({} triangular panels).", panel.panel_count()),
                "metrics": {
                    "panelCount": panel.panel_count(),
                    "vertexCount": panel.vertices.len(),
                    "lengthMeters": ((bounds[1] - bounds[0]) * 10_000.0).round() / 10_000.0,
                    "spanMeters": ((bounds[3] - bounds[2]).max(bounds[5] - bounds[4]) * 10_000.0).round() / 10_000.0,
                    "wettedAreaM2": (panel.wetted_area_m2() * 10_000.0).round() / 10_000.0,
                    "frontalAreaM2": (panel.frontal_area_m2([1.0, 0.0, 0.0]) * 100_000.0).round() / 100_000.0,
                    "isManifold": true,
                },
                "previewSvg": svg,
                "mesh3d": mesh3d,
            });
            Ok(payload.to_string())
        }
        "cfd_import_cad" => {
            let args: CfdImportArgs = parse_body(body_json)?;
            let raw = B64.decode(args.content_base64.trim()).map_err(|e| e.to_string())?;
            let panel = import_cad_bytes(&args.filename, &raw, args.unit_scale)?;
            let bounds = panel.bounds();
            let svg = build_validation_svg_profile(&panel, args.theme != "light");
            let mesh3d = serialize_panel_mesh_3d(&panel, 12_000);
            Ok(serde_json::json!({
                "ok": true,
                "message": format!("Imported {} ({} triangular panels).", args.filename, panel.panel_count()),
                "metrics": {
                    "panelCount": panel.panel_count(),
                    "vertexCount": panel.vertices.len(),
                    "lengthMeters": ((bounds[1] - bounds[0]) * 10_000.0).round() / 10_000.0,
                    "spanMeters": ((bounds[3] - bounds[2]).max(bounds[5] - bounds[4]) * 10_000.0).round() / 10_000.0,
                    "wettedAreaM2": (panel.wetted_area_m2() * 10_000.0).round() / 10_000.0,
                    "frontalAreaM2": (panel.frontal_area_m2([1.0, 0.0, 0.0]) * 100_000.0).round() / 100_000.0,
                    "isManifold": true,
                },
                "previewSvg": svg,
                "mesh3d": mesh3d,
            })
            .to_string())
        }
        "cfd_import_ork" => {
            let args: CfdImportArgs = parse_body(body_json)?;
            let raw = B64.decode(args.content_base64.trim()).map_err(|e| e.to_string())?;
            let (name, ork_params) = import_ork_bytes(&raw)?;
            let panel = build_parametric_rocket(&ork_params)?;
            let bounds = panel.bounds();
            let svg = build_validation_svg_profile(&panel, args.theme != "light");
            let mesh3d = serialize_panel_mesh_3d(&panel, 12_000);
            Ok(serde_json::json!({
                "ok": true,
                "message": format!("Imported OpenRocket design '{name}' ({} triangular panels).", panel.panel_count()),
                "orkParams": ork_params,
                "metrics": {
                    "panelCount": panel.panel_count(),
                    "vertexCount": panel.vertices.len(),
                    "lengthMeters": ((bounds[1] - bounds[0]) * 10_000.0).round() / 10_000.0,
                    "spanMeters": ((bounds[3] - bounds[2]).max(bounds[5] - bounds[4]) * 10_000.0).round() / 10_000.0,
                    "wettedAreaM2": (panel.wetted_area_m2() * 10_000.0).round() / 10_000.0,
                    "frontalAreaM2": (panel.frontal_area_m2([1.0, 0.0, 0.0]) * 100_000.0).round() / 100_000.0,
                    "isManifold": true,
                },
                "previewSvg": svg,
                "mesh3d": mesh3d,
            })
            .to_string())
        }
        "cfd_condition" => {
            let args: CfdConditionArgs = parse_body(body_json)?;
            let mesh = mesh_settings_for_preset(&args.mesh_preset)?;
            let report = evaluate_flight_condition(
                &args.geometry,
                args.altitude_m,
                args.velocity_mps,
                args.alpha_deg,
                args.beta_deg,
                mesh.target_y_plus,
            )?;
            to_json(Ok(report))
        }
        "cfd_export_case" => {
            let args: CfdExportArgs = parse_body(body_json)?;
            let geom = args.geometry.normalized();
            let panel = build_parametric_rocket(&geom)?;
            let atmo = calc_us_standard_atmosphere(args.altitude_m);
            let mesh = mesh_settings_for_preset(&args.mesh_preset)?;
            let solver = SolverSettings {
                turbulence_model: args.turbulence_model,
                max_iterations: args.max_iterations.max(10),
                dialect: Dialect::parse(&args.dialect)?,
                ..SolverSettings::default()
            };
            let bundle = build_export_bundle_files(
                &panel,
                args.velocity_mps,
                args.alpha_deg,
                atmo.density_kg_m3,
                atmo.pressure_pa,
                atmo.temperature_k,
                &mesh,
                &solver,
            )?;
            let case_name = format!("rocket_{}_a{:.1}", bundle.solver, args.alpha_deg);
            let zip_bytes = build_export_bundle_zip(&bundle, &case_name)?;
            let file_names: Vec<String> = bundle.files.keys().cloned().collect();
            Ok(serde_json::json!({
                "ok": true,
                "message": format!("Packaged OpenFOAM {} case ({} files).", bundle.solver, file_names.len()),
                "caseDirName": case_name,
                "solver": bundle.solver,
                "regime": bundle.regime,
                "files": file_names,
                "zipBase64": B64.encode(&zip_bytes),
                "zipFilename": format!("{case_name}.zip"),
            })
            .to_string())
        }
        "cfd_sample_result" => {
            let args: CfdSampleArgs = parse_body(body_json)?;
            let geom = args.geometry.normalized();
            let panel = build_parametric_rocket(&geom)?;
            let res = build_sample_result(&args.sample_id, &panel, &geom)?;
            to_json(Ok(res))
        }
        "cfd_validation" => {
            let args: CfdValidationArgs = parse_body(body_json)?;
            to_json(Ok(build_validation_benchmarks(args.mach, args.reynolds)))
        }
        "cfd_tacc_script" => {
            let args: CfdTaccArgs = parse_body(body_json)?;
            let script = generate_slurm_script(
                &args.job_name,
                &args.remote_case_dir,
                &args.application,
                &args.settings,
            )?;
            Ok(serde_json::json!({ "ok": true, "script": script }).to_string())
        }
        _ => Err(format!("Unknown API command: {cmd}")),
    }
}
