use rocket_catalog::{FairingProfile, VehicleConfiguration, VehicleSizingResult};

use crate::analytical::GeometryParams;

/// Derive parametric Aero & CFD vehicle dimensions directly from a sized launch vehicle.
pub fn geometry_params_from_sized_vehicle(
    config: &VehicleConfiguration,
    sized: &VehicleSizingResult,
) -> GeometryParams {
    let diameter_m = sized.core_diameter_m.max(0.05);
    let fairing_len_m = sized.fairing.nose_length_m.max(diameter_m * 1.5);
    let stages_len_m: f64 = sized.stages.iter().map(|st| st.stage_height_m).sum();
    let body_len_m = stages_len_m.max(diameter_m * 3.0);
    let nosecone_shape = match config.fairing_profile {
        FairingProfile::VonKarman => "von_karman",
        FairingProfile::TangentOgive => "ogive",
        FairingProfile::Biconic => "conic",
    };

    GeometryParams {
        nosecone_shape: nosecone_shape.to_string(),
        nosecone_length: (fairing_len_m * 1_000.0).round() / 1_000.0,
        body_length: (body_len_m * 1_000.0).round() / 1_000.0,
        diameter: (diameter_m * 1_000.0).round() / 1_000.0,
        fin_count: 4,
        fin_span: ((diameter_m * 0.65) * 1_000.0).round() / 1_000.0,
        fin_root_chord: ((diameter_m * 0.9) * 1_000.0).round() / 1_000.0,
        fin_tip_chord: ((diameter_m * 0.45) * 1_000.0).round() / 1_000.0,
        fin_sweep: ((diameter_m * 0.35) * 1_000.0).round() / 1_000.0,
        fin_thickness: (diameter_m * 0.03).clamp(0.004, 0.08),
        boattail_enabled: true,
        boattail_length: ((diameter_m * 0.45) * 1_000.0).round() / 1_000.0,
        boattail_aft_diameter: ((diameter_m * 0.82) * 1_000.0).round() / 1_000.0,
    }
    .normalized()
}
