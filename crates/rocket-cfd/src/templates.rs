use crate::settings::{
    foundation_solver_module, validate_domain_planes, Dialect, GroundPlane, MeshSettings,
    SymmetryPlane,
};

pub fn foam_header(foam_class: &str, obj: &str) -> String {
    format!(
        "FoamFile\n\
        {{\n\
        \x20   version     2.0;\n\
        \x20   format      ascii;\n\
        \x20   class       {foam_class};\n\
        \x20   object      {obj};\n\
        }}\n"
    )
}

pub fn vec3_str(v: [f64; 3]) -> String {
    format!("({:.9} {:.9} {:.9})", v[0], v[1], v[2])
}

/// Compute OpenFOAM far-field bounding box around the body.
pub fn calc_domain_bounds(
    body_bounds: [f64; 6],
    mesh_settings: &MeshSettings,
    ground_plane: Option<&GroundPlane>,
    symmetry_planes: &[SymmetryPlane],
    mach: f64,
) -> Result<[f64; 6], String> {
    validate_domain_planes(ground_plane, symmetry_planes)?;
    let length = (body_bounds[1] - body_bounds[0]).max(1e-9);
    let mach_scale = 1.0 + (mach - 1.2).max(0.0) * 0.75;
    let downstream = mesh_settings.downstream_lengths * mach_scale * length;

    let mut out = [
        body_bounds[0] - mesh_settings.upstream_lengths * length,
        body_bounds[1] + downstream,
        body_bounds[2] - mesh_settings.side_lengths * length,
        body_bounds[3] + mesh_settings.side_lengths * length,
        body_bounds[4] - mesh_settings.top_lengths * length,
        body_bounds[5] + mesh_settings.top_lengths * length,
    ];
    if let Some(gp) = ground_plane {
        let axis_idx = match gp.axis.as_str() {
            "x" => 0,
            "y" => 2,
            _ => 4,
        };
        if gp.side == "min" {
            out[axis_idx] = body_bounds[axis_idx];
        } else {
            out[axis_idx + 1] = body_bounds[axis_idx + 1];
        }
    }
    for sp in symmetry_planes {
        let axis_idx = match sp.axis.as_str() {
            "x" => 0,
            "y" => 2,
            _ => 4,
        };
        out[axis_idx] = sp.offset;
    }
    Ok(out)
}

/// Compute background Cartesian blockMesh cell counts matching target cell density.
pub fn calc_background_cell_counts(
    domain: [f64; 6],
    body_bounds: [f64; 6],
    mesh_settings: &MeshSettings,
) -> [usize; 3] {
    let body_len = (body_bounds[1] - body_bounds[0]).max(1e-9);
    let cell_size = body_len / (mesh_settings.background_cell_count.max(1) as f64);
    [
        (((domain[1] - domain[0]) / cell_size).round() as usize).max(1),
        (((domain[3] - domain[2]) / cell_size).round() as usize).max(1),
        (((domain[5] - domain[4]) / cell_size).round() as usize).max(1),
    ]
}

fn clamped_midpoint(body_lo: f64, body_hi: f64, dom_lo: f64, dom_hi: f64) -> f64 {
    let mid = 0.5 * (body_lo + body_hi);
    let margin = 0.01 * (dom_hi - dom_lo).max(1e-9);
    mid.clamp(dom_lo + margin, dom_hi - margin)
}

/// Compute exterior seed point inside far-field domain for snappyHexMesh.
pub fn calc_location_in_mesh(
    domain: [f64; 6],
    body_bounds: [f64; 6],
    mesh_settings: &MeshSettings,
) -> [f64; 3] {
    let body_len = (body_bounds[1] - body_bounds[0]).max(1e-9);
    let upstream = mesh_settings.upstream_lengths * body_len;
    [
        domain[0] + 0.5 * upstream,
        clamped_midpoint(body_bounds[2], body_bounds[3], domain[2], domain[3]),
        clamped_midpoint(body_bounds[4], body_bounds[5], domain[4], domain[5]),
    ]
}

/// Build system/blockMeshDict text.
pub fn block_mesh_dict(
    domain: [f64; 6],
    cells: [usize; 3],
    ground_plane: Option<&GroundPlane>,
    symmetry_planes: &[SymmetryPlane],
) -> Result<String, String> {
    validate_domain_planes(ground_plane, symmetry_planes)?;
    let verts = [
        [domain[0], domain[2], domain[4]],
        [domain[1], domain[2], domain[4]],
        [domain[1], domain[3], domain[4]],
        [domain[0], domain[3], domain[4]],
        [domain[0], domain[2], domain[5]],
        [domain[1], domain[2], domain[5]],
        [domain[1], domain[3], domain[5]],
        [domain[0], domain[3], domain[5]],
    ];
    let verts_str: Vec<String> = verts
        .iter()
        .map(|v| format!("    ({:.9} {:.9} {:.9})", v[0], v[1], v[2]))
        .collect();

    let face_defs = [
        ("xmin", "(0 4 7 3)"),
        ("xmax", "(2 6 5 1)"),
        ("ymin", "(1 5 4 0)"),
        ("ymax", "(3 7 6 2)"),
        ("zmin", "(0 3 2 1)"),
        ("zmax", "(4 5 6 7)"),
    ];

    let mut overrides: std::collections::BTreeMap<String, (&str, &str)> = std::collections::BTreeMap::new();
    if let Some(gp) = ground_plane {
        overrides.insert(format!("{}{}", gp.axis, gp.side), ("ground", "wall"));
    }
    for sp in symmetry_planes {
        let pname = match sp.axis.as_str() {
            "x" => "symmetry_x",
            "y" => "symmetry_y",
            _ => "symmetry_z",
        };
        overrides.insert(format!("{}min", sp.axis), (pname, "symmetryPlane"));
    }

    let mut boundary_blocks = Vec::new();
    for (fkey, &(name, ptype)) in &overrides {
        if let Some((_, quad)) = face_defs.iter().find(|(k, _)| k == fkey) {
            boundary_blocks.push(format!(
                "    {name}\n    {{\n        type {ptype};\n        faces\n        (\n            {quad}\n        );\n    }}"
            ));
        }
    }
    let far_faces: Vec<&str> = face_defs
        .iter()
        .filter(|(k, _)| !overrides.contains_key(*k))
        .map(|(_, q)| *q)
        .collect();
    boundary_blocks.push(format!(
        "    farField\n    {{\n        type patch;\n        faces\n        (\n            {}\n        );\n    }}",
        far_faces.join("\n            ")
    ));

    Ok(format!(
        "{}\nscale 1;\n\nvertices\n(\n{}\n);\n\nblocks\n(\n    hex (0 1 2 3 4 5 6 7) ({} {} {}) simpleGrading (1 1 1)\n);\n\nedges\n(\n);\n\nboundary\n(\n{}\n);\n\nmergePatchPairs\n(\n);\n",
        foam_header("dictionary", "blockMeshDict"),
        verts_str.join("\n"),
        cells[0],
        cells[1],
        cells[2],
        boundary_blocks.join("\n"),
    ))
}

pub fn surface_feature_extract_dict() -> String {
    format!(
        "{}\nbody.stl\n{{\n    extractionMethod    extractFromSurface;\n    includedAngle       150;\n    subsetFeatures\n    {{\n        nonManifoldEdges    no;\n        openEdges           yes;\n    }}\n    writeObj            no;\n}}\n",
        foam_header("dictionary", "surfaceFeatureExtractDict")
    )
}

pub fn surface_features_dict() -> String {
    format!(
        "{}\nsurfaces (\"body.stl\");\nincludedAngle       150;\nsubsetFeatures\n{{\n    nonManifoldEdges    no;\n    openEdges           yes;\n}}\nwriteObj            no;\n",
        foam_header("dictionary", "surfaceFeaturesDict")
    )
}

/// Build system/snappyHexMeshDict text for ESI or Foundation dialects.
pub fn snappy_hex_mesh_dict(
    mesh: &MeshSettings,
    location: [f64; 3],
    first_layer_thickness: Option<f64>,
    body_bounds: [f64; 6],
    dialect: Dialect,
) -> String {
    let surf_geom = match dialect {
        Dialect::Foundation => "    body\n    {\n        type triSurfaceMesh;\n        file \"body.stl\";\n    }",
        Dialect::Esi => "    body.stl\n    {\n        type triSurfaceMesh;\n        name body;\n        file \"body.stl\";\n    }",
    };

    let len = (body_bounds[1] - body_bounds[0]).max(1e-6);
    let span = (body_bounds[3] - body_bounds[2]).max(body_bounds[5] - body_bounds[4]).max(1e-6);
    let pad = (0.25 * len).min((0.5 * span).max(0.15));
    let bg_cell = len / (mesh.background_cell_count.max(1) as f64);
    let target_cell = (span / 10.0).clamp(0.015, 0.03);
    let needed = (bg_cell / target_cell).max(1.0).log2().ceil() as usize;
    let box_level = mesh.surface_refinement_max.max(needed.min(5));

    let layers_block = match first_layer_thickness {
        Some(flt) => format!(
            "relativeSizes false;\n\n    layers\n    {{\n        body\n        {{\n            nSurfaceLayers {};\n        }}\n    }}\n\n    firstLayerThickness     {flt:.6};\n    expansionRatio          {};",
            mesh.n_boundary_layers, mesh.boundary_layer_expansion_ratio
        ),
        None => format!(
            "relativeSizes true;\n\n    layers\n    {{\n        body\n        {{\n            nSurfaceLayers {};\n        }}\n    }}\n\n    expansionRatio          {};\n    finalLayerThickness     {};",
            mesh.n_boundary_layers, mesh.boundary_layer_expansion_ratio, mesh.final_layer_thickness_ratio
        ),
    };

    format!(
        "{}\ncastellatedMesh true;\nsnap            true;\naddLayers       true;\n\n\
        geometry\n{{\n{surf_geom}\n    body_box\n    {{\n        type searchableBox;\n        min ({:.9} {:.9} {:.9});\n        max ({:.9} {:.9} {:.9});\n    }}\n}}\n\n\
        castellatedMeshControls\n{{\n    maxLocalCells           1000000;\n    maxGlobalCells          4000000;\n    minRefinementCells      10;\n    maxLoadUnbalance        0.10;\n    nCellsBetweenLevels     3;\n\n    features\n    (\n        {{ file \"body.eMesh\"; level {}; }}\n    );\n\n    refinementSurfaces\n    {{\n        body\n        {{\n            level ({} {});\n        }}\n    }}\n\n    resolveFeatureAngle     30;\n    refinementRegions\n    {{\n        body_box\n        {{\n            mode    inside;\n            levels  ((1E15 {box_level}));\n        }}\n    }}\n\n    locationInMesh ({:.9} {:.9} {:.9});\n    allowFreeStandingZoneFaces true;\n}}\n\n\
        snapControls\n{{\n    nSmoothPatch        3;\n    tolerance           2.0;\n    nSolveIter          30;\n    nRelaxIter          5;\n    nFeatureSnapIter    10;\n    implicitFeatureSnap false;\n    explicitFeatureSnap true;\n    multiRegionFeatureSnap false;\n}}\n\n\
        addLayersControls\n{{\n    {layers_block}\n    minThickness            0.1;\n    nGrow                   0;\n    featureAngle            60;\n    nRelaxIter              5;\n    nSmoothSurfaceNormals   1;\n    nSmoothNormals          3;\n    nSmoothThickness        10;\n    maxFaceThicknessRatio   0.5;\n    maxThicknessToMedialRatio 0.3;\n    minMedialAxisAngle      90;\n    nBufferCellsNoExtrude   0;\n    nLayerIter              50;\n}}\n\n\
        meshQualityControls\n{{\n    maxNonOrtho             {};\n    maxBoundarySkewness     20;\n    maxInternalSkewness     {};\n    maxConcave              80;\n    minVol                  1e-13;\n    minTetQuality           1e-9;\n    minArea                 -1;\n    minTwist                0.02;\n    minDeterminant          0.001;\n    minFaceWeight           0.05;\n    minVolRatio             0.01;\n    minTriangleTwist        -1;\n    nSmoothScale            4;\n    errorReduction          0.75;\n}}\n\nmergeTolerance 1e-6;\n",
        foam_header("dictionary", "snappyHexMeshDict"),
        body_bounds[0] - pad,
        body_bounds[2] - pad,
        body_bounds[4] - pad,
        body_bounds[1] + pad,
        body_bounds[3] + pad,
        body_bounds[5] + pad,
        mesh.surface_refinement_max,
        mesh.surface_refinement_min,
        mesh.surface_refinement_max,
        location[0],
        location[1],
        location[2],
        mesh.max_non_orthogonality,
        mesh.max_skewness,
    )
}

pub struct ControlDictParams<'a> {
    pub application: &'a str,
    pub end_time: f64,
    pub write_interval: f64,
    pub forces_patches: Option<&'a [&'a str]>,
    pub rho_inf: Option<f64>,
    pub cofr: Option<[f64; 3]>,
    pub compressible: bool,
    pub transient: bool,
    pub dialect: Dialect,
}

/// Build system/controlDict text.
pub fn control_dict(cfg: &ControlDictParams<'_>) -> String {
    let functions = if let Some(patches) = cfg.forces_patches {
        let p_str = patches.join(" ");
        let rho_line = if cfg.compressible {
            "rho             rho;".to_string()
        } else {
            format!("rho             rhoInf;\n        rhoInf          {:.9};", cfg.rho_inf.unwrap_or(1.225))
        };
        let cofr_v = cfg.cofr.unwrap_or([0.0, 0.0, 0.0]);
        format!(
            "\nfunctions\n{{\n    forces1\n    {{\n        type            forces;\n        libs            (\"libforces.so\");\n        patches         ({p_str});\n        {rho_line}\n        CofR            {};\n        writeControl    timeStep;\n        writeInterval   1;\n    }}\n    wallShearStress1\n    {{\n        type            wallShearStress;\n        libs            (\"libfieldFunctionObjects.so\");\n        patches         (body);\n        executeControl  writeTime;\n        writeControl    writeTime;\n    }}\n    yPlus1\n    {{\n        type            yPlus;\n        libs            (\"libfieldFunctionObjects.so\");\n        executeControl  writeTime;\n        writeControl    writeTime;\n    }}\n    surfaceSample\n    {{\n        type            surfaces;\n        libs            (\"libsampling.so\");\n        writeControl    writeTime;\n        surfaceFormat   vtk;\n        interpolate     false;\n        interpolationScheme cellPoint;\n        fields          (p wallShearStress yPlus);\n        surfaces\n        (\n            body\n            {{\n                type        patch;\n                patches     (body);\n                triangulate false;\n            }}\n        );\n    }}\n}}\n",
            vec3_str(cofr_v)
        )
    } else {
        String::new()
    };

    let (write_ctrl, time_ctrl) = if cfg.transient {
        (
            "adjustableRunTime",
            "deltaT          1e-6;\nadjustTimeStep  yes;\nmaxCo           0.5;\nmaxDeltaT       1;",
        )
    } else {
        ("timeStep", "deltaT          1;")
    };

    let app_block = match cfg.dialect {
        Dialect::Foundation => format!(
            "application     foamRun;\nsolver          {};",
            foundation_solver_module(cfg.application)
        ),
        Dialect::Esi => format!("application     {};", cfg.application),
    };

    format!(
        "{}\n{app_block}\nstartFrom       startTime;\nstartTime       0;\nstopAt          endTime;\nendTime         {:.9};\n{time_ctrl}\nwriteControl    {write_ctrl};\nwriteInterval   {:.9};\npurgeWrite      2;\nwriteFormat     ascii;\nwritePrecision  7;\nwriteCompression off;\ntimeFormat      general;\ntimePrecision   6;\nrunTimeModifiable true;\n{functions}",
        foam_header("dictionary", "controlDict"),
        cfg.end_time,
        cfg.write_interval,
    )
}
