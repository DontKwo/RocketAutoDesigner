use std::collections::BTreeMap;
use std::io::{Cursor, Write};

use rocket_aero::importers::stl_binary_bytes;
use rocket_aero::mesh::PanelMesh;
use rocket_aero::solver_selection::{select_solver, REGIME_INCOMPRESSIBLE, REGIME_SUPERSONIC};
use rocket_physics::{calc_mach_number, calc_sutherland_viscosity_pa_s, GAMMA_AIR};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::settings::{Dialect, MeshSettings, SolverSettings};
use crate::templates::{
    block_mesh_dict, calc_background_cell_counts, calc_domain_bounds, calc_location_in_mesh,
    control_dict, snappy_hex_mesh_dict, surface_feature_extract_dict, surface_features_dict,
    ControlDictParams,
};
use crate::templates_fields::{
    alphat_field, decompose_par_dict, fv_schemes_compressible, fv_schemes_incompressible,
    fv_schemes_rho_central, fv_solution_compressible, fv_solution_incompressible,
    fv_solution_rho_central, p_field, p_field_compressible, scalar_turb_field, t_field,
    thermophysical_properties, transport_properties, turbulence_properties, u_field,
};

pub struct ExportBundleOutput {
    pub solver: String,
    pub regime: String,
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Generate a complete runnable OpenFOAM case file tree in memory (shared by WASM and Native).
pub fn build_export_bundle_files(
    panel: &PanelMesh,
    velocity_mps: f64,
    alpha_deg: f64,
    density_kg_m3: f64,
    pressure_pa: f64,
    temperature_k: f64,
    mesh: &MeshSettings,
    solver: &SolverSettings,
) -> Result<ExportBundleOutput, String> {
    let bounds = panel.bounds();
    let ref_len = (bounds[1] - bounds[0]).max(1e-6);
    let mach = calc_mach_number(velocity_mps, temperature_k, GAMMA_AIR);
    let selection = select_solver(mach, solver.mach_ceiling)?;
    let dialect = solver.dialect;
    let domain = calc_domain_bounds(bounds, mesh, None, &[], mach)?;
    let cell_counts = calc_background_cell_counts(domain, bounds, mesh);
    let location = calc_location_in_mesh(domain, bounds, mesh);

    let visc = calc_sutherland_viscosity_pa_s(temperature_k);
    let kin_visc = visc / density_kg_m3.max(1e-9);
    let first_layer = if mesh.use_target_y_plus {
        Some(rocket_physics::calc_first_layer_thickness_m(
            mesh.target_y_plus,
            velocity_mps,
            density_kg_m3,
            visc,
            ref_len,
        ))
    } else {
        None
    };

    let surf_dir = match dialect {
        Dialect::Foundation => "constant/geometry",
        Dialect::Esi => "constant/triSurface",
    };

    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    files.insert(format!("{surf_dir}/body.stl"), stl_binary_bytes(panel));
    files.insert(
        "system/blockMeshDict".to_string(),
        block_mesh_dict(domain, cell_counts, None, &[])?.into_bytes(),
    );
    match dialect {
        Dialect::Foundation => {
            files.insert(
                "system/surfaceFeaturesDict".to_string(),
                surface_features_dict().into_bytes(),
            );
        }
        Dialect::Esi => {
            files.insert(
                "system/surfaceFeatureExtractDict".to_string(),
                surface_feature_extract_dict().into_bytes(),
            );
        }
    }
    files.insert(
        "system/snappyHexMeshDict".to_string(),
        snappy_hex_mesh_dict(mesh, location, first_layer, bounds, dialect).into_bytes(),
    );

    let turb_file = match dialect {
        Dialect::Foundation => "constant/momentumTransport",
        Dialect::Esi => "constant/turbulenceProperties",
    };
    files.insert(
        turb_file.to_string(),
        turbulence_properties(&solver.turbulence_model, dialect).into_bytes(),
    );

    let alpha_rad = alpha_deg.to_radians();
    let vel_vec = [velocity_mps * alpha_rad.cos(), 0.0, velocity_mps * alpha_rad.sin()];
    let patches = ["body"];
    let (end_time, write_interval) = if selection.steady {
        let iters = solver.max_iterations.max(10) as f64;
        (iters, (iters / 5.0).floor().max(1.0))
    } else {
        let end_t = solver.flow_through_times * ref_len / velocity_mps.max(1e-6);
        (end_t, end_t / 10.0)
    };

    let cofr = Some([0.5 * (bounds[0] + bounds[1]), 0.0, 0.0]);
    if selection.regime == REGIME_INCOMPRESSIBLE {
        let prop_file = match dialect {
            Dialect::Foundation => "constant/physicalProperties",
            Dialect::Esi => "constant/transportProperties",
        };
        files.insert(
            prop_file.to_string(),
            transport_properties(kin_visc, dialect).into_bytes(),
        );
        files.insert(
            "system/controlDict".to_string(),
            control_dict(&ControlDictParams {
                application: &selection.application,
                end_time,
                write_interval,
                forces_patches: Some(&patches),
                rho_inf: Some(density_kg_m3),
                cofr,
                compressible: false,
                transient: false,
                dialect,
            })
            .into_bytes(),
        );
        files.insert(
            "system/fvSchemes".to_string(),
            fv_schemes_incompressible().into_bytes(),
        );
        files.insert(
            "system/fvSolution".to_string(),
            fv_solution_incompressible(solver.convergence_residual).into_bytes(),
        );
        files.insert("0/U".to_string(), u_field(vel_vec, &patches, &[]).into_bytes());
        files.insert("0/p".to_string(), p_field(&patches, &[]).into_bytes());
    } else {
        let prop_file = match dialect {
            Dialect::Foundation => "constant/physicalProperties",
            Dialect::Esi => "constant/thermophysicalProperties",
        };
        files.insert(
            prop_file.to_string(),
            thermophysical_properties(dialect).into_bytes(),
        );
        let supersonic = selection.regime == REGIME_SUPERSONIC;
        files.insert(
            "system/controlDict".to_string(),
            control_dict(&ControlDictParams {
                application: &selection.application,
                end_time,
                write_interval,
                forces_patches: Some(&patches),
                rho_inf: None,
                cofr,
                compressible: true,
                transient: !selection.steady,
                dialect,
            })
            .into_bytes(),
        );
        if supersonic {
            files.insert(
                "system/fvSchemes".to_string(),
                fv_schemes_rho_central().into_bytes(),
            );
            files.insert(
                "system/fvSolution".to_string(),
                fv_solution_rho_central(dialect).into_bytes(),
            );
        } else {
            files.insert(
                "system/fvSchemes".to_string(),
                fv_schemes_compressible(selection.steady).into_bytes(),
            );
            files.insert(
                "system/fvSolution".to_string(),
                fv_solution_compressible(solver.convergence_residual, selection.steady).into_bytes(),
            );
        }
        files.insert("0/U".to_string(), u_field(vel_vec, &patches, &[]).into_bytes());
        files.insert(
            "0/p".to_string(),
            p_field_compressible(pressure_pa, &patches, &[], supersonic).into_bytes(),
        );
        files.insert("0/T".to_string(), t_field(temperature_k, &patches, &[]).into_bytes());
        files.insert("0/alphat".to_string(), alphat_field(&patches, &[]).into_bytes());
    }

    if solver.n_processors > 1 {
        files.insert(
            "system/decomposeParDict".to_string(),
            decompose_par_dict(solver.n_processors).into_bytes(),
        );
    }

    let k0 = 1.5 * (solver.turbulence_intensity * velocity_mps).powi(2);
    let mix_len = (0.07 * ref_len).max(1e-6);
    let omega0 = k0.max(1e-12).sqrt() / (0.09_f64.powf(0.25) * mix_len);
    let nu_tilda0 = 3.0 * kin_visc;
    if solver.turbulence_model == "kOmegaSST" {
        files.insert(
            "0/k".to_string(),
            scalar_turb_field(
                "k",
                "[0 2 -2 0 0 0 0]",
                k0,
                "type kqRWallFunction;",
                &format!("value uniform {k0:.6e};"),
                &patches,
                &[],
            )
            .into_bytes(),
        );
        files.insert(
            "0/omega".to_string(),
            scalar_turb_field(
                "omega",
                "[0 0 -1 0 0 0 0]",
                omega0,
                "type omegaWallFunction;",
                &format!("value uniform {omega0:.6e};"),
                &patches,
                &[],
            )
            .into_bytes(),
        );
        files.insert(
            "0/nut".to_string(),
            scalar_turb_field(
                "nut",
                "[0 2 -1 0 0 0 0]",
                0.0,
                "type nutkWallFunction;",
                "value uniform 0;",
                &patches,
                &[],
            )
            .into_bytes(),
        );
    } else {
        files.insert(
            "0/nuTilda".to_string(),
            scalar_turb_field(
                "nuTilda",
                "[0 2 -1 0 0 0 0]",
                nu_tilda0,
                "type fixedValue;",
                "value uniform 0;",
                &patches,
                &[],
            )
            .into_bytes(),
        );
        files.insert(
            "0/nut".to_string(),
            scalar_turb_field(
                "nut",
                "[0 2 -1 0 0 0 0]",
                0.0,
                "type nutUSpaldingWallFunction;",
                "value uniform 0;",
                &patches,
                &[],
            )
            .into_bytes(),
        );
    }

    let run_script: String = match dialect {
        Dialect::Foundation => {
            "#!/usr/bin/env bash\nset -e\nblockMesh\nsurfaceFeatures\nsnappyHexMesh -overwrite\ncheckMesh\nfoamRun\n"
                .to_string()
        }
        Dialect::Esi => format!(
            "#!/usr/bin/env bash\nset -e\nblockMesh\nsurfaceFeatureExtract\nsnappyHexMesh -overwrite\ncheckMesh\n{}\n",
            selection.application
        ),
    };
    files.insert("Allrun".to_string(), run_script.into_bytes());

    Ok(ExportBundleOutput {
        solver: selection.application,
        regime: selection.regime,
        files,
    })
}

/// Package generated OpenFOAM case bundle into an in-memory ZIP buffer.
pub fn build_export_bundle_zip(bundle: &ExportBundleOutput, case_dir_name: &str) -> Result<Vec<u8>, String> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (rel, bytes) in &bundle.files {
            zip.start_file(format!("{case_dir_name}/{rel}"), opts)
                .map_err(|err| err.to_string())?;
            zip.write_all(bytes).map_err(|err| err.to_string())?;
        }
        zip.finish().map_err(|err| err.to_string())?;
    }
    Ok(cursor.into_inner())
}

/// Write generated OpenFOAM case files onto native disk folder.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_export_bundle_to_dir(
    bundle: &ExportBundleOutput,
    target_dir: &std::path::Path,
) -> Result<(), String> {
    for (rel, bytes) in &bundle.files {
        let dest = target_dir.join(rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        std::fs::write(&dest, bytes).map_err(|err| err.to_string())?;
    }
    Ok(())
}
