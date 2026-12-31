pub mod atmosphere;
pub mod constants;
pub mod gas;

pub use atmosphere::{calc_us_standard_atmosphere, AtmosphereState};
pub use constants::{
    calc_circle_area_m2, DEFAULT_VAC_TO_SL_RATIO, G0_M_S2, GAMMA_AIR, MU_EARTH_M3_S2,
    OMEGA_EARTH_RAD_S, P_SL_PA, RHO_SL_KG_M3, R_AIR_J_KG_K, R_EARTH_M, T_SL_K,
};
pub use gas::{
    calc_dynamic_pressure_pa, calc_first_layer_thickness_m, calc_mach_number,
    calc_speed_of_sound_mps, calc_sutherland_viscosity_pa_s,
};

pub fn serde_default_true() -> bool {
    true
}
