pub const G0_M_S2: f64 = 9.80665;
pub const MU_EARTH_M3_S2: f64 = 3.986004418e14;
pub const R_EARTH_M: f64 = 6_378_137.0;
pub const OMEGA_EARTH_RAD_S: f64 = 7.2921159e-5;
pub const P_SL_PA: f64 = 101_325.0;
pub const RHO_SL_KG_M3: f64 = 1.225;
pub const T_SL_K: f64 = 288.15;
pub const GAMMA_AIR: f64 = 1.4;
pub const R_AIR_J_KG_K: f64 = 287.05;
pub const DEFAULT_VAC_TO_SL_RATIO: f64 = 1.1;

/// Compute cross-sectional circle area in square meters from diameter.
pub fn calc_circle_area_m2(diameter_m: f64) -> f64 {
    let radius_m = 0.5 * diameter_m;
    std::f64::consts::PI * radius_m * radius_m
}
