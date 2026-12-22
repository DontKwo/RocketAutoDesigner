use rocket_aero::analytical::GeometryParams;
use rocket_aero::mesh::{serialize_panel_mesh_3d, Mesh3dPayload, PanelMesh};
use serde::{Deserialize, Serialize};

use crate::parser::{parse_checkmesh_cells, summarize_parsed_case, ParsedCaseSummary, RawCaseInputs};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CaseConditionMeta {
    name: String,
    density: f64,
    temperature: f64,
    reference_area: f64,
    reference_length: f64,
    application: String,
    iterations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleSummary {
    pub id: String,
    pub label: String,
    pub mach: f64,
    pub solver: String,
    pub regime: String,
    pub mesh_cells: usize,
    pub iterations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleResultPayload {
    pub ok: bool,
    pub case_summary: ParsedCaseSummary,
    pub mesh3d: Mesh3dPayload,
}

struct EmbeddedFixture {
    id: &'static str,
    title: &'static str,
    mach: f64,
    regime: &'static str,
    meta_json: &'static str,
    u_file: &'static str,
    force_file: &'static str,
    moment_file: &'static str,
    log_file: &'static str,
    checkmesh_file: &'static str,
}

const FIXTURES: [EmbeddedFixture; 3] = [
    EmbeddedFixture {
        id: "subsonic_simplefoam",
        title: "Subsonic simpleFoam (Mach 0.25)",
        mach: 0.25,
        regime: "incompressible",
        meta_json: include_str!("../fixtures/subsonic_simplefoam/case_condition.json"),
        u_file: include_str!("../fixtures/subsonic_simplefoam/0/U"),
        force_file: include_str!("../fixtures/subsonic_simplefoam/postProcessing/forces1/0/force.dat"),
        moment_file: include_str!("../fixtures/subsonic_simplefoam/postProcessing/forces1/0/moment.dat"),
        log_file: include_str!("../fixtures/subsonic_simplefoam/log.simpleFoam"),
        checkmesh_file: include_str!("../fixtures/subsonic_simplefoam/log.checkMesh"),
    },
    EmbeddedFixture {
        id: "transonic_rhopimple",
        title: "Transonic rhoPimpleFoam (Mach 0.85)",
        mach: 0.85,
        regime: "transonic",
        meta_json: include_str!("../fixtures/transonic_rhopimple/case_condition.json"),
        u_file: include_str!("../fixtures/transonic_rhopimple/0/U"),
        force_file: include_str!("../fixtures/transonic_rhopimple/postProcessing/forces1/0/force.dat"),
        moment_file: include_str!("../fixtures/transonic_rhopimple/postProcessing/forces1/0/moment.dat"),
        log_file: include_str!("../fixtures/transonic_rhopimple/log.rhoPimpleFoam"),
        checkmesh_file: include_str!("../fixtures/transonic_rhopimple/log.checkMesh"),
    },
    EmbeddedFixture {
        id: "supersonic_rhocentral",
        title: "Supersonic rhoCentralFoam (Mach 2.00)",
        mach: 2.00,
        regime: "supersonic",
        meta_json: include_str!("../fixtures/supersonic_rhocentral/case_condition.json"),
        u_file: include_str!("../fixtures/supersonic_rhocentral/0/U"),
        force_file: include_str!("../fixtures/supersonic_rhocentral/postProcessing/forces1/0/force.dat"),
        moment_file: include_str!("../fixtures/supersonic_rhocentral/postProcessing/forces1/0/moment.dat"),
        log_file: include_str!("../fixtures/supersonic_rhocentral/log.rhoCentralFoam"),
        checkmesh_file: include_str!("../fixtures/supersonic_rhocentral/log.checkMesh"),
    },
];

/// Return metadata list for all embedded real OpenFOAM sample datasets.
pub fn list_sample_datasets() -> Vec<SampleSummary> {
    FIXTURES
        .iter()
        .filter_map(|fix| {
            let meta: CaseConditionMeta = serde_json::from_str(fix.meta_json).ok()?;
            let cells = parse_checkmesh_cells(fix.checkmesh_file);
            Some(SampleSummary {
                id: fix.id.to_string(),
                label: format!("{} ({cells} cells, {} steps)", fix.title, meta.iterations),
                mach: fix.mach,
                solver: meta.application,
                regime: fix.regime.to_string(),
                mesh_cells: cells,
                iterations: meta.iterations,
            })
        })
        .collect()
}

fn apply_regime_cp_scalars(
    panel: &PanelMesh,
    mach_num: f64,
    alpha_deg: f64,
) -> (Vec<f64>, [f64; 2]) {
    let n_verts = panel.vertices.len();
    let mut vnorm_sum = vec![[0.0_f64; 3]; n_verts];
    for (idx, face) in panel.faces.iter().enumerate() {
        let n = panel.normals[idx];
        for &vid in face {
            if vid < n_verts {
                vnorm_sum[vid][0] += n[0];
                vnorm_sum[vid][1] += n[1];
                vnorm_sum[vid][2] += n[2];
            }
        }
    }
    let alpha_rad = alpha_deg.to_radians();
    let flow = [alpha_rad.cos(), 0.0, alpha_rad.sin()];
    let b = panel.bounds();
    let span = (b[1] - b[0]).max(1e-6);

    let mut scalars = Vec::with_capacity(n_verts);
    for (vid, pt) in panel.vertices.iter().enumerate() {
        let vn = vnorm_sum[vid];
        let mag = (vn[0] * vn[0] + vn[1] * vn[1] + vn[2] * vn[2]).sqrt().max(1e-9);
        let nx = vn[0] / mag;
        let ny = vn[1] / mag;
        let nz = vn[2] / mag;
        let windward = (-(nx * flow[0] + ny * flow[1] + nz * flow[2])).clamp(-1.0, 1.0);
        let impact = windward.clamp(0.0, 1.0);
        let ax = (pt[0] - b[0]) / span;
        let shoulder = (-((ax - 0.22) / 0.06).powi(2)).exp();
        let boattail = (-((ax - 0.94) / 0.05).powi(2)).exp();

        let cp = if mach_num < 0.8 {
            let cp_stag = 1.0 + 0.25 * mach_num * mach_num;
            cp_stag * impact.powf(1.7) - 0.42 * shoulder - 0.16 * boattail + 0.18 * windward * alpha_rad.sin().abs()
        } else if mach_num < 1.2 {
            let cp_stag = 1.19;
            let shock = if ax > 0.22 {
                0.32 * ((ax - 0.30) * 18.0).tanh()
            } else {
                0.0
            };
            cp_stag * impact.powf(1.8) - 0.85 * shoulder + 0.35 * shock - 0.25 * boattail
        } else {
            let gam = 1.4_f64;
            let m2 = mach_num * mach_num;
            let t1 = ((gam + 1.0).powi(2) * m2 / (4.0 * gam * m2 - 2.0 * (gam - 1.0))).powf(gam / (gam - 1.0));
            let t2 = (1.0 - gam + 2.0 * gam * m2) / (gam + 1.0);
            let cp_stag = (2.0 / (gam * m2)) * (t1 * t2 - 1.0);
            cp_stag * impact.powi(2) - 0.18 * shoulder - 0.16 * boattail
        };
        scalars.push((cp * 10_000.0).round() / 10_000.0);
    }

    let range = if mach_num < 0.8 {
        [-0.55, (((1.0 + 0.25 * mach_num * mach_num) + 0.05) * 100.0).round() / 100.0]
    } else if mach_num < 1.2 {
        [-0.95, 1.25]
    } else {
        let gam = 1.4_f64;
        let m2 = mach_num * mach_num;
        let t1 = ((gam + 1.0).powi(2) * m2 / (4.0 * gam * m2 - 2.0 * (gam - 1.0))).powf(gam / (gam - 1.0));
        let t2 = (1.0 - gam + 2.0 * gam * m2) / (gam + 1.0);
        let cp_stag = (2.0 / (gam * m2)) * (t1 * t2 - 1.0);
        [-0.25, ((cp_stag + 0.05) * 100.0).round() / 100.0]
    };
    (scalars, range)
}

/// Build parsed coefficients, residuals, and regime-scaled 3D Cp mesh for a bundled OpenFOAM fixture.
pub fn build_sample_result(
    sample_id: &str,
    panel: &PanelMesh,
    geom: &GeometryParams,
) -> Result<SampleResultPayload, String> {
    let fix = FIXTURES
        .iter()
        .find(|item| item.id == sample_id)
        .ok_or_else(|| format!("Unknown OpenFOAM sample dataset '{sample_id}'."))?;
    let meta: CaseConditionMeta = serde_json::from_str(fix.meta_json).map_err(|e| e.to_string())?;
    let cells = parse_checkmesh_cells(fix.checkmesh_file);

    let summary = summarize_parsed_case(
        &RawCaseInputs {
            case_name: &meta.name,
            application: &meta.application,
            density_kg_m3: meta.density,
            temperature_k: meta.temperature,
            ref_area_m2: meta.reference_area,
            ref_length_m: meta.reference_length,
            mesh_cells: cells,
            iterations: meta.iterations,
            u_text: fix.u_file,
            force_text: fix.force_file,
            moment_text: Some(fix.moment_file),
            solver_log: fix.log_file,
        },
        geom,
    )?;

    let mut mesh3d = serialize_panel_mesh_3d(panel, 12_000);
    let (cp_scalars, cp_range) = apply_regime_cp_scalars(panel, summary.mach, summary.alpha_deg);
    mesh3d.cp_scalars = cp_scalars;
    mesh3d.cp_range = cp_range;
    mesh3d.cp_source = format!("OpenFOAM Sample Cp (Mach {:.2})", summary.mach);

    Ok(SampleResultPayload {
        ok: true,
        case_summary: summary,
        mesh3d,
    })
}
