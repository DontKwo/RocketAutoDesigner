use std::path::Path;
use std::process::Command;

use rocket_aero::analytical::GeometryParams;
use serde::{Deserialize, Serialize};

use crate::parser::{parse_checkmesh_cells, summarize_parsed_case, ParsedCaseSummary, RawCaseInputs};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentProbe {
    pub wsl_distros: Vec<String>,
    pub openfoam_bashrc: Option<String>,
    pub docker_available: bool,
}

fn background_cmd(prog: &str) -> Command {
    let mut cmd = Command::new(prog);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Probe local WSL distros, native OpenFOAM installations, and Docker without console flashes.
pub fn probe_openfoam_environment() -> EnvironmentProbe {
    let wsl_distros = background_cmd("wsl")
        .args(["-l", "-q"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .replace('\0', "")
                .lines()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let docker_available = background_cmd("docker")
        .args(["--version"])
        .output()
        .is_ok_and(|out| out.status.success());

    let bashrc_candidates = [
        "/usr/lib/openfoam/openfoam2412/etc/bashrc",
        "/opt/openfoam2412/etc/bashrc",
        "/opt/openfoam12/etc/bashrc",
    ];
    let openfoam_bashrc = bashrc_candidates
        .iter()
        .find(|p| Path::new(p).is_file())
        .map(|s| s.to_string());

    EnvironmentProbe {
        wsl_distros,
        openfoam_bashrc,
        docker_available,
    }
}

/// Parse an existing OpenFOAM case directory from disk.
pub fn import_existing_results_dir(
    case_dir: &Path,
    geom: &GeometryParams,
) -> Result<ParsedCaseSummary, String> {
    let u_text = std::fs::read_to_string(case_dir.join("0").join("U"))
        .map_err(|e| format!("Failed reading 0/U: {e}"))?;
    let forces_root = case_dir.join("postProcessing").join("forces1");
    let mut force_path = None;
    if let Ok(entries) = std::fs::read_dir(&forces_root) {
        for entry in entries.flatten() {
            for fname in ["force.dat", "forces.dat"] {
                let candidate = entry.path().join(fname);
                if candidate.is_file() {
                    force_path = Some(candidate);
                }
            }
        }
    }
    let force_file = force_path.ok_or("No force.dat/forces.dat found under postProcessing/forces1.")?;
    let force_text = std::fs::read_to_string(&force_file).map_err(|e| e.to_string())?;
    let moment_text = force_file
        .parent()
        .map(|dir| dir.join("moment.dat"))
        .filter(|p| p.is_file())
        .and_then(|p| std::fs::read_to_string(p).ok());

    let checkmesh_text = std::fs::read_to_string(case_dir.join("log.checkMesh")).unwrap_or_default();
    let cells = parse_checkmesh_cells(&checkmesh_text);

    let log_candidates = ["log.simpleFoam", "log.rhoSimpleFoam", "log.rhoPimpleFoam", "log.rhoCentralFoam", "log.foamRun"];
    let (application, solver_log) = log_candidates
        .iter()
        .find_map(|fname| {
            std::fs::read_to_string(case_dir.join(fname))
                .ok()
                .map(|txt| (fname.trim_start_matches("log."), txt))
        })
        .unwrap_or(("simpleFoam", String::new()));

    let name = case_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("imported_case");
    let d_m = geom.diameter.max(0.01);
    let ref_area = std::f64::consts::PI * (0.5 * d_m).powi(2);
    let ref_len = geom.nosecone_length + geom.body_length;

    summarize_parsed_case(
        &RawCaseInputs {
            case_name: name,
            application,
            density_kg_m3: 1.225,
            temperature_k: 288.15,
            ref_area_m2: ref_area,
            ref_length_m: ref_len,
            mesh_cells: cells,
            iterations: 0,
            u_text: &u_text,
            force_text: &force_text,
            moment_text: moment_text.as_deref(),
            solver_log: &solver_log,
        },
        geom,
    )
}
