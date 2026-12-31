use crate::constants::{GAMMA_AIR, R_AIR_J_KG_K};

const SUTHERLAND_MU_REF: f64 = 1.716e-5;
const SUTHERLAND_T_REF_K: f64 = 273.15;
const SUTHERLAND_S_K: f64 = 110.4;

/// Compute calorically perfect speed of sound in m/s at given static temperature.
pub fn calc_speed_of_sound_mps(temperature_k: f64, gamma: f64) -> f64 {
    let gam = if gamma > 0.0 { gamma } else { GAMMA_AIR };
    (gam * R_AIR_J_KG_K * temperature_k.max(1.0)).sqrt()
}

/// Compute dynamic viscosity of air in Pa*s using Sutherland's law.
pub fn calc_sutherland_viscosity_pa_s(temperature_k: f64) -> f64 {
    let t_clamped = temperature_k.max(1.0);
    let ratio = t_clamped / SUTHERLAND_T_REF_K;
    let num = SUTHERLAND_T_REF_K + SUTHERLAND_S_K;
    let denom = t_clamped + SUTHERLAND_S_K;
    SUTHERLAND_MU_REF * ratio.powf(1.5) * (num / denom)
}

/// Compute freestream Mach number from velocity and temperature.
pub fn calc_mach_number(velocity_mps: f64, temperature_k: f64, gamma: f64) -> f64 {
    velocity_mps / calc_speed_of_sound_mps(temperature_k, gamma)
}

/// Compute freestream dynamic pressure in Pascals.
pub fn calc_dynamic_pressure_pa(density_kg_m3: f64, velocity_mps: f64) -> f64 {
    0.5 * density_kg_m3 * velocity_mps * velocity_mps
}

/// Compute prism first-layer thickness in meters to hit a target wall y+.
pub fn calc_first_layer_thickness_m(
    target_y_plus: f64,
    velocity_mps: f64,
    density_kg_m3: f64,
    viscosity_pa_s: f64,
    ref_length_m: f64,
) -> f64 {
    let re = (density_kg_m3 * velocity_mps * ref_length_m / viscosity_pa_s.max(1e-12)).max(1.0e3);
    let cf = 0.058 * re.powf(-0.2);
    let tau_w = 0.5 * density_kg_m3 * velocity_mps * velocity_mps * cf;
    let u_tau = (tau_w / density_kg_m3.max(1e-9)).sqrt().max(1e-6);
    (target_y_plus * viscosity_pa_s / (density_kg_m3.max(1e-9) * u_tau)).max(1e-7)
}
