use rocket_sizer_core::commands::database_commands::{
    get_heritage_engines, get_heritage_vehicles,
};
use rocket_sizer_core::commands::geometry_commands::solve_engine_circle_packing;
use rocket_sizer_core::commands::propulsion_commands::scale_rubber_engine;
use rocket_sizer_core::commands::sizing_commands::{
    evaluate_manual_architecture, run_combinatorial_sizing,
};
use rocket_sizer_core::core::models::mission::{
    ConstraintEnvelope, CryoStateMode, FairingProfile, MissionPreset, OptimizationStrategy,
    OrbitTarget, PressurizationMode, RecoveryMode, StagingArchitectureMode, TankMaterialPreset,
};
use rocket_sizer_core::core::models::vehicle::{SizingRequest, StageConfig, VehicleConfiguration};
use rocket_sizer_core::core::packaging::{EnginePlacementInput, PackingConstraints};
use serde_json::Value;
use std::collections::HashSet;

fn make_stage(
    stage_number: u8,
    engine_id: &str,
    engine_count: usize,
    split: f64,
    rec: RecoveryMode,
) -> StageConfig {
    StageConfig {
        stage_number,
        engine_id: engine_id.to_string(),
        engine_count,
        structural_mass_fraction_override: None,
        tank_material: TankMaterialPreset::AlLi2195,
        pressurization: PressurizationMode::HeliumCopv,
        common_bulkhead: false,
        delta_v_split_frac: split,
        recovery_mode: rec,
    }
}

fn falcon9_config(payload_mass_kg: f64) -> VehicleConfiguration {
    VehicleConfiguration {
        name: "Falcon 9 Invariant Case".to_string(),
        payload_mass_kg,
        payload_diameter_m: 4.6,
        payload_length_m: 11.0,
        orbit: OrbitTarget {
            preset: MissionPreset::Leo285,
            ..OrbitTarget::default()
        },
        required_delta_v_m_s: Some(9_020.0),
        core_diameter_m: 3.7,
        stage_count: 2,
        booster_engine_id: None,
        booster_count: 0,
        stages: vec![
            make_stage(1, "merlin_1d", 9, 0.37, RecoveryMode::Expendable),
            make_stage(2, "merlin_1d_vac", 1, 0.63, RecoveryMode::Expendable),
        ],
        staging_mode: StagingArchitectureMode::ColdPneumaticUllage,
        cryo_state: CryoStateMode::SubcooledDensified,
        fairing_profile: FairingProfile::VonKarman,
        fairing_reusable: true,
        mass_margin_frac: 0.01,
        max_q_throttle_frac: 0.72,
        max_q_bucket_duration_s: 22.0,
        g_limit: 4.5,
        expected_reuses: 15,
        production_quantity: 50,
        constraints: ConstraintEnvelope::default(),
        custom_engines: Vec::new(),
        booster_recovery_mode: RecoveryMode::Expendable,
        recovery_optimizer_enabled: true,
        advanced_defaults: Default::default(),
    }
}

const OPTIONAL_BOOSTER_FIELDS: [&str; 6] = [
    "boost_eff_isp_s",
    "boost_phase_dv_m_s",
    "core_only_dv_m_s",
    "strapon_burn_time_s",
    "core_burn_margin_s",
    "required_delta_v_m_s",
];

fn check_numeric_fields(val: &Value, path: &str) {
    match val {
        Value::Object(map) => {
            for (k, v) in map {
                let next_path = format!("{path}.{k}");
                let suffix_checked = ["_kg", "_m", "_n", "_s", "_usd", "_pct"]
                    .iter()
                    .any(|s| k.ends_with(s));
                let is_expected_optional = OPTIONAL_BOOSTER_FIELDS.contains(&k.as_str());
                if suffix_checked && !is_expected_optional {
                    assert!(
                        !v.is_null(),
                        "unexpected null at {next_path} (possible NaN serialization)"
                    );
                }
                if k.ends_with("_kg") {
                    if let Some(num) = v.as_f64() {
                        assert!(num >= 0.0, "negative mass {num} at {next_path}");
                    }
                }
                check_numeric_fields(v, &next_path);
            }
        }
        Value::Array(arr) => {
            for (idx, item) in arr.iter().enumerate() {
                check_numeric_fields(item, &format!("{path}[{idx}]"));
            }
        }
        _ => {}
    }
}

#[test]
fn invariant_1_combinatorial_search_is_deterministic() {
    let req = SizingRequest {
        base_config: falcon9_config(20_000.0),
        strategy: OptimizationStrategy::MinimizeGlow,
        glow_weight: 0.5,
        cost_weight: 0.5,
        dry_mass_weight: 0.0,
        allow_same_engine_stages: true,
        enforce_same_engine_stages: Vec::new(),
        enforce_same_fuel_stages: Vec::new(),
        include_boosters: false,
        dv_grid_steps: 4,
        max_results: 5,
    };
    let mut a = serde_json::to_value(
        run_combinatorial_sizing(req.clone())
            .expect("first search succeeds")
            .best_result
            .expect("first search produces best_result"),
    )
    .expect("serializes");
    let mut b = serde_json::to_value(
        run_combinatorial_sizing(req)
            .expect("second search succeeds")
            .best_result
            .expect("second search produces best_result"),
    )
    .expect("serializes");
    if let Some(obj) = a.as_object_mut() {
        obj.remove("solver_elapsed_ms");
    }
    if let Some(obj) = b.as_object_mut() {
        obj.remove("solver_elapsed_ms");
    }
    assert_eq!(a, b);
}

#[test]
fn invariant_2_more_payload_increases_glow() {
    let base_payload_kg = 20_000.0;
    let heavy_payload_kg = base_payload_kg * 1.1;
    let res_base = evaluate_manual_architecture(falcon9_config(base_payload_kg)).expect("base eval succeeds");
    let res_heavy = evaluate_manual_architecture(falcon9_config(heavy_payload_kg)).expect("1.1P eval succeeds");
    assert!(
        res_heavy.glow_kg > res_base.glow_kg,
        "expected GLOW({}) = {} > GLOW({}) = {}",
        heavy_payload_kg,
        res_heavy.glow_kg,
        base_payload_kg,
        res_base.glow_kg
    );
}

#[test]
fn invariant_3_no_nan_or_negative_masses_in_result() {
    let res = evaluate_manual_architecture(falcon9_config(22_000.0)).expect("eval succeeds");
    let serialized = serde_json::to_value(&res).expect("serializes");
    check_numeric_fields(&serialized, "result");
}

#[test]
fn invariant_4_catalog_integrity_all_records() {
    let vehicles = get_heritage_vehicles().expect("vehicles load");
    let engines = get_heritage_engines().expect("engines load");

    let mut engine_ids = HashSet::new();
    for eng in &engines {
        assert!(
            engine_ids.insert(eng.id.value.clone()),
            "duplicate engine id: {}",
            eng.id.value
        );
        assert!(
            eng.isp_vac_s.value >= 150.0 && eng.isp_vac_s.value <= 480.0,
            "engine {} vac Isp {} out of [150, 480]",
            eng.id.value,
            eng.isp_vac_s.value
        );
        assert!(
            eng.isp_sl_s.value <= eng.isp_vac_s.value,
            "engine {} sl Isp {} > vac Isp {}",
            eng.id.value,
            eng.isp_sl_s.value,
            eng.isp_vac_s.value
        );
        assert!(
            eng.thrust_vac_n.value > 0.0,
            "engine {} thrust_vac_n {} <= 0",
            eng.id.value,
            eng.thrust_vac_n.value
        );
    }

    let mut vehicle_ids = HashSet::new();
    for veh in &vehicles {
        assert!(
            vehicle_ids.insert(veh.id.value.clone()),
            "duplicate vehicle id: {}",
            veh.id.value
        );
        for (field, eid) in [
            ("s1_engine_id", &veh.s1_engine_id.value),
            ("s2_engine_id", &veh.s2_engine_id.value),
            ("booster_engine_id", &veh.booster_engine_id.value),
        ] {
            if !eid.is_empty() && eid != "none" {
                assert!(
                    engine_ids.contains(eid),
                    "vehicle {} references missing engine {eid} in {field}",
                    veh.id.value
                );
            }
        }
    }
}

#[test]
fn invariant_5_rubber_engine_identity_at_reference_thrust() {
    let engines = get_heritage_engines().expect("engines load");
    let ref_eng = engines
        .iter()
        .find(|e| e.id.value == "raptor_2")
        .expect("raptor_2 exists");
    let scaled = scale_rubber_engine(ref_eng.clone(), ref_eng.thrust_vac_n.value, None).expect("rubber scaling succeeds");
    let mass_err = (scaled.dry_mass_kg.value - ref_eng.dry_mass_kg.value).abs() / ref_eng.dry_mass_kg.value;
    assert!(
        mass_err <= 0.01,
        "identity scaling mass error {:.2}% exceeds 1%",
        mass_err * 100.0
    );
    assert!(
        (scaled.isp_vac_s.value - ref_eng.isp_vac_s.value).abs() <= 1e-6,
        "vacuum Isp changed from {} to {}",
        ref_eng.isp_vac_s.value,
        scaled.isp_vac_s.value
    );
}

#[test]
fn invariant_6_circle_packing_geometry() {
    let nozzle_d = 1.0;
    let stage_d = 6.0 * nozzle_d;
    let stage_r = stage_d * 0.5;
    for n in [1_usize, 2, 3, 5, 7, 9] {
        let inputs: Vec<EnginePlacementInput> = (0..n)
            .map(|i| EnginePlacementInput {
                id: format!("eng_{i}"),
                nozzle_diameter_m: nozzle_d,
                gimbal_lever_arm_m: 0.0,
                tvc_angle_deg: 0.0,
                custom_x_m: None,
                custom_y_m: None,
                enabled: true,
            })
            .collect();
        let res = solve_engine_circle_packing(stage_d, inputs, PackingConstraints::default())
            .expect("circle packing runs");
        assert!(res.fits, "N={n} engines should fit in diameter {stage_d}");
        assert_eq!(res.placements.len(), n);
        for (i, a) in res.placements.iter().enumerate() {
            let radial = a.x_m.hypot(a.y_m) + nozzle_d * 0.5;
            assert!(
                radial <= stage_r + 1e-6,
                "N={n} engine {i} extends beyond stage radius ({radial} > {stage_r})"
            );
            for (j, b) in res.placements.iter().enumerate().skip(i + 1) {
                let dist = (a.x_m - b.x_m).hypot(a.y_m - b.y_m);
                assert!(
                    dist >= nozzle_d - 1e-6,
                    "N={n} engines {i} and {j} overlap: dist={dist} < {nozzle_d}"
                );
            }
        }
    }
}

#[test]
fn invariant_7_calibration_terms_toggle_changes_metrics() {
    let calibrated = rocket_sizer_core::commands::database_commands::validate_heritage_models_with_options(true)
        .expect("calibrated validation runs");
    let neutral = rocket_sizer_core::commands::database_commands::validate_heritage_models_with_options(false)
        .expect("neutral baseline validation runs");
    assert!(calibrated.calibration_applied);
    assert!(!neutral.calibration_applied);
    assert_eq!(calibrated.entries.len(), neutral.entries.len());
    assert!(neutral.structural_mape_pct.is_finite() && neutral.cost_mape_pct.is_finite());
    assert!(
        (calibrated.in_sample_cost_mape_pct - neutral.in_sample_cost_mape_pct).abs() > 1.0,
        "calibration toggle must alter in-sample cost MAPE (cal={}, neutral={})",
        calibrated.in_sample_cost_mape_pct,
        neutral.in_sample_cost_mape_pct
    );
    assert!(calibrated.entries.iter().any(|e| e.has_calibration_override));
    println!(
        "NEUTRAL_METRICS: struct_mape={:.2} struct_mdape={:.2} cost_mape={:.2} cost_mdape={:.2} ddte_mape={:.2} ddte_mdape={:.2} in_struct={:.2} in_cost={:.2} in_ddte={:.2}",
        neutral.structural_mape_pct,
        neutral.structural_mdape_pct,
        neutral.cost_mape_pct,
        neutral.cost_mdape_pct,
        neutral.ddte_mape_pct,
        neutral.ddte_mdape_pct,
        neutral.in_sample_structural_mape_pct,
        neutral.in_sample_cost_mape_pct,
        neutral.in_sample_ddte_mape_pct
    );
}

#[test]
fn invariant_8_combinatorial_2_vs_2_5_stage_benchmark() {
    let base_cfg = falcon9_config(10_000.0);
    let make_req = |include_boosters: bool| SizingRequest {
        base_config: base_cfg.clone(),
        strategy: OptimizationStrategy::BalancedTrade,
        glow_weight: 0.5,
        cost_weight: 0.5,
        dry_mass_weight: 0.0,
        allow_same_engine_stages: false,
        enforce_same_engine_stages: Vec::new(),
        enforce_same_fuel_stages: Vec::new(),
        include_boosters,
        dv_grid_steps: 5,
        max_results: 15,
    };
    let s2 = run_combinatorial_sizing(make_req(false)).expect("2-stage sizing runs");
    let s25 = run_combinatorial_sizing(make_req(true)).expect("2.5-stage sizing runs");
    println!(
        "BENCHMARK_OPT: 2s_ms={:.2} eval={} feas={} | 2.5s_ms={:.2} eval={} feas={} rej={:?}",
        s2.solver_elapsed_ms,
        s2.evaluated_count,
        s2.feasible_count,
        s25.solver_elapsed_ms,
        s25.evaluated_count,
        s25.feasible_count,
        s25.rejection_summary
    );
    assert!(s2.feasible_count > 0);
    assert!(s25.feasible_count > 0);
}
