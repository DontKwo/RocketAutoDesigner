import { DEFAULT_ADVANCED_MODEL_DEFAULTS, ORBIT_REGIME_GUIDE } from "./formatters";
import type { StageConfig, VehicleConfiguration } from "../types/sizing";

export interface EllipticalOrbitMetrics {
  perigeeAltM: number;
  apogeeAltM: number;
  eccentricity: number;
  perigeeVelocityMs: number;
  rotationAssistMs: number;
  planeChangeDvMs: number;
  nominalTotalDvMs: number;
}

const MU_EARTH = 3.986004418e14;
const R_EARTH = 6_378_137.0;
const OMEGA_EARTH = 7.2921159e-5;

function calcPresetDv(preset: string): number | null {
  switch (preset) {
    case "leo285":
      return 9250;
    case "leo516":
      return 9400;
    case "sso980":
      return 9600;
    case "gto":
      return 11700;
    case "tli":
      return 12450;
    case "tmi":
      return 12850;
    default:
      return null;
  }
}

export function computeEllipticalOrbitMetrics(orbit: VehicleConfiguration["orbit"]): EllipticalOrbitMetrics {
  const perigeeRaw = orbit.perigee_altitude_m ?? 0;
  const apogeeRaw = orbit.apogee_altitude_m ?? 0;
  const hpM = Math.max(80_000, perigeeRaw > 0 ? perigeeRaw : orbit.altitude_m);
  const haM = Math.max(hpM, apogeeRaw > 0 ? apogeeRaw : hpM);
  const rpM = R_EARTH + hpM;
  const raM = R_EARTH + haM;
  const semiMajorM = 0.5 * (rpM + raM);
  const ecc = (raM - rpM) / (raM + rpM);
  const vPerigee = Math.sqrt(MU_EARTH * (2.0 / rpM - 1.0 / semiMajorM));
  const azRad = (orbit.launch_azimuth_deg * Math.PI) / 180;
  const latRad = (orbit.launch_latitude_deg * Math.PI) / 180;
  const rotAssist = OMEGA_EARTH * R_EARTH * Math.cos(latRad) * Math.sin(azRad);
  const planeChangeDv =
    orbit.inclination_deg < orbit.launch_latitude_deg
      ? 2.0 * vPerigee * Math.sin((((orbit.launch_latitude_deg - orbit.inclination_deg) * Math.PI) / 180) * 0.5)
      : 0;
  const presetDv = calcPresetDv(orbit.preset);
  const marginMult = 1 + (orbit.dv_margin_pct || 0) / 100;
  const nominalTotalDvMs = (presetDv ?? (vPerigee - rotAssist + 1450 + planeChangeDv + orbit.insertion_margin_m_s)) * marginMult;
  return {
    perigeeAltM: hpM,
    apogeeAltM: haM,
    eccentricity: ecc,
    perigeeVelocityMs: vPerigee,
    rotationAssistMs: rotAssist,
    planeChangeDvMs: planeChangeDv,
    nominalTotalDvMs,
  };
}

export function createDefaultVehicleConfiguration(): VehicleConfiguration {
  const s1: StageConfig = {
    stage_number: 1,
    engine_id: "f_1",
    engine_count: 5,
    structural_mass_fraction_override: 0.941,
    tank_material: "al_li2195",
    pressurization: "helium_copv",
    common_bulkhead: false,
    delta_v_split_frac: 0.32,
    recovery_mode: "expendable",
  };
  const s2: StageConfig = {
    stage_number: 2,
    engine_id: "j_2",
    engine_count: 5,
    structural_mass_fraction_override: 0.925,
    tank_material: "al_li2195",
    pressurization: "autogenous",
    common_bulkhead: true,
    delta_v_split_frac: 0.48,
    recovery_mode: "expendable",
  };
  const s3: StageConfig = {
    stage_number: 3,
    engine_id: "j_2",
    engine_count: 1,
    structural_mass_fraction_override: 0.910,
    tank_material: "al_li2195",
    pressurization: "autogenous",
    common_bulkhead: true,
    delta_v_split_frac: 0.20,
    recovery_mode: "expendable",
  };
  return {
    name: "Saturn V Heavy Lift",
    payload_mass_kg: 118_000,
    payload_diameter_m: 6.6,
    payload_length_m: 18.0,
    orbit: {
      preset: "custom",
      altitude_m: 185_200,
      perigee_altitude_m: 185_200,
      apogee_altitude_m: 185_200,
      eccentricity: 0.0,
      inclination_deg: 28.5,
      launch_latitude_deg: 28.5,
      launch_azimuth_deg: 90.0,
      insertion_margin_m_s: 150.0,
      dv_margin_pct: 2.5,
      coast_duration_s: 0.0,
    },
    required_delta_v_m_s: null,
    core_diameter_m: 10.06,
    stage_count: 3,
    booster_engine_id: null,
    booster_count: 0,
    booster_recovery_mode: "expendable",
    recovery_optimizer_enabled: true,
    stages: [s1, s2, s3],
    staging_mode: "cold_pneumatic_ullage",
    cryo_state: "standard_boiling",
    fairing_profile: "von_karman",
    fairing_reusable: false,
    mass_margin_frac: 0.02,
    max_q_throttle_frac: 0.72,
    max_q_bucket_duration_s: 24.0,
    g_limit: 4.5,
    expected_reuses: 1,
    production_quantity: 15,
    constraints: {
      max_cost_usd: 2_500_000_000,
      max_glow_kg: 3_500_000,
      min_glow_kg: 100_000,
      max_core_diameter_m: 14.0,
      max_total_height_m: 125,
      max_g_limit: 4.5,
      max_core_engines: 33,
      max_upper_engines: 6,
      allowed_booster_counts: [0, 2, 3, 4, 6],
      min_liftoff_tw0: 1.10,
      max_liftoff_tw0: 1.65,
      min_upper_tw0: 0.18,
      max_upper_tw0: 1.45,
      enforce_base_packing: true,
      min_payload_frac: 0.005,
      max_payload_frac: 0.08,
      min_core_only_tw0: 0.7,
      max_core_only_tw0: 2.2,
      min_stage3_tw0: 0.15,
      max_stage3_tw0: 1.5,
      min_strapon_count: 0,
      max_strapon_count: 6,
      mf_lox_lh2: 0.905,
      mf_lox_rp1: 0.940,
      mf_lox_ch4: 0.925,
      mf_solid: 0.880,
      max_slenderness_ld: 22.0,
      stage1_allowed_engines: [],
      stage2_allowed_engines: [],
      stage3_allowed_engines: [],
      booster_allowed_engines: [],
      stage1_allowed_propellants: [],
      stage2_allowed_propellants: [],
      stage3_allowed_propellants: [],
      stage1_allowed_cycles: [],
      stage2_allowed_cycles: [],
      stage3_allowed_cycles: [],
    },
    custom_engines: [],
    advanced_defaults: { ...DEFAULT_ADVANCED_MODEL_DEFAULTS },
  };
}

export function createPresetVehicleConfiguration(presetId: string): VehicleConfiguration {
  const base = createDefaultVehicleConfiguration();
  if (presetId === "falcon_9") {
    return {
      ...base,
      name: "Falcon 9 Block 5",
      payload_mass_kg: 15_500,
      payload_diameter_m: 4.6,
      payload_length_m: 6.7,
      core_diameter_m: 3.66,
      stage_count: 2,
      cryo_state: "subcooled_densified",
      fairing_reusable: true,
      expected_reuses: 15,
      stages: [
        { ...base.stages[0], stage_number: 1, engine_id: "merlin_1d", engine_count: 9, structural_mass_fraction_override: 0.949, delta_v_split_frac: 0.38, recovery_mode: "downrange_landing_asds" },
        { ...base.stages[1], stage_number: 2, engine_id: "merlin_1d_vac", engine_count: 1, structural_mass_fraction_override: 0.962, delta_v_split_frac: 0.62, recovery_mode: "expendable" },
      ],
      constraints: { ...base.constraints, min_liftoff_tw0: 1.15, min_upper_tw0: 0.5, max_cost_usd: 120_000_000, max_glow_kg: 700_000, max_core_diameter_m: 4.5, max_total_height_m: 80.0, enforce_base_packing: false },
    };
  }
  if (presetId === "electron") {
    return {
      ...base,
      name: "Electron Light Class",
      payload_mass_kg: 300,
      payload_diameter_m: 1.0,
      payload_length_m: 1.5,
      core_diameter_m: 1.2,
      stage_count: 2,
      g_limit: 5.5,
      expected_reuses: 5,
      stages: [
        { ...base.stages[0], stage_number: 1, engine_id: "rutherford", engine_count: 9, tank_material: "cfrp_composite", structural_mass_fraction_override: 0.907, delta_v_split_frac: 0.38, recovery_mode: "parachute_mid_air_catch" },
        { ...base.stages[1], stage_number: 2, engine_id: "rutherford_vac", engine_count: 1, tank_material: "cfrp_composite", structural_mass_fraction_override: 0.900, delta_v_split_frac: 0.62, recovery_mode: "expendable" },
      ],
      constraints: { ...base.constraints, min_glow_kg: 5_000, max_glow_kg: 40_000, min_liftoff_tw0: 1.15, min_upper_tw0: 0.3, max_cost_usd: 15_000_000, max_core_diameter_m: 2.0, max_total_height_m: 28.0, max_g_limit: 6.0, enforce_base_packing: false },
    };
  }
  if (presetId === "sls_block_1") {
    return {
      ...base,
      name: "SLS Block 1",
      payload_mass_kg: 95_000,
      payload_diameter_m: 8.4,
      payload_length_m: 19.0,
      core_diameter_m: 8.4,
      stage_count: 2,
      booster_count: 2,
      booster_engine_id: "sls_fsrb",
      mass_margin_frac: 0.05,
      stages: [
        { ...base.stages[0], stage_number: 1, engine_id: "rs_25", engine_count: 4, structural_mass_fraction_override: 0.915, delta_v_split_frac: 0.92, recovery_mode: "expendable" },
        { ...base.stages[1], stage_number: 2, engine_id: "rl_10a", engine_count: 1, structural_mass_fraction_override: 0.890, delta_v_split_frac: 0.08, recovery_mode: "expendable" },
      ],
      constraints: { ...base.constraints, min_liftoff_tw0: 1.15, max_liftoff_tw0: 1.7, min_upper_tw0: 0.05, max_glow_kg: 3_200_000, max_core_diameter_m: 10.0, max_total_height_m: 120.0, enforce_base_packing: false },
    };
  }
  if (presetId === "vulcan_vc6l" || presetId === "vulcan_vc6l_gto") {
    const vc6l: VehicleConfiguration = {
      ...base,
      name: "Vulcan Centaur VC6L",
      payload_mass_kg: 27_200,
      payload_diameter_m: 5.4,
      payload_length_m: 16.0,
      core_diameter_m: 5.4,
      stage_count: 2,
      booster_count: 6,
      booster_engine_id: "gem_63xl",
      mass_margin_frac: 0.05,
      stages: [
        { ...base.stages[0], stage_number: 1, engine_id: "be_4", engine_count: 2, structural_mass_fraction_override: 0.935, delta_v_split_frac: 0.45, recovery_mode: "expendable" },
        { ...base.stages[1], stage_number: 2, engine_id: "rl_10c_1", engine_count: 2, tank_material: "stainless304_l", structural_mass_fraction_override: 0.900, delta_v_split_frac: 0.55, recovery_mode: "expendable" },
      ],
      constraints: { ...base.constraints, min_liftoff_tw0: 1.15, max_liftoff_tw0: 2.5, min_upper_tw0: 0.15, max_core_only_tw0: 2.5, max_glow_kg: 1_200_000, max_cost_usd: 400_000_000, max_core_diameter_m: 7.0, max_total_height_m: 85.0, enforce_base_packing: false },
    };
    if (presetId === "vulcan_vc6l") return vc6l;
    const gtoGuide = ORBIT_REGIME_GUIDE.find((entry) => entry.id === "gto");
    const perigeeM = gtoGuide ? gtoGuide.perigeeKm * 1000 : 185_200;
    const apogeeM = gtoGuide ? gtoGuide.apogeeKm * 1000 : 35_786_000;
    return {
      ...vc6l,
      name: "Vulcan Centaur VC6L (GTO)",
      payload_mass_kg: 15_300,
      orbit: { ...vc6l.orbit, preset: "gto", altitude_m: perigeeM, perigee_altitude_m: perigeeM, apogee_altitude_m: apogeeM, eccentricity: gtoGuide?.eccentricity ?? 0.7306, inclination_deg: gtoGuide?.inclinationDeg ?? 27.0 },
    };
  }
  if (presetId === "new_glenn") {
    return {
      ...base,
      name: "Blue Origin New Glenn",
      payload_mass_kg: 45_000,
      payload_diameter_m: 7.0,
      payload_length_m: 18.0,
      core_diameter_m: 7.0,
      stage_count: 2,
      expected_reuses: 15,
      mass_margin_frac: 0.05,
      stages: [
        { ...base.stages[0], stage_number: 1, engine_id: "be_4", engine_count: 7, structural_mass_fraction_override: 0.938, delta_v_split_frac: 0.44, recovery_mode: "downrange_landing_asds" },
        { ...base.stages[1], stage_number: 2, engine_id: "be_3u", engine_count: 2, structural_mass_fraction_override: 0.912, delta_v_split_frac: 0.56, recovery_mode: "expendable" },
      ],
      constraints: { ...base.constraints, min_liftoff_tw0: 1.15, min_upper_tw0: 0.18, max_glow_kg: 2_500_000, max_cost_usd: 500_000_000, max_core_diameter_m: 8.5, max_total_height_m: 110.0, enforce_base_packing: false },
    };
  }
  if (presetId === "starship") {
    return {
      ...base,
      name: "Starship Super Heavy",
      payload_mass_kg: 100_000,
      payload_diameter_m: 9.0,
      payload_length_m: 17.0,
      core_diameter_m: 9.0,
      stage_count: 2,
      staging_mode: "hot_staging_vented_ring",
      cryo_state: "subcooled_densified",
      expected_reuses: 25,
      mass_margin_frac: 0.05,
      stages: [
        { ...base.stages[0], stage_number: 1, engine_id: "raptor_2", engine_count: 33, tank_material: "stainless304_l", pressurization: "autogenous", structural_mass_fraction_override: 0.935, delta_v_split_frac: 0.34, recovery_mode: "return_to_launch_site_rtls" },
        { ...base.stages[1], stage_number: 2, engine_id: "raptor_vac", engine_count: 6, tank_material: "stainless304_l", pressurization: "autogenous", structural_mass_fraction_override: 0.910, delta_v_split_frac: 0.66, recovery_mode: "expendable" },
      ],
      constraints: { ...base.constraints, min_liftoff_tw0: 1.15, max_liftoff_tw0: 2.1, min_upper_tw0: 0.2, max_upper_tw0: 1.85, max_glow_kg: 6_000_000, max_cost_usd: 500_000_000, max_core_diameter_m: 10.5, max_total_height_m: 135.0, enforce_base_packing: false },
    };
  }
  return base;
}
