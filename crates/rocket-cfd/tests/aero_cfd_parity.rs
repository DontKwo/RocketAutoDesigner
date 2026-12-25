use rocket_aero::analytical::{
    evaluate_analytical_envelope, evaluate_flight_condition, FlowConditionArgs, GeometryParams,
};
use rocket_aero::mesh::serialize_panel_mesh_3d;
use rocket_aero::parametric::build_parametric_rocket;
use rocket_aero::reference_data::build_validation_benchmarks;
use rocket_aero::sizing_bridge::geometry_params_from_sized_vehicle;
use rocket_aero::solver_selection::{select_solver, DEFAULT_MACH_CEILING};
use rocket_catalog::models::mission::{
    ConstraintEnvelope, CryoStateMode, FairingProfile, MissionPreset, OrbitTarget,
    PressurizationMode, RecoveryMode, StagingArchitectureMode, TankMaterialPreset,
};
use rocket_catalog::{StageConfig, VehicleConfiguration};
use rocket_cfd::case_builder::{build_export_bundle_files, build_export_bundle_zip};
use rocket_cfd::samples::build_sample_result;
use rocket_cfd::settings::{mesh_settings_for_preset, Dialect, SolverSettings};
use rocket_cfd::tacc::{generate_slurm_script, TaccSettings};
use rocket_physics::{
    calc_speed_of_sound_mps, calc_sutherland_viscosity_pa_s, calc_us_standard_atmosphere, GAMMA_AIR,
};
use rocket_sizing::api::evaluate_manual_architecture;
use serde_json::Value;

const GOLDEN_JSON: &str = include_str!("fixtures/aero_cfd_golden.json");

fn golden() -> Value {
    serde_json::from_str(GOLDEN_JSON).expect("golden json parses")
}

fn assert_close(actual: f64, expected: f64, rel_tol: f64, label: &str) {
    let abs_tol = rel_tol * expected.abs().max(1e-6) + 1e-6;
    assert!(
        (actual - expected).abs() <= abs_tol,
        "{label} mismatch: got {actual}, expected {expected}"
    );
}

#[test]
fn parity_01_atmosphere_and_gas_match_python() {
    let doc = golden();
    let atmo_list = doc["atmosphere"].as_array().expect("atmo array");
    for item in atmo_list {
        let alt = item["altitude"].as_f64().expect("alt");
        let st = calc_us_standard_atmosphere(alt);
        assert_close(st.temperature_k, item["temperature"].as_f64().expect("t"), 1e-9, "T");
        assert_close(st.pressure_pa, item["pressure"].as_f64().expect("p"), 1e-6, "p");
        assert_close(st.density_kg_m3, item["density"].as_f64().expect("rho"), 1e-6, "rho");
        assert_eq!(st.approximate, item["approximate"].as_bool().expect("approx"));
    }

    for gas_row in doc["gas"].as_array().expect("gas array") {
        let temp_k = gas_row["T"].as_f64().expect("T");
        assert_close(
            calc_speed_of_sound_mps(temp_k, GAMMA_AIR),
            gas_row["a"].as_f64().expect("a"),
            1e-9,
            "speed_of_sound",
        );
        assert_close(
            calc_sutherland_viscosity_pa_s(temp_k),
            gas_row["mu"].as_f64().expect("mu"),
            1e-9,
            "sutherland_viscosity",
        );
    }
}

#[test]
fn parity_02_solver_selection_and_flight_conditions() {
    let doc = golden();
    for item in doc["solvers"].as_array().expect("solvers") {
        let mach = item["mach"].as_f64().expect("mach");
        let sel = select_solver(mach, DEFAULT_MACH_CEILING).expect("select_solver");
        assert_eq!(sel.application, item["application"].as_str().expect("app"));
        assert_eq!(sel.regime, item["regime"].as_str().expect("regime"));
        assert_eq!(sel.compressible, item["compressible"].as_bool().expect("comp"));
        assert_eq!(sel.steady, item["steady"].as_bool().expect("steady"));
    }

    let geom = GeometryParams::default();
    for (vel_key, val) in doc["conditions"].as_object().expect("conditions") {
        let vel: f64 = vel_key.parse().expect("vel");
        let got = evaluate_flight_condition(&geom, 1500.0, vel, 2.5, 0.0, 1.0).expect("condition");
        let exp = &val["condition"];
        assert_close(got.condition.mach, exp["mach"].as_f64().expect("mach"), 1e-4, "cond mach");
        assert_eq!(got.condition.solver, exp["solver"].as_str().expect("solver"));
        assert_close(
            got.condition.dynamic_pressure_pa,
            exp["dynamicPressurePa"].as_f64().expect("q"),
            1e-3,
            "q_dyn",
        );
        assert_close(
            got.condition.first_layer_meters,
            exp["firstLayerMeters"].as_f64().expect("y+"),
            1e-2,
            "y_plus_first_layer",
        );
    }
}

#[test]
fn parity_03_analytical_barrowman_datcom_all_noses() {
    let doc = golden();
    let atmo = calc_us_standard_atmosphere(1500.0);
    for (shape, exp) in doc["analytical_noses"].as_object().expect("noses") {
        let geom = GeometryParams {
            nosecone_shape: shape.clone(),
            ..GeometryParams::default()
        };
        let got = evaluate_analytical_envelope(
            &geom,
            &FlowConditionArgs {
                altitude_m: 1500.0,
                velocity_mps: Some(420.0),
                mach: None,
                alpha_deg: 2.5,
                beta_deg: 0.0,
                density: Some(atmo.density_kg_m3),
                temperature: Some(atmo.temperature_k),
            },
        );
        assert_close(got.cd, exp["cd"].as_f64().expect("cd"), 1e-4, &format!("{shape} Cd"));
        assert_close(got.cl, exp["cl"].as_f64().expect("cl"), 1e-4, &format!("{shape} Cl"));
        assert_close(
            got.xcp_meters,
            exp["xcpMeters"].as_f64().expect("xcp"),
            1e-4,
            &format!("{shape} Xcp"),
        );
        assert_close(
            got.cn_alpha_per_rad,
            exp["cnAlphaPerRad"].as_f64().expect("cna"),
            1e-4,
            &format!("{shape} CN_alpha"),
        );
    }
}

#[test]
fn parity_04_parametric_mesh_and_samples_match_python() {
    let doc = golden();
    for (shape, exp) in doc["geometry_mesh_stats"].as_object().expect("mesh stats") {
        let geom = GeometryParams {
            nosecone_shape: shape.clone(),
            ..GeometryParams::default()
        };
        let panel = build_parametric_rocket(&geom).expect("parametric");
        assert_eq!(
            panel.panel_count() as u64,
            exp["panelCount"].as_u64().expect("panelCount"),
            "{shape} panelCount mismatch"
        );
        let mesh3d = serialize_panel_mesh_3d(&panel, 12_000);
        assert_eq!(mesh3d.face_count as u64, exp["faceCount"].as_u64().expect("faceCount"));
        assert_eq!(mesh3d.vertex_count as u64, exp["vertexCount"].as_u64().expect("vertexCount"));
        let exp_bounds = exp["bounds"].as_array().expect("bounds");
        for (idx, exp_b) in exp_bounds.iter().enumerate() {
            assert_close(mesh3d.bounds[idx], exp_b.as_f64().expect("bound"), 1e-5, "bound");
        }
    }

    let panel = build_parametric_rocket(&GeometryParams::default()).expect("default mesh");
    let samples = doc["samples"].as_object().expect("samples");
    for (sid, exp_sample) in samples {
        let got = build_sample_result(sid, &panel, &GeometryParams::default()).expect("sample");
        let exp_row = &exp_sample["rows"][0];
        assert_eq!(got.case_summary.solver, exp_row["Solver"].as_str().expect("Solver"));
        let exp_mach: f64 = exp_row["Mach"].as_str().expect("Mach").parse().expect("f64");
        let exp_cd: f64 = exp_row["Cd"].as_str().expect("Cd").parse().expect("f64");
        let exp_cl: f64 = exp_row["Cl"].as_str().expect("Cl").parse().expect("f64");
        assert_close(got.case_summary.mach, exp_mach, 1e-2, sid);
        assert_close(got.case_summary.coefficients.cd, exp_cd, 1e-2, sid);
        assert_close(got.case_summary.coefficients.cl, exp_cl, 1e-2, sid);
    }
}

#[test]
fn parity_05_validation_tacc_openfoam_export_and_sizer_bridge() {
    let doc = golden();
    let validation = build_validation_benchmarks(1.8, 1.5e6);
    assert_eq!(validation.rows.len(), doc["validation"]["rows"].as_array().expect("rows").len());
    for (got_row, exp_row) in validation.rows.iter().zip(doc["validation"]["rows"].as_array().expect("rows")) {
        assert_eq!(got_row.benchmark, exp_row["benchmark"].as_str().expect("bench"));
        assert_eq!(got_row.metric, exp_row["metric"].as_str().expect("metric"));
    }

    let tacc_script = generate_slurm_script(
        "rocket_cfd_case",
        "/scratch/rocket_autodesigner/rocket_cfd_case",
        "rhoCentralFoam",
        &TaccSettings {
            host: "ls6.tacc.utexas.edu".to_string(),
            allocation: "TG-AST0001".to_string(),
            nodes: 2,
            tasks_per_node: 128,
            ..TaccSettings::default()
        },
    )
    .expect("tacc");
    assert!(tacc_script.contains("#SBATCH -N 2"));
    assert!(tacc_script.contains("ibrun -n 256 rhoCentralFoam -parallel"));

    let panel = build_parametric_rocket(&GeometryParams::default()).expect("default");
    let atmo = calc_us_standard_atmosphere(1500.0);
    let mesh = mesh_settings_for_preset("Coarse").expect("coarse");
    for dialect in [Dialect::Esi, Dialect::Foundation] {
        for (vel, expected_app) in [
            (85.0, "simpleFoam"),
            (200.0, "rhoSimpleFoam"),
            (320.0, "rhoPimpleFoam"),
            (420.0, "rhoCentralFoam"),
        ] {
            let bundle = build_export_bundle_files(
                &panel,
                vel,
                2.5,
                atmo.density_kg_m3,
                atmo.pressure_pa,
                atmo.temperature_k,
                &mesh,
                &SolverSettings {
                    dialect,
                    ..SolverSettings::default()
                },
            )
            .expect("export bundle");
            assert_eq!(bundle.solver, expected_app);
            assert!(bundle.files.contains_key("system/blockMeshDict"));
            assert!(bundle.files.contains_key("system/snappyHexMeshDict"));
            assert!(bundle.files.contains_key("system/controlDict"));
            assert!(bundle.files.contains_key("0/U"));
            assert!(bundle.files.contains_key("0/p"));
            let zip = build_export_bundle_zip(&bundle, "case").expect("zip");
            assert!(zip.len() > 200);
        }
    }

    let cfg = VehicleConfiguration {
        name: "Parity Test Launcher".to_string(),
        payload_mass_kg: 15_500.0,
        payload_diameter_m: 4.5,
        payload_length_m: 11.0,
        orbit: OrbitTarget {
            preset: MissionPreset::Leo285,
            ..OrbitTarget::default()
        },
        required_delta_v_m_s: Some(9_250.0),
        core_diameter_m: 3.7,
        stage_count: 2,
        booster_engine_id: None,
        booster_count: 0,
        stages: vec![
            StageConfig {
                stage_number: 1,
                engine_id: "merlin_1d".to_string(),
                engine_count: 9,
                structural_mass_fraction_override: None,
                tank_material: TankMaterialPreset::AlLi2195,
                pressurization: PressurizationMode::HeliumCopv,
                common_bulkhead: false,
                delta_v_split_frac: 0.42,
                recovery_mode: RecoveryMode::DownrangeLandingAsds,
            },
            StageConfig {
                stage_number: 2,
                engine_id: "merlin_1d_vac".to_string(),
                engine_count: 1,
                structural_mass_fraction_override: None,
                tank_material: TankMaterialPreset::AlLi2195,
                pressurization: PressurizationMode::HeliumCopv,
                common_bulkhead: false,
                delta_v_split_frac: 0.58,
                recovery_mode: RecoveryMode::Expendable,
            },
        ],
        staging_mode: StagingArchitectureMode::ColdPneumaticUllage,
        cryo_state: CryoStateMode::SubcooledDensified,
        fairing_profile: FairingProfile::VonKarman,
        fairing_reusable: true,
        mass_margin_frac: 0.02,
        max_q_throttle_frac: 0.85,
        max_q_bucket_duration_s: 14.0,
        g_limit: 4.5,
        expected_reuses: 10,
        production_quantity: 20,
        constraints: ConstraintEnvelope::default(),
        custom_engines: Vec::new(),
        booster_recovery_mode: RecoveryMode::Expendable,
        recovery_optimizer_enabled: true,
        advanced_defaults: Default::default(),
    };
    let sized = evaluate_manual_architecture(cfg.clone()).expect("default sizer");
    let bridged = geometry_params_from_sized_vehicle(&cfg, &sized);
    assert!(bridged.diameter >= 1.0);
    assert!(bridged.body_length > bridged.nosecone_length);
}
