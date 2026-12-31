use std::collections::BTreeMap;

use regex::Regex;
use rocket_aero::solver_selection::select_solver;
use rocket_aero::{
    analytical::{compare_cfd_to_analytical, AnalyticalInputRow, AnalyticalResultRow, CompareSummary, GeometryParams},
    solver_selection::DEFAULT_MACH_CEILING,
};
use rocket_physics::{calc_dynamic_pressure_pa, calc_mach_number, GAMMA_AIR};
use serde::{Deserialize, Serialize};

pub const CONTINUITY_FIELD: &str = "continuity (cumulative)";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AeroCoefficients {
    pub cd: f64,
    pub cl: f64,
    pub cs: f64,
    pub cm: [f64; 3],
    pub normal_force_coeff: f64,
    pub center_of_pressure_x: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResidualSeries {
    pub field: String,
    pub times: Vec<f64>,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedCaseSummary {
    pub case_name: String,
    pub solver: String,
    pub regime: String,
    pub mach: f64,
    pub alpha_deg: f64,
    pub velocity_mps: f64,
    pub dynamic_pressure_pa: f64,
    pub mesh_cells: usize,
    pub iterations: usize,
    pub coefficients: AeroCoefficients,
    pub residuals: Vec<ResidualSeries>,
    pub analytical_comparison: Vec<AnalyticalResultRow>,
    pub summary: CompareSummary,
    pub log_lines: Vec<String>,
}

/// Recover (velocity, alpha_deg, beta_deg) from an OpenFOAM 3D velocity vector.
pub fn velocity_alpha_beta(vec: [f64; 3]) -> (f64, f64, f64) {
    let vel = (vec[0] * vec[0] + vec[1] * vec[1] + vec[2] * vec[2]).sqrt();
    if vel <= 1e-12 {
        return (0.0, 0.0, 0.0);
    }
    let ux = vec[0] / vel;
    let uy = vec[1] / vel;
    let uz = vec[2] / vel;
    let beta_deg = uy.clamp(-1.0, 1.0).asin().to_degrees();
    let alpha_deg = uz.atan2(ux).to_degrees();
    (vel, alpha_deg, beta_deg)
}

/// Parse freestream velocity vector from `0/U`.
pub fn parse_u_field_str(text: &str) -> Result<[f64; 3], String> {
    let re = Regex::new(r"internalField\s+uniform\s*\(([^)]+)\)").map_err(|e| e.to_string())?;
    let caps = re
        .captures(text)
        .ok_or_else(|| "No internalField uniform vector found in 0/U.".to_string())?;
    let nums: Vec<f64> = caps[1]
        .split_whitespace()
        .filter_map(|tok| tok.parse::<f64>().ok())
        .collect();
    if nums.len() < 3 {
        return Err("Expected 3 velocity components in 0/U.".to_string());
    }
    Ok([nums[0], nums[1], nums[2]])
}

fn named_header(text: &str) -> Option<Vec<String>> {
    let mut header_cols: Option<Vec<String>> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('#') {
            let tokens: Vec<String> = trimmed
                .trim_start_matches('#')
                .split_whitespace()
                .map(ToString::to_string)
                .collect();
            if tokens.iter().any(|tok| tok == "total_x") {
                header_cols = Some(tokens);
            }
            continue;
        }
        break;
    }
    header_cols
}

fn extract_floats(line: &str) -> Vec<f64> {
    line.replace(['(', ')'], " ")
        .split_whitespace()
        .filter_map(|tok| tok.parse::<f64>().ok())
        .collect()
}

fn last_numeric_row(text: &str, min_cols: usize) -> Option<Vec<f64>> {
    let mut last_row: Option<Vec<f64>> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let nums = extract_floats(trimmed);
        if nums.len() >= min_cols {
            last_row = Some(nums);
        }
    }
    last_row
}

fn extract_named_triplet(row: &[f64], header: &[String], prefix: &str) -> Result<[f64; 3], String> {
    let find_col = |suffix: &str| -> Result<usize, String> {
        let target = format!("{prefix}_{suffix}");
        header
            .iter()
            .position(|col| col == &target)
            .ok_or_else(|| format!("Missing column '{target}' in header."))
    };
    let ix = find_col("x")?;
    let iy = find_col("y")?;
    let iz = find_col("z")?;
    Ok([
        *row.get(ix).ok_or("Missing x column")?,
        *row.get(iy).ok_or("Missing y column")?,
        *row.get(iz).ok_or("Missing z column")?,
    ])
}

/// Parse last-row net force vector from `force.dat`/`forces.dat`.
pub fn parse_force_str(force_text: &str) -> Result<[f64; 3], String> {
    if let Some(header) = named_header(force_text) {
        let row = last_numeric_row(force_text, header.len())
            .ok_or_else(|| "No numeric force rows found.".to_string())?;
        return extract_named_triplet(&row, &header, "total");
    }
    let row = last_numeric_row(force_text, 7)
        .ok_or_else(|| "No numeric force rows found.".to_string())?;
    let mut sum = [0.0_f64; 3];
    for chunk in row[1..].chunks_exact(3) {
        sum[0] += chunk[0];
        sum[1] += chunk[1];
        sum[2] += chunk[2];
    }
    Ok(sum)
}

/// Parse last-row net (force, moment) vectors from `force.dat` and optional `moment.dat`.
pub fn parse_forces_str(force_text: &str, moment_text: Option<&str>) -> Result<([f64; 3], [f64; 3]), String> {
    let force_vec = parse_force_str(force_text)?;
    let moment_vec = if let Some(m_txt) = moment_text {
        parse_force_str(m_txt)?
    } else {
        [0.0, 0.0, 0.0]
    };
    Ok((force_vec, moment_vec))
}

/// Parse solver log for per-field Initial residual and continuity history.
pub fn parse_residual_str(log_text: &str) -> Vec<ResidualSeries> {
    let mut map: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
    let mut cur_time = 0.0_f64;
    let time_re = Regex::new(r"^Time = ([-+]?\d+\.?\d*(?:[eE][-+]?\d+)?)").ok();
    let res_re = Regex::new(r"Solving for (\w+), Initial residual = ([-+]?\d+\.?\d*(?:[eE][-+]?\d+)?)").ok();
    let cont_re = Regex::new(r"time step continuity errors.*cumulative = ([-+]?\d+\.?\d*(?:[eE][-+]?\d+)?)").ok();

    for line in log_text.lines() {
        let trimmed = line.trim();
        if let Some(re) = &time_re {
            if let Some(caps) = re.captures(trimmed) {
                if let Ok(t) = caps[1].parse::<f64>() {
                    cur_time = t;
                }
                continue;
            }
        }
        if let Some(re) = &res_re {
            if let Some(caps) = re.captures(trimmed) {
                if let Ok(val) = caps[2].parse::<f64>() {
                    map.entry(caps[1].to_string()).or_default().push((cur_time, val));
                }
                continue;
            }
        }
        if let Some(re) = &cont_re {
            if let Some(caps) = re.captures(trimmed) {
                if let Ok(val) = caps[1].parse::<f64>() {
                    map.entry(CONTINUITY_FIELD.to_string())
                        .or_default()
                        .push((cur_time, val.abs()));
                }
            }
        }
    }

    map.into_iter()
        .map(|(field, pts)| ResidualSeries {
            field,
            times: pts.iter().map(|p| p.0).collect(),
            values: pts.iter().map(|p| p.1).collect(),
        })
        .collect()
}

/// Parse cell count from OpenFOAM `log.checkMesh`.
pub fn parse_checkmesh_cells(checkmesh_log: &str) -> usize {
    Regex::new(r"cells:[[:space:]]+(\d+)")
        .ok()
        .and_then(|re| re.captures(checkmesh_log))
        .and_then(|caps| caps[1].parse::<usize>().ok())
        .unwrap_or(0)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let norm = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
    [v[0] / norm, v[1] / norm, v[2] / norm]
}

/// Reduce OpenFOAM force and moment vectors into aerodynamic Cd, Cl, Cs, Cm, and Xcp.
pub fn calc_aero_coefficients(
    velocity_mps: f64,
    alpha_deg: f64,
    beta_deg: f64,
    density_kg_m3: f64,
    force: [f64; 3],
    moment: [f64; 3],
    ref_area_m2: f64,
    ref_length_m: f64,
) -> AeroCoefficients {
    let a = alpha_deg.to_radians();
    let b = beta_deg.to_radians();
    let dir = [a.cos() * b.cos(), b.sin(), a.sin() * b.cos()];
    let up = [0.0, 0.0, 1.0];
    let side_dir = normalize(cross(dir, up));
    let lift_dir = cross(side_dir, dir);

    let q_dyn = calc_dynamic_pressure_pa(density_kg_m3, velocity_mps);
    let denom = if ref_area_m2 > 0.0 && q_dyn > 0.0 {
        q_dyn * ref_area_m2
    } else {
        1.0
    };
    let m_denom = denom * ref_length_m.max(1e-9);

    let cd = dot(force, dir) / denom;
    let cl = dot(force, lift_dir) / denom;
    let cs = dot(force, side_dir) / denom;
    let cm = [moment[0] / m_denom, moment[1] / m_denom, moment[2] / m_denom];
    let normal_coeff = dot(force, up) / denom;
    let cm_pitch = dot(cm, side_dir);
    let xcp = if normal_coeff.abs() >= 1e-5 && ref_length_m > 0.0 {
        Some(-(cm_pitch / normal_coeff) * ref_length_m)
    } else {
        None
    };

    AeroCoefficients {
        cd,
        cl,
        cs,
        cm,
        normal_force_coeff: normal_coeff,
        center_of_pressure_x: xcp,
    }
}

pub struct RawCaseInputs<'a> {
    pub case_name: &'a str,
    pub application: &'a str,
    pub density_kg_m3: f64,
    pub temperature_k: f64,
    pub ref_area_m2: f64,
    pub ref_length_m: f64,
    pub mesh_cells: usize,
    pub iterations: usize,
    pub u_text: &'a str,
    pub force_text: &'a str,
    pub moment_text: Option<&'a str>,
    pub solver_log: &'a str,
}

/// Assemble ParsedCaseSummary from raw case strings and geometry parameters.
pub fn summarize_parsed_case(inputs: &RawCaseInputs<'_>, geom: &GeometryParams) -> Result<ParsedCaseSummary, String> {
    let u_vec = parse_u_field_str(inputs.u_text)?;
    let (velocity_mps, alpha_deg, beta_deg) = velocity_alpha_beta(u_vec);
    let (force, moment) = parse_forces_str(inputs.force_text, inputs.moment_text)?;
    let coeffs = calc_aero_coefficients(
        velocity_mps,
        alpha_deg,
        beta_deg,
        inputs.density_kg_m3,
        force,
        moment,
        inputs.ref_area_m2,
        inputs.ref_length_m,
    );
    let mach = calc_mach_number(velocity_mps, inputs.temperature_k, GAMMA_AIR);
    let q_dyn = calc_dynamic_pressure_pa(inputs.density_kg_m3, velocity_mps);
    let selection = select_solver(mach, DEFAULT_MACH_CEILING)?;
    let residuals = parse_residual_str(inputs.solver_log);

    let (analytical_comparison, summary) = compare_cfd_to_analytical(
        &[AnalyticalInputRow {
            case_name: inputs.case_name.to_string(),
            solver: inputs.application.to_string(),
            mach,
            alpha_deg,
            cd: coeffs.cd,
            cl: coeffs.cl,
            cn: Some(coeffs.normal_force_coeff),
            xcp_meters: coeffs.center_of_pressure_x,
            temperature: Some(inputs.temperature_k),
            density: Some(inputs.density_kg_m3),
        }],
        geom,
    );

    let res_line: Vec<String> = residuals
        .iter()
        .filter_map(|ser| ser.values.last().map(|last| format!("{}={last:.2e}", ser.field)))
        .collect();
    let log_lines = vec![
        format!("Loaded OpenFOAM case: {}", inputs.case_name),
        format!(
            "Solver: {} | Mesh cells: {} | Logged steps: {}",
            inputs.application, inputs.mesh_cells, inputs.iterations
        ),
        format!("Final solver residuals: {}", res_line.join(", ")),
        format!(
            "[{}] M={mach:.2}, alpha={alpha_deg:.1} deg -> Cd={:.5}, Cl={:.5}",
            inputs.case_name, coeffs.cd, coeffs.cl
        ),
    ];

    Ok(ParsedCaseSummary {
        case_name: inputs.case_name.to_string(),
        solver: inputs.application.to_string(),
        regime: selection.regime,
        mach,
        alpha_deg,
        velocity_mps,
        dynamic_pressure_pa: q_dyn,
        mesh_cells: inputs.mesh_cells,
        iterations: inputs.iterations,
        coefficients: coeffs,
        residuals,
        analytical_comparison,
        summary,
        log_lines,
    })
}
