use rocket_physics::{
    calc_dynamic_pressure_pa, calc_first_layer_thickness_m, calc_mach_number,
    calc_speed_of_sound_mps, calc_sutherland_viscosity_pa_s, calc_us_standard_atmosphere,
    GAMMA_AIR, RHO_SL_KG_M3, T_SL_K,
};
use serde::{Deserialize, Serialize};

use crate::solver_selection::{explain_physics_regime, select_solver, DEFAULT_MACH_CEILING};

const SUBSONIC_CEILING: f64 = 0.3;
const COMPRESSIBLE_SUBSONIC_CEILING: f64 = 0.8;
const TRANSONIC_CEILING: f64 = 1.2;

fn round_to(val: f64, decimals: i32) -> f64 {
    let scale = 10.0_f64.powi(decimals);
    (val * scale).round() / scale
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GeometryParams {
    #[serde(alias = "nosecone_shape")]
    pub nosecone_shape: String,
    #[serde(alias = "nosecone_length")]
    pub nosecone_length: f64,
    #[serde(alias = "body_length")]
    pub body_length: f64,
    pub diameter: f64,
    #[serde(alias = "fin_count")]
    pub fin_count: usize,
    #[serde(alias = "fin_span")]
    pub fin_span: f64,
    #[serde(alias = "fin_root_chord")]
    pub fin_root_chord: f64,
    #[serde(alias = "fin_tip_chord")]
    pub fin_tip_chord: f64,
    #[serde(alias = "fin_sweep")]
    pub fin_sweep: f64,
    #[serde(alias = "fin_thickness")]
    pub fin_thickness: f64,
    #[serde(alias = "boattail_enabled", default = "rocket_physics::serde_default_true")]
    pub boattail_enabled: bool,
    #[serde(alias = "boattail_length")]
    pub boattail_length: f64,
    #[serde(alias = "boattail_aft_diameter")]
    pub boattail_aft_diameter: f64,
}

impl Default for GeometryParams {
    fn default() -> Self {
        Self {
            nosecone_shape: "ogive".to_string(),
            nosecone_length: 0.45,
            body_length: 1.55,
            diameter: 0.15,
            fin_count: 4,
            fin_span: 0.14,
            fin_root_chord: 0.24,
            fin_tip_chord: 0.11,
            fin_sweep: 0.09,
            fin_thickness: 0.008,
            boattail_enabled: true,
            boattail_length: 0.14,
            boattail_aft_diameter: 0.15 * 0.72,
        }
    }
}

impl GeometryParams {
    /// Normalize bounds on all geometry dimensions to safe valid physical limits.
    pub fn normalized(&self) -> Self {
        let diameter_m = self.diameter.max(0.01);
        let shape = match self.nosecone_shape.trim().to_ascii_lowercase().as_str() {
            "conic" | "ogive" | "von_karman" | "lv_haack" | "parabolic" => {
                self.nosecone_shape.trim().to_ascii_lowercase()
            }
            _ => "ogive".to_string(),
        };
        let tail_len = if self.boattail_enabled {
            self.boattail_length.max(0.0)
        } else {
            0.0
        };
        let aft_dia = if self.boattail_enabled {
            self.boattail_aft_diameter.clamp(0.01, diameter_m)
        } else {
            diameter_m
        };
        Self {
            nosecone_shape: shape,
            nosecone_length: self.nosecone_length.max(0.01),
            body_length: self.body_length.max(0.01),
            diameter: diameter_m,
            fin_count: self.fin_count.clamp(3, 8),
            fin_span: self.fin_span.max(0.01),
            fin_root_chord: self.fin_root_chord.max(0.01),
            fin_tip_chord: self.fin_tip_chord.max(0.01),
            fin_sweep: self.fin_sweep.max(0.0),
            fin_thickness: self.fin_thickness.max(0.001),
            boattail_enabled: self.boattail_enabled,
            boattail_length: tail_len,
            boattail_aft_diameter: aft_dia,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FlowConditionArgs {
    #[serde(alias = "altitude_m")]
    pub altitude_m: f64,
    #[serde(alias = "velocity_mps")]
    pub velocity_mps: Option<f64>,
    pub mach: Option<f64>,
    #[serde(alias = "alpha_deg")]
    pub alpha_deg: f64,
    #[serde(alias = "beta_deg")]
    pub beta_deg: f64,
    #[serde(alias = "density_kg_m3")]
    pub density: Option<f64>,
    #[serde(alias = "temperature_k")]
    pub temperature: Option<f64>,
}

impl Default for FlowConditionArgs {
    fn default() -> Self {
        Self {
            altitude_m: 1500.0,
            velocity_mps: Some(420.0),
            mach: None,
            alpha_deg: 2.5,
            beta_deg: 0.0,
            density: None,
            temperature: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccuracyEnvelope {
    pub regime_label: String,
    pub cd_tolerance_pct: f64,
    pub xcp_tolerance_calibers: f64,
    pub caution: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentSlopes {
    pub nose_cn_alpha: f64,
    pub nose_xcp_m: f64,
    pub boattail_cn_alpha: f64,
    pub boattail_xcp_m: f64,
    pub fins_cn_alpha: f64,
    pub fins_xcp_m: f64,
    pub body_fin_interference_kfb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticalEvaluation {
    pub mach: f64,
    pub alpha_deg: f64,
    pub regime: String,
    pub cd: f64,
    pub cd0: f64,
    pub cdi: f64,
    pub cl: f64,
    pub cn: f64,
    pub cn_alpha_per_rad: f64,
    pub xcp_meters: f64,
    pub xcp_calibers: f64,
    pub reference_area_m2: f64,
    pub diameter_m: f64,
    pub total_length_m: f64,
    pub envelope: AccuracyEnvelope,
    pub components: ComponentSlopes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionReport {
    pub mach: f64,
    pub speed_of_sound_mps: f64,
    pub solver: String,
    pub solver_verified: bool,
    pub regime: String,
    pub compressible: bool,
    pub steady: bool,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub density_kg_m3: f64,
    pub dynamic_pressure_pa: f64,
    pub reynolds: f64,
    pub first_layer_meters: f64,
    pub warnings: Vec<String>,
    pub physics: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvelopeCurvePoint {
    pub altitude_km: f64,
    pub mach: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionPayload {
    pub ok: bool,
    pub message: String,
    pub warnings: Vec<String>,
    pub condition: ConditionReport,
    pub analytical: AnalyticalEvaluation,
    pub envelope_curve: Vec<EnvelopeCurvePoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticalInputRow {
    pub case_name: String,
    pub solver: String,
    pub mach: f64,
    pub alpha_deg: f64,
    pub cd: f64,
    pub cl: f64,
    pub cn: Option<f64>,
    pub xcp_meters: Option<f64>,
    pub temperature: Option<f64>,
    pub density: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticalResultRow {
    pub case_name: String,
    pub solver: String,
    pub mach: f64,
    pub alpha_deg: f64,
    pub regime: String,
    pub cfd_cd: f64,
    pub analytical_cd: f64,
    pub cd_delta_pct: f64,
    pub cfd_cl: f64,
    pub analytical_cl: f64,
    pub cfd_xcp_meters: Option<f64>,
    pub analytical_xcp_meters: f64,
    pub xcp_delta_calibers: Option<f64>,
    pub envelope_band: String,
    pub within_envelope: bool,
    pub badge: String,
    pub caution: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompareSummary {
    pub total_cases: usize,
    pub pass_count: usize,
    pub caution_count: usize,
}

fn nose_xcp_factor(shape: &str) -> f64 {
    match shape {
        "conic" => 2.0 / 3.0,
        "ogive" => 0.466,
        "von_karman" | "parabolic" => 0.50,
        "lv_haack" => 0.45,
        _ => 0.466,
    }
}

fn nose_wave_factor(shape: &str) -> f64 {
    match shape {
        "conic" => 1.0,
        "ogive" => 0.68,
        "von_karman" => 0.52,
        "lv_haack" => 0.56,
        "parabolic" => 0.60,
        _ => 0.68,
    }
}

/// Return analytical accuracy envelope tolerances for flight Mach number.
pub fn accuracy_envelope_for_mach(mach_num: f64) -> AccuracyEnvelope {
    if mach_num < SUBSONIC_CEILING {
        AccuracyEnvelope {
            regime_label: "Subsonic".to_string(),
            cd_tolerance_pct: 10.0,
            xcp_tolerance_calibers: 0.5,
            caution: "Incompressible subsonic flow (+/-10% Cd, +/-0.5 cal Xcp).".to_string(),
        }
    } else if mach_num < COMPRESSIBLE_SUBSONIC_CEILING {
        AccuracyEnvelope {
            regime_label: "Compressible Subsonic".to_string(),
            cd_tolerance_pct: 15.0,
            xcp_tolerance_calibers: 0.5,
            caution: "Prandtl-Glauert compressibility scaling (+/-15% Cd, +/-0.5 cal Xcp).".to_string(),
        }
    } else if mach_num < TRANSONIC_CEILING {
        AccuracyEnvelope {
            regime_label: "Transonic".to_string(),
            cd_tolerance_pct: 30.0,
            xcp_tolerance_calibers: 0.75,
            caution: "Transonic drag-divergence and unsteady shock caution (+/-30% Cd, +/-0.75 cal Xcp).".to_string(),
        }
    } else {
        AccuracyEnvelope {
            regime_label: "Supersonic".to_string(),
            cd_tolerance_pct: 15.0,
            xcp_tolerance_calibers: 0.75,
            caution: "Supersonic Ackeret wave-drag regime (+/-15% Cd, +/-0.75 cal Xcp).".to_string(),
        }
    }
}

fn calc_fin_cn_alpha_subsonic(
    fin_count: usize,
    span_over_dia: f64,
    mid_chord_len_m: f64,
    chord_sum_m: f64,
    mach_sub: f64,
) -> f64 {
    let beta_sub = (1.0 - mach_sub * mach_sub).max(0.2).sqrt();
    let aspect_term = (2.0 * mid_chord_len_m * beta_sub) / chord_sum_m;
    let denom = 1.0 + (1.0 + aspect_term * aspect_term).sqrt();
    let numerator = 4.0 * (fin_count as f64) * span_over_dia * span_over_dia;
    numerator / denom
}

fn calc_fin_cn_alpha_supersonic(
    fin_count: usize,
    exposed_span_m: f64,
    chord_sum_m: f64,
    ref_area_m2: f64,
    mach_sup: f64,
) -> f64 {
    let beta_sup = (mach_sup * mach_sup - 1.0).max(0.44).sqrt();
    let fin_area_pair_m2 = exposed_span_m * chord_sum_m;
    let fin_aspect = (4.0 * exposed_span_m * exposed_span_m) / fin_area_pair_m2.max(1e-6);
    let tip_factor = (1.0 - 1.0 / (2.0 * fin_aspect * beta_sup).max(1.1)).max(0.5);
    let panel_slope = (4.0 / beta_sup) * tip_factor;
    let area_ratio = fin_area_pair_m2 / (2.0 * ref_area_m2);
    0.5 * (fin_count as f64) * panel_slope * area_ratio
}

fn calc_wave_drag(
    mach_num: f64,
    radius_m: f64,
    nose_len_m: f64,
    nose_shape: &str,
    fin_count: usize,
    fin_t_over_c: f64,
    exposed_span_m: f64,
    mean_chord_m: f64,
    ref_area_m2: f64,
) -> f64 {
    if mach_num < COMPRESSIBLE_SUBSONIC_CEILING {
        return 0.0;
    }
    let half_angle_rad = radius_m.atan2(nose_len_m);
    let shape_factor = nose_wave_factor(nose_shape);
    let mach_eval = mach_num.max(TRANSONIC_CEILING);
    let beta_sup = (mach_eval * mach_eval - 1.0).max(0.44).sqrt();
    let nose_wave = shape_factor * (4.0 * half_angle_rad * half_angle_rad) / beta_sup;
    let fin_area_ratio = (exposed_span_m * mean_chord_m) / ref_area_m2;
    let fin_wave = (fin_count as f64) * ((4.0 * fin_t_over_c * fin_t_over_c) / beta_sup) * fin_area_ratio;
    let supersonic_wave = nose_wave + fin_wave;
    if mach_num >= TRANSONIC_CEILING {
        return supersonic_wave;
    }
    let transonic_frac = (mach_num - COMPRESSIBLE_SUBSONIC_CEILING) / (TRANSONIC_CEILING - COMPRESSIBLE_SUBSONIC_CEILING);
    let divergence_bump = 0.06 * (std::f64::consts::PI * transonic_frac).sin().powi(2);
    supersonic_wave * transonic_frac * transonic_frac + divergence_bump
}

/// Evaluate Barrowman normal force/Xcp and DATCOM/Hoerner drag buildup with accuracy envelope.
pub fn evaluate_analytical_envelope(
    geometry_params: &GeometryParams,
    condition: &FlowConditionArgs,
) -> AnalyticalEvaluation {
    let geom = geometry_params.normalized();
    let temp_k = condition.temperature.unwrap_or(T_SL_K).max(50.0);
    let density_kg_m3 = condition.density.unwrap_or(RHO_SL_KG_M3).max(1e-4);
    let velocity_mps = condition
        .velocity_mps
        .unwrap_or_else(|| condition.mach.unwrap_or(0.5) * calc_speed_of_sound_mps(temp_k, GAMMA_AIR))
        .max(0.1);
    let mach_num = velocity_mps / calc_speed_of_sound_mps(temp_k, GAMMA_AIR);
    let viscosity_pa_s = calc_sutherland_viscosity_pa_s(temp_k);
    let envelope = accuracy_envelope_for_mach(mach_num);

    let diameter_m = geom.diameter;
    let radius_m = 0.5 * diameter_m;
    let ref_area_m2 = std::f64::consts::PI * radius_m * radius_m;
    let nose_len_m = geom.nosecone_length;
    let body_len_m = geom.body_length;
    let tail_len_m = geom.boattail_length;
    let aft_dia_m = geom.boattail_aft_diameter;
    let total_len_m = nose_len_m + body_len_m + tail_len_m;

    let cn_alpha_nose = 2.0;
    let xcp_nose_m = nose_xcp_factor(&geom.nosecone_shape) * nose_len_m;

    let mut cn_alpha_tail = 0.0;
    let mut xcp_tail_m = nose_len_m + body_len_m;
    if tail_len_m > 0.0 && (aft_dia_m - diameter_m).abs() > 1e-6 {
        cn_alpha_tail = 2.0 * ((aft_dia_m / diameter_m).powi(2) - 1.0);
        let dia_ratio = diameter_m / aft_dia_m;
        xcp_tail_m = nose_len_m + body_len_m + (tail_len_m / 3.0) * (1.0 + 1.0 / (1.0 + dia_ratio));
    }

    let exposed_span_m = (geom.fin_span - radius_m).max(0.01);
    let chord_sum_m = geom.fin_root_chord + geom.fin_tip_chord;
    let mid_chord_dx_m = geom.fin_sweep + 0.5 * (geom.fin_tip_chord - geom.fin_root_chord);
    let mid_chord_len_m = (exposed_span_m * exposed_span_m + mid_chord_dx_m * mid_chord_dx_m).sqrt();
    let span_over_dia = exposed_span_m / diameter_m;

    let cn_alpha_fins_base = if mach_num < COMPRESSIBLE_SUBSONIC_CEILING {
        calc_fin_cn_alpha_subsonic(geom.fin_count, span_over_dia, mid_chord_len_m, chord_sum_m, mach_num)
    } else if mach_num >= TRANSONIC_CEILING {
        calc_fin_cn_alpha_supersonic(geom.fin_count, exposed_span_m, chord_sum_m, ref_area_m2, mach_num)
    } else {
        let low_slope = calc_fin_cn_alpha_subsonic(
            geom.fin_count,
            span_over_dia,
            mid_chord_len_m,
            chord_sum_m,
            COMPRESSIBLE_SUBSONIC_CEILING,
        );
        let high_slope = calc_fin_cn_alpha_supersonic(
            geom.fin_count,
            exposed_span_m,
            chord_sum_m,
            ref_area_m2,
            TRANSONIC_CEILING,
        );
        let blend = (mach_num - COMPRESSIBLE_SUBSONIC_CEILING) / (TRANSONIC_CEILING - COMPRESSIBLE_SUBSONIC_CEILING);
        low_slope + blend * (high_slope - low_slope)
    };

    let k_fb = 1.0 + radius_m / (exposed_span_m + radius_m);
    let cn_alpha_fins = k_fb * cn_alpha_fins_base;
    let fin_x_start_m = nose_len_m + body_len_m - geom.fin_root_chord;
    let sweep_term_m = (geom.fin_sweep / 3.0) * (geom.fin_root_chord + 2.0 * geom.fin_tip_chord) / chord_sum_m;
    let chord_term_m = (1.0 / 6.0) * (chord_sum_m - (geom.fin_root_chord * geom.fin_tip_chord) / chord_sum_m);
    let xcp_fins_m = fin_x_start_m + sweep_term_m + chord_term_m;

    let cn_alpha_total = (cn_alpha_nose + cn_alpha_tail + cn_alpha_fins).max(1e-4);
    let moment_sum_m = cn_alpha_nose * xcp_nose_m + cn_alpha_tail * xcp_tail_m + cn_alpha_fins * xcp_fins_m;
    let xcp_m = moment_sum_m / cn_alpha_total;

    let mean_chord_m = 0.5 * chord_sum_m;
    let re_body = (density_kg_m3 * velocity_mps * total_len_m / viscosity_pa_s.max(1e-12)).max(1.0e4);
    let re_fin = (density_kg_m3 * velocity_mps * mean_chord_m / viscosity_pa_s.max(1e-12)).max(1.0e4);
    let comp_factor = (1.0 + 0.144 * mach_num * mach_num).powf(0.65);
    let cf_body = 0.455 / (re_body.log10().powf(2.58) * comp_factor);
    let cf_fin = 0.455 / (re_fin.log10().powf(2.58) * comp_factor);

    let nose_wet_m2 = 0.72 * std::f64::consts::PI * diameter_m * (nose_len_m * nose_len_m + radius_m * radius_m).sqrt();
    let body_wet_m2 = std::f64::consts::PI * diameter_m * body_len_m;
    let tail_wet_m2 = if tail_len_m > 0.0 {
        std::f64::consts::PI * 0.5 * (diameter_m + aft_dia_m) * tail_len_m
    } else {
        0.0
    };
    let fineness = total_len_m / diameter_m;
    let body_form = 1.0 + 60.0 / fineness.powi(3) + 0.0025 * fineness;
    let cd_fric_body = cf_body * body_form * ((nose_wet_m2 + body_wet_m2 + tail_wet_m2) / ref_area_m2);

    let fin_wet_m2 = 2.0 * (geom.fin_count as f64) * exposed_span_m * mean_chord_m;
    let fin_t_over_c = geom.fin_thickness / mean_chord_m.max(1e-4);
    let fin_form = 1.0 + 2.0 * fin_t_over_c + 100.0 * fin_t_over_c.powi(4);
    let cd_fric_fins = cf_fin * fin_form * (fin_wet_m2 / ref_area_m2);

    let aft_ratio = (aft_dia_m / diameter_m).powi(2);
    let base_coeff = if mach_num < COMPRESSIBLE_SUBSONIC_CEILING {
        0.12 + 0.13 * mach_num * mach_num
    } else if mach_num < TRANSONIC_CEILING {
        0.203 + 0.047 * ((mach_num - COMPRESSIBLE_SUBSONIC_CEILING) / (TRANSONIC_CEILING - COMPRESSIBLE_SUBSONIC_CEILING))
    } else {
        0.25 / (1.0 + 0.18 * (mach_num - TRANSONIC_CEILING).powf(1.3))
    };
    let cd_base = base_coeff * aft_ratio;

    let cd_wave = calc_wave_drag(
        mach_num,
        radius_m,
        nose_len_m,
        &geom.nosecone_shape,
        geom.fin_count,
        fin_t_over_c,
        exposed_span_m,
        mean_chord_m,
        ref_area_m2,
    );
    let cd0 = cd_fric_body + cd_fric_fins + cd_base + cd_wave;

    let alpha_rad = condition.alpha_deg.to_radians();
    let cn_val = if alpha_rad.abs() > 1e-9 {
        let crossflow_term = 1.1 * alpha_rad.sin().powi(2) * ((diameter_m * total_len_m) / ref_area_m2);
        cn_alpha_total * alpha_rad + crossflow_term.copysign(alpha_rad)
    } else {
        0.0
    };
    let cl_val = cn_val * alpha_rad.cos() - cd0 * alpha_rad.sin();
    let cdi_val = (cn_val * alpha_rad.sin()).abs();
    let cd_total = cd0 + cdi_val;

    AnalyticalEvaluation {
        mach: round_to(mach_num, 4),
        alpha_deg: round_to(condition.alpha_deg, 3),
        regime: envelope.regime_label.clone(),
        cd: round_to(cd_total, 5),
        cd0: round_to(cd0, 5),
        cdi: round_to(cdi_val, 5),
        cl: round_to(cl_val, 5),
        cn: round_to(cn_val, 5),
        cn_alpha_per_rad: round_to(cn_alpha_total, 4),
        xcp_meters: round_to(xcp_m, 4),
        xcp_calibers: round_to(xcp_m / diameter_m, 3),
        reference_area_m2: round_to(ref_area_m2, 6),
        diameter_m: round_to(diameter_m, 4),
        total_length_m: round_to(total_len_m, 4),
        envelope,
        components: ComponentSlopes {
            nose_cn_alpha: round_to(cn_alpha_nose, 4),
            nose_xcp_m: round_to(xcp_nose_m, 4),
            boattail_cn_alpha: round_to(cn_alpha_tail, 4),
            boattail_xcp_m: round_to(xcp_tail_m, 4),
            fins_cn_alpha: round_to(cn_alpha_fins, 4),
            fins_xcp_m: round_to(xcp_fins_m, 4),
            body_fin_interference_kfb: round_to(k_fb, 4),
        },
    }
}

/// Evaluate flight atmosphere, solver selection, y+ wall layer, and Mach altitude curve.
pub fn evaluate_flight_condition(
    geom: &GeometryParams,
    altitude_m: f64,
    velocity_mps: f64,
    alpha_deg: f64,
    beta_deg: f64,
    target_y_plus: f64,
) -> Result<ConditionPayload, String> {
    if !altitude_m.is_finite() || !(0.0..=80_000.0).contains(&altitude_m) {
        return Err("Altitude must be between 0 and 80000 m.".to_string());
    }
    if !velocity_mps.is_finite() || velocity_mps <= 0.0 {
        return Err("Velocity must be positive.".to_string());
    }
    if !alpha_deg.is_finite() || !(-25.0..=25.0).contains(&alpha_deg) {
        return Err("Angle of attack must be between -25 and 25 degrees.".to_string());
    }

    let atmo = calc_us_standard_atmosphere(altitude_m);
    let sound_mps = calc_speed_of_sound_mps(atmo.temperature_k, GAMMA_AIR);
    let mach = calc_mach_number(velocity_mps, atmo.temperature_k, GAMMA_AIR);
    let dyn_pressure = calc_dynamic_pressure_pa(atmo.density_kg_m3, velocity_mps);
    let viscosity = calc_sutherland_viscosity_pa_s(atmo.temperature_k);
    let ref_len = geom.nosecone_length + geom.body_length;
    let reynolds = velocity_mps * ref_len * atmo.density_kg_m3 / viscosity.max(1e-12);
    let first_layer_m = calc_first_layer_thickness_m(
        target_y_plus,
        velocity_mps,
        atmo.density_kg_m3,
        viscosity,
        ref_len,
    );
    let selection = select_solver(mach, DEFAULT_MACH_CEILING)?;

    let mut warnings = selection.warnings.clone();
    if alpha_deg.abs() > 15.0 {
        warnings.push("High angle of attack (>15 deg): separated vortex flow may exceed linearized Barrowman range.".to_string());
    }

    let analytical = evaluate_analytical_envelope(
        geom,
        &FlowConditionArgs {
            altitude_m,
            velocity_mps: Some(velocity_mps),
            mach: None,
            alpha_deg,
            beta_deg,
            density: Some(atmo.density_kg_m3),
            temperature: Some(atmo.temperature_k),
        },
    );

    let envelope_curve = compute_accuracy_envelope_curve(velocity_mps, 120);
    let verified = matches!(
        selection.application.as_str(),
        "simpleFoam" | "rhoSimpleFoam" | "rhoPimpleFoam" | "rhoCentralFoam"
    );

    Ok(ConditionPayload {
        ok: true,
        message: format!("Selected {} ({}, Mach {:.3}).", selection.application, selection.regime, mach),
        warnings: warnings.clone(),
        condition: ConditionReport {
            mach: round_to(mach, 4),
            speed_of_sound_mps: round_to(sound_mps, 3),
            solver: selection.application,
            solver_verified: verified,
            regime: selection.regime,
            compressible: selection.compressible,
            steady: selection.steady,
            temperature_k: round_to(atmo.temperature_k, 2),
            pressure_pa: round_to(atmo.pressure_pa, 1),
            density_kg_m3: round_to(atmo.density_kg_m3, 5),
            dynamic_pressure_pa: round_to(dyn_pressure, 1),
            reynolds: reynolds.round(),
            first_layer_meters: first_layer_m,
            warnings,
            physics: explain_physics_regime(mach),
        },
        analytical,
        envelope_curve,
    })
}

/// Sample Mach profile from sea level to 50 km at fixed freestream speed.
pub fn compute_accuracy_envelope_curve(velocity_mps: f64, points: usize) -> Vec<EnvelopeCurvePoint> {
    let count = points.max(2);
    let mut curve = Vec::with_capacity(count);
    for idx in 0..count {
        let alt_m = 50_000.0 * (idx as f64) / ((count - 1) as f64);
        let atmo = calc_us_standard_atmosphere(alt_m);
        let mach = calc_mach_number(velocity_mps, atmo.temperature_k, GAMMA_AIR);
        curve.push(EnvelopeCurvePoint {
            altitude_km: round_to(alt_m / 1_000.0, 2),
            mach: round_to(mach, 4),
        });
    }
    curve
}

/// Compare CFD result rows against analytical Barrowman/DATCOM accuracy envelopes.
pub fn compare_cfd_to_analytical(
    rows: &[AnalyticalInputRow],
    geometry_params: &GeometryParams,
) -> (Vec<AnalyticalResultRow>, CompareSummary) {
    let norm_geom = geometry_params.normalized();
    let diameter_m = norm_geom.diameter;
    let mut out_rows = Vec::with_capacity(rows.len());
    let mut pass_count = 0_usize;

    for item in rows {
        let analytical = evaluate_analytical_envelope(
            &norm_geom,
            &FlowConditionArgs {
                altitude_m: 0.0,
                velocity_mps: None,
                mach: Some(item.mach),
                alpha_deg: item.alpha_deg,
                beta_deg: 0.0,
                density: item.density,
                temperature: item.temperature,
            },
        );
        let cd_tol_pct = analytical.envelope.cd_tolerance_pct;
        let xcp_tol_cal = analytical.envelope.xcp_tolerance_calibers;
        let ana_cd = analytical.cd;
        let cd_delta_pct = ((item.cd - ana_cd) / ana_cd.abs().max(1e-6)) * 100.0;
        let within_cd = cd_delta_pct.abs() <= cd_tol_pct;

        let (xcp_delta_cal, within_xcp, cfd_xcp_disp) = match item.xcp_meters {
            Some(cfd_xcp) if item.alpha_deg.abs() > 1e-4 => {
                let delta = round_to((cfd_xcp - analytical.xcp_meters) / diameter_m, 3);
                (Some(delta), delta.abs() <= xcp_tol_cal, Some(round_to(cfd_xcp, 4)))
            }
            _ => (None, true, None),
        };

        let within_envelope = within_cd && within_xcp;
        let badge = if within_envelope && analytical.regime != "Transonic" {
            pass_count += 1;
            "PASS".to_string()
        } else {
            "CAUTION".to_string()
        };

        out_rows.push(AnalyticalResultRow {
            case_name: item.case_name.clone(),
            solver: item.solver.clone(),
            mach: round_to(item.mach, 3),
            alpha_deg: round_to(item.alpha_deg, 2),
            regime: analytical.regime.clone(),
            cfd_cd: round_to(item.cd, 4),
            analytical_cd: round_to(ana_cd, 4),
            cd_delta_pct: round_to(cd_delta_pct, 2),
            cfd_cl: round_to(item.cl, 4),
            analytical_cl: round_to(analytical.cl, 4),
            cfd_xcp_meters: cfd_xcp_disp,
            analytical_xcp_meters: round_to(analytical.xcp_meters, 4),
            xcp_delta_calibers: xcp_delta_cal,
            envelope_band: format!("+/-{cd_tol_pct:.0}% Cd / +/-{xcp_tol_cal:.2} cal Xcp"),
            within_envelope,
            badge,
            caution: analytical.envelope.caution,
        });
    }

    let summary = CompareSummary {
        total_cases: out_rows.len(),
        pass_count,
        caution_count: out_rows.len().saturating_sub(pass_count),
    };
    (out_rows, summary)
}
