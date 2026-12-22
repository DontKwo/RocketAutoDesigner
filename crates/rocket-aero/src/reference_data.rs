use serde::{Deserialize, Serialize};

pub const FLAT_PLATE_TRANSITION_REYNOLDS: f64 = 5.0e5;

const SPHERE_CD_LOG10_RE: [f64; 13] = [
    1.0, 2.0, 3.0, 3.5, 4.0, 4.5, 5.0, 5.3, 5.48, 5.7, 6.0, 6.5, 7.0,
];
const SPHERE_CD: [f64; 13] = [
    3.0, 1.5, 0.5, 0.4, 0.47, 0.5, 0.5, 0.4, 0.1, 0.1, 0.13, 0.18, 0.2,
];

const CYLINDER_CD_LOG10_RE: [f64; 8] = [1.0, 2.0, 3.0, 4.0, 5.0, 5.48, 6.0, 7.0];
const CYLINDER_CD: [f64; 8] = [3.0, 1.0, 1.0, 1.2, 1.2, 0.3, 0.4, 0.5];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationRow {
    pub benchmark: String,
    pub metric: String,
    pub reference_value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationPayload {
    pub ok: bool,
    pub rows: Vec<ValidationRow>,
    pub cone_wave_curve: Vec<[f64; 2]>,
}

fn interp_1d(x: f64, xs: &[f64], ys: &[f64]) -> f64 {
    if xs.is_empty() || ys.is_empty() {
        return 0.0;
    }
    if x <= xs[0] {
        return ys[0];
    }
    let last = xs.len() - 1;
    if x >= xs[last] {
        return ys[last];
    }
    for idx in 0..last {
        if x >= xs[idx] && x <= xs[idx + 1] {
            let span = (xs[idx + 1] - xs[idx]).max(1e-12);
            let frac = (x - xs[idx]) / span;
            let delta = ys[idx + 1] - ys[idx];
            return ys[idx] + frac * delta;
        }
    }
    ys[last]
}

pub fn calc_flat_plate_cf(reynolds_length: f64) -> f64 {
    let re = reynolds_length.max(1.0);
    if re < FLAT_PLATE_TRANSITION_REYNOLDS {
        1.328 / re.sqrt()
    } else {
        0.074 / re.powf(0.2)
    }
}

pub fn calc_sphere_cd_reference(reynolds_diameter: f64) -> f64 {
    interp_1d(reynolds_diameter.max(1.0).log10(), &SPHERE_CD_LOG10_RE, &SPHERE_CD)
}

pub fn calc_cylinder_cd_reference(reynolds_diameter: f64) -> f64 {
    interp_1d(reynolds_diameter.max(1.0).log10(), &CYLINDER_CD_LOG10_RE, &CYLINDER_CD)
}

pub fn calc_naca0012_reference(mach: f64, reynolds_chord: f64, alpha_deg: f64) -> (f64, f64) {
    let beta = (1.0 - mach * mach).max(0.01).sqrt();
    let cl = 2.0 * std::f64::consts::PI * alpha_deg.to_radians() / beta;
    let base_cd = 0.008 * (1.0e6 / reynolds_chord.max(1.0e4)).powf(0.1);
    let cd = base_cd + 0.012 * cl * cl;
    (cl, cd)
}

pub fn calc_apollo_capsule_reference(mach: f64, alpha_deg: f64) -> (f64, f64, f64) {
    let _ = mach;
    let alpha_rad = alpha_deg.to_radians();
    let cd = 1.28 * alpha_rad.cos().powi(2) + 0.3 * alpha_rad.sin().powi(2);
    let cl = 0.55 * (2.0 * alpha_rad).sin();
    let xcp_over_d = 0.65 - 0.05 * alpha_rad.sin();
    (cd, cl, xcp_over_d)
}

pub fn calc_slender_cone_wave_drag_cd(half_angle_deg: f64, mach: f64) -> f64 {
    let theta = half_angle_deg.to_radians();
    4.0 * theta * theta / (mach * mach - 1.0).max(0.01).sqrt()
}

/// Generate validation reference table and 10 deg cone wave-drag curve matching RocketCFD baseline.
pub fn build_validation_benchmarks(mach_in: f64, reynolds_in: f64) -> ValidationPayload {
    let mach_eval = mach_in.clamp(0.2, 4.0);
    let re_eval = reynolds_in.max(1.0e4);
    let (naca_cl, naca_cd) = calc_naca0012_reference(mach_eval.min(0.7), re_eval, 4.0);
    let (apollo_cd, apollo_cl, apollo_xcp) = calc_apollo_capsule_reference(mach_eval.max(1.5), 10.0);
    let sphere_cd = calc_sphere_cd_reference(re_eval);
    let cyl_cd = calc_cylinder_cd_reference(re_eval);
    let plate_cf = calc_flat_plate_cf(re_eval);
    let cone_cd = calc_slender_cone_wave_drag_cd(10.0, mach_eval.max(1.4));

    let rows = vec![
        ValidationRow {
            benchmark: "Sphere Drag (Schlichting)".to_string(),
            metric: "Cd".to_string(),
            reference_value: format!("{sphere_cd:.4}"),
        },
        ValidationRow {
            benchmark: "Circular Cylinder Cross-Flow".to_string(),
            metric: "Cd".to_string(),
            reference_value: format!("{cyl_cd:.4}"),
        },
        ValidationRow {
            benchmark: "Turbulent Flat Plate Skin Friction".to_string(),
            metric: "Cf".to_string(),
            reference_value: format!("{plate_cf:.5}"),
        },
        ValidationRow {
            benchmark: "NACA 0012 Airfoil (alpha=4 deg)".to_string(),
            metric: "Cl / Cd".to_string(),
            reference_value: format!("{naca_cl:.3} / {naca_cd:.4}"),
        },
        ValidationRow {
            benchmark: "10 deg Slender Cone Wave Drag".to_string(),
            metric: "Cd_wave".to_string(),
            reference_value: format!("{cone_cd:.4}"),
        },
        ValidationRow {
            benchmark: "Apollo CM Supersonic (alpha=10 deg)".to_string(),
            metric: "Cd / Cl / Xcp/D".to_string(),
            reference_value: format!("{apollo_cd:.3} / {apollo_cl:.3} / {apollo_xcp:.2}"),
        },
        ValidationRow {
            benchmark: "Arcas-Robin Rocket (NASA TN D-4013, M=0.60)".to_string(),
            metric: "Cd (base-corr) / Xcp/D".to_string(),
            reference_value: "0.305 / 13.65".to_string(),
        },
    ];

    let mut cone_wave_curve = Vec::with_capacity(60);
    for idx in 0..60 {
        let mach_pt = 1.15 + (4.0 - 1.15) * (idx as f64) / 59.0;
        cone_wave_curve.push([
            (mach_pt * 1_000.0).round() / 1_000.0,
            (calc_slender_cone_wave_drag_cd(10.0, mach_pt) * 10_000.0).round() / 10_000.0,
        ]);
    }

    ValidationPayload {
        ok: true,
        rows,
        cone_wave_curve,
    }
}
