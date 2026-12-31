use std::path::PathBuf;
use std::process::ExitCode;

use rocket_aero::analytical::{GeometryParams, evaluate_flight_condition};
use rocket_aero::parametric::build_parametric_rocket;
use rocket_catalog::{cached_heritage_engines, cached_heritage_vehicles};
use rocket_cfd::case_builder::{build_export_bundle_files, write_export_bundle_to_dir};
use rocket_cfd::runner::import_existing_results_dir;
use rocket_cfd::settings::{mesh_settings_for_preset, Dialect, SolverSettings};
use rocket_physics::calc_us_standard_atmosphere;
use rocket_sizing::validation::validate_heritage_models_with_options;

fn print_help() {
    let lines = [
        format!("RocketAutoDesigner CLI {}", env!("CARGO_PKG_VERSION")),
        String::new(),
        "USAGE:".to_string(),
        "  rocket-autodesigner [OPTIONS]".to_string(),
        String::new(),
        "OPTIONS:".to_string(),
        "  --help                 Print help information and exit".to_string(),
        "  --self-test            Run fast smoke verification across sizing and CFD".to_string(),
        "  --mode cfd             Target aerodynamic and OpenFOAM CFD subsystem".to_string(),
        "  --export-case <DIR>    Export runnable OpenFOAM case bundle to directory".to_string(),
        "  --parse-results <DIR>  Parse solved OpenFOAM results directory to JSON".to_string(),
        "  --mach <M>             Mach target for exported case".to_string(),
        "  --velocity <MPS>       Freestream speed in meters per second".to_string(),
        "  --altitude <M>         Altitude in meters (default: 1500)".to_string(),
        "  --alpha <DEG>          Angle of attack in degrees (default: 2.5)".to_string(),
        "  --mesh <Preset>        Coarse | Medium | Fine (default: Coarse)".to_string(),
        "  --max-iters <N>        Solver max iterations override".to_string(),
        "  --flow-through <F>     Transient flow-through duration multiplier".to_string(),
        "  --dialect <esi|foundation>".to_string(),
    ];
    println!("{}", lines.join("\n"));
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|idx| args.get(idx + 1))
        .cloned()
}

fn run_self_test(cfd_focus: bool) -> Result<(), String> {
    let vehicles = cached_heritage_vehicles()?;
    let engines = cached_heritage_engines()?;
    let validation = validate_heritage_models_with_options(true)?;
    let geom = GeometryParams::default();
    let panel = build_parametric_rocket(&geom)?;
    let cond = evaluate_flight_condition(&geom, 1500.0, 420.0, 2.5, 0.0, 1.0)?;

    if cfd_focus {
        println!(
            "SELF_TEST_OK rocketautodesigner-cfd {} panels={} solver={} mach={:.4}",
            env!("CARGO_PKG_VERSION"),
            panel.panel_count(),
            cond.condition.solver,
            cond.condition.mach,
        );
    } else {
        println!(
            "SELF_TEST_OK rocket-autodesigner {} vehicles={} engines={} mdape={:.2}% panels={} solver={}",
            env!("CARGO_PKG_VERSION"),
            vehicles.len(),
            engines.len(),
            validation.structural_mdape_pct,
            panel.panel_count(),
            cond.condition.solver,
        );
    }
    Ok(())
}

fn run_export_case(args: &[String]) -> Result<(), String> {
    let out_dir = arg_value(args, "--export-case")
        .map(PathBuf::from)
        .ok_or("--export-case requires a target directory")?;
    let altitude_m: f64 = arg_value(args, "--altitude")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1500.0);
    let alpha_deg: f64 = arg_value(args, "--alpha")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2.5);
    let dialect_raw = arg_value(args, "--dialect")
        .or_else(|| arg_value(args, "--foam-flavor"))
        .unwrap_or_else(|| "esi".to_string());
    let mesh_preset = arg_value(args, "--mesh").unwrap_or_else(|| "Coarse".to_string());
    let atmo = calc_us_standard_atmosphere(altitude_m);
    let vel_mps = if let Some(v) = arg_value(args, "--velocity").and_then(|s| s.parse::<f64>().ok()) {
        v
    } else {
        let mach: f64 = arg_value(args, "--mach")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.25);
        mach * rocket_physics::calc_speed_of_sound_mps(atmo.temperature_k, rocket_physics::GAMMA_AIR)
    };
    let geom = GeometryParams::default();
    let panel = build_parametric_rocket(&geom)?;
    let mesh = mesh_settings_for_preset(&mesh_preset)?;
    let mut solver = SolverSettings {
        dialect: Dialect::parse(&dialect_raw)?,
        ..SolverSettings::default()
    };
    if let Some(iters) = arg_value(args, "--max-iters").and_then(|s| s.parse::<usize>().ok()) {
        solver.max_iterations = iters;
    }
    if let Some(ft) = arg_value(args, "--flow-through").and_then(|s| s.parse::<f64>().ok()) {
        solver.flow_through_times = ft;
    }
    let bundle = build_export_bundle_files(
        &panel,
        vel_mps,
        alpha_deg,
        atmo.density_kg_m3,
        atmo.pressure_pa,
        atmo.temperature_k,
        &mesh,
        &solver,
    )?;
    write_export_bundle_to_dir(&bundle, &out_dir)?;
    println!(
        "EXPORTED {} files solver={} dir={}",
        bundle.files.len(),
        bundle.solver,
        out_dir.display()
    );
    Ok(())
}

fn run_parse_results(args: &[String]) -> Result<(), String> {
    let dir = arg_value(args, "--parse-results")
        .map(PathBuf::from)
        .ok_or("--parse-results requires a case directory")?;
    let geom = GeometryParams::default();
    let parsed = import_existing_results_dir(&dir, &geom)?;
    let json = serde_json::to_string_pretty(&parsed).map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--self-test") {
        let cfd_focus = arg_value(&args, "--mode").as_deref() == Some("cfd");
        return match run_self_test(cfd_focus) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Self-test failed: {err}");
                ExitCode::FAILURE
            }
        };
    }
    if args.iter().any(|a| a == "--export-case") {
        return match run_export_case(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Export failed: {err}");
                ExitCode::FAILURE
            }
        };
    }
    if args.iter().any(|a| a == "--parse-results") {
        return match run_parse_results(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Parse failed: {err}");
                ExitCode::FAILURE
            }
        };
    }
    if let Some(cmd) = arg_value(&args, "--dispatch") {
        let payload = arg_value(&args, "--payload").unwrap_or_else(|| "{}".to_string());
        return match rocket_cfd::dispatch::dispatch_api(&cmd, &payload) {
            Ok(out) => {
                println!("{out}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("{err}");
                ExitCode::FAILURE
            }
        };
    }
    print_help();
    ExitCode::SUCCESS
}
