#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod server;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use adt_tauri_host::{
    acquire_single_instance, attach_parent_console_if_needed, bind_loopback_port, HostCliOptions,
};
use rocket_aero::analytical::{evaluate_flight_condition, GeometryParams};
use rocket_aero::parametric::build_parametric_rocket;
use rocket_catalog::{cached_heritage_engines, cached_heritage_vehicles};
use rocket_cfd::runner::{import_existing_results_dir, probe_openfoam_environment};
use rocket_sizing::validation::validate_heritage_models_with_options;
use tauri::Manager;

struct LaunchState {
    initial_mode: String,
}

#[tauri::command]
fn engine_dispatch(cmd: String, body_json: String) -> Result<String, String> {
    rocket_cfd::dispatch::dispatch_api(&cmd, &body_json)
}

#[tauri::command]
fn get_launch_mode(state: tauri::State<'_, LaunchState>) -> String {
    state.initial_mode.clone()
}

#[tauri::command]
fn cfd_probe_environment() -> Result<String, String> {
    let probe = probe_openfoam_environment();
    serde_json::to_string(&probe).map_err(|e| e.to_string())
}

#[tauri::command]
fn cfd_import_results_dir(case_dir: String, geometry_json: String) -> Result<String, String> {
    let geom: GeometryParams = serde_json::from_str(&geometry_json).unwrap_or_default();
    let res = import_existing_results_dir(Path::new(&case_dir), &geom)?;
    serde_json::to_string(&res).map_err(|e| e.to_string())
}

fn take_screenshot(out_path: &Path) -> i32 {
    let Ok(listener) = bind_loopback_port(None) else {
        eprintln!("Failed to bind screenshot server");
        return 1;
    };
    let Ok(addr) = listener.local_addr() else {
        return 1;
    };
    std::thread::spawn(move || server::run_accept_loop(listener));
    let url = format!("http://{addr}/");
    let mut browsers = vec![PathBuf::from("msedge.exe"), PathBuf::from("chrome.exe")];
    if let Some(pf86) = std::env::var_os("ProgramFiles(x86)") {
        browsers.push(
            PathBuf::from(pf86)
                .join("Microsoft")
                .join("Edge")
                .join("Application")
                .join("msedge.exe"),
        );
    }
    for browser in browsers {
        if let Some(parent) = out_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let status = Command::new(&browser)
            .args([
                "--headless=new",
                "--disable-gpu",
                "--window-size=1280,800",
                &format!("--screenshot={}", out_path.display()),
                &url,
            ])
            .status();
        if status.is_ok_and(|s| s.success()) && out_path.is_file() {
            println!("SCREENSHOT_OK {}", out_path.display());
            return 0;
        }
    }
    eprintln!("Could not locate headless browser for --screenshot");
    1
}

fn run_self_test(cfd_mode: bool) -> i32 {
    let Ok(vehicles) = cached_heritage_vehicles() else {
        return 1;
    };
    let Ok(engines) = cached_heritage_engines() else {
        return 1;
    };
    let Ok(val) = validate_heritage_models_with_options(true) else {
        return 1;
    };
    let geom = GeometryParams::default();
    let Ok(panel) = build_parametric_rocket(&geom) else {
        return 1;
    };
    let Ok(cond) = evaluate_flight_condition(&geom, 1500.0, 420.0, 2.5, 0.0, 1.0) else {
        return 1;
    };
    if cfd_mode {
        println!(
            "SELF_TEST_OK RocketAutoDesigner-CFD {} panels={} solver={} mach={:.4}",
            env!("CARGO_PKG_VERSION"),
            panel.panel_count(),
            cond.condition.solver,
            cond.condition.mach,
        );
    } else {
        println!(
            "SELF_TEST_OK RocketAutoDesigner {} vehicles={} engines={} mdape={:.2}% panels={} solver={}",
            env!("CARGO_PKG_VERSION"),
            vehicles.len(),
            engines.len(),
            val.structural_mdape_pct,
            panel.panel_count(),
            cond.condition.solver,
        );
    }
    let _ = std::io::stdout().flush();
    0
}

fn main() {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let mode_pos = raw_args.iter().position(|a| a == "--mode");
    let mode_arg = mode_pos.and_then(|pos| raw_args.get(pos + 1)).map(String::as_str);
    let cfd_mode = mode_arg == Some("cfd") || raw_args.iter().any(|arg| arg == "--mode=cfd");

    if raw_args.iter().any(|a| a == "--self-test") {
        attach_parent_console_if_needed(&HostCliOptions {
            self_test: true,
            ..Default::default()
        });
        std::process::exit(run_self_test(cfd_mode));
    }

    if let Some(pos) = raw_args
        .iter()
        .position(|a| a == "--headless" || a == "--headless-server")
    {
        attach_parent_console_if_needed(&HostCliOptions {
            headless: true,
            ..Default::default()
        });
        let port = raw_args.get(pos + 1).and_then(|s| s.parse::<u16>().ok());
        if let Err(err) = server::serve_headless(port) {
            eprintln!("Headless server error: {err}");
            std::process::exit(1);
        }
        return;
    }

    if let Some(pos) = raw_args
        .iter()
        .position(|a| a == "--screenshot" || a.starts_with("--screenshot="))
    {
        attach_parent_console_if_needed(&HostCliOptions {
            screenshot: Some(PathBuf::from("out.png")),
            ..Default::default()
        });
        let target = raw_args[pos]
            .strip_prefix("--screenshot=")
            .map(PathBuf::from)
            .or_else(|| raw_args.get(pos + 1).map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("assets/screenshots/01_main.png"));
        std::process::exit(take_screenshot(&target));
    }

    let _guard = match acquire_single_instance("rocket-auto-designer") {
        Ok(guard) => guard,
        Err(_) => return,
    };

    let initial_mode = if cfd_mode { "cfd" } else { "sizer" }.to_string();
    tauri::Builder::default()
        .manage(LaunchState { initial_mode })
        .setup(|app| {
            let state = app.state::<LaunchState>();
            if state.initial_mode == "cfd" {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.set_title("RocketAutoDesigner - Aero & CFD Studio");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            engine_dispatch,
            get_launch_mode,
            cfd_probe_environment,
            cfd_import_results_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error running RocketAutoDesigner Tauri application");
}
