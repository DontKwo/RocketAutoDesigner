use serde::{Deserialize, Serialize};

use crate::constants::{G0_M_S2, R_AIR_J_KG_K};

const TOP_LAYER_ALT_M: f64 = 84_852.0;
const TOP_LAYER_TEMP_K: f64 = 186.946;
const TOP_LAYER_PRESSURE_PA: f64 = 3.95642e-1;
const UPPER_SCALE_HEIGHT_M: f64 = 50_000.0;

const LAYER_BASE_ALT_M: [f64; 8] = [
    0.0,
    11_000.0,
    20_000.0,
    32_000.0,
    47_000.0,
    51_000.0,
    71_000.0,
    TOP_LAYER_ALT_M,
];
const LAYER_BASE_TEMP_K: [f64; 8] = [
    288.15,
    216.65,
    216.65,
    228.65,
    270.65,
    270.65,
    214.65,
    TOP_LAYER_TEMP_K,
];
const LAYER_LAPSE_RATE_K_M: [f64; 8] = [-0.0065, 0.0, 0.001, 0.0028, 0.0, -0.0028, -0.002, 0.0];
const LAYER_BASE_PRESSURE_PA: [f64; 8] = [
    101_325.0,
    22_632.06,
    5_474.889,
    868.0187,
    110.9063,
    66.93887,
    3.956420,
    TOP_LAYER_PRESSURE_PA,
];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AtmosphereState {
    pub altitude_m: f64,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub density_kg_m3: f64,
    pub approximate: bool,
}

/// Evaluate US Standard Atmosphere 1976 state with exponential extension above 84.852 km.
pub fn calc_us_standard_atmosphere(altitude_m: f64) -> AtmosphereState {
    if altitude_m > TOP_LAYER_ALT_M {
        let dh_m = altitude_m - TOP_LAYER_ALT_M;
        let exponent = -dh_m / UPPER_SCALE_HEIGHT_M;
        let pressure_pa = TOP_LAYER_PRESSURE_PA * exponent.exp();
        let density_kg_m3 = pressure_pa / (R_AIR_J_KG_K * TOP_LAYER_TEMP_K);
        return AtmosphereState {
            altitude_m,
            temperature_k: TOP_LAYER_TEMP_K,
            pressure_pa,
            density_kg_m3,
            approximate: true,
        };
    }

    let mut layer = 0_usize;
    for idx in 1..LAYER_BASE_ALT_M.len() {
        if altitude_m >= LAYER_BASE_ALT_M[idx] {
            layer = idx;
        }
    }

    let h0_m = LAYER_BASE_ALT_M[layer];
    let t0_k = LAYER_BASE_TEMP_K[layer];
    let p0_pa = LAYER_BASE_PRESSURE_PA[layer];
    let lapse_k_m = LAYER_LAPSE_RATE_K_M[layer];
    let dh_m = altitude_m - h0_m;

    let (temperature_k, pressure_pa) = if lapse_k_m.abs() < 1e-12 {
        let exp_arg = -G0_M_S2 * dh_m / (R_AIR_J_KG_K * t0_k);
        (t0_k, p0_pa * exp_arg.exp())
    } else {
        let temp_k = t0_k + lapse_k_m * dh_m;
        let power_exp = -G0_M_S2 / (lapse_k_m * R_AIR_J_KG_K);
        let ratio = temp_k / t0_k;
        (temp_k, p0_pa * ratio.powf(power_exp))
    };

    let density_kg_m3 = pressure_pa / (R_AIR_J_KG_K * temperature_k);
    AtmosphereState {
        altitude_m,
        temperature_k,
        pressure_pa,
        density_kg_m3,
        approximate: false,
    }
}
