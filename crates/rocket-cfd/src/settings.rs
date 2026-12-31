use std::collections::BTreeMap;

use rocket_aero::solver_selection::DEFAULT_MACH_CEILING;
use serde::{Deserialize, Serialize};

pub const OPENFOAM_TARGET: &str = "ESI OpenFOAM v2412 (openfoam.com)";
pub const DIALECT_ESI: &str = "esi";
pub const DIALECT_FOUNDATION: &str = "foundation";
pub const OPENFOAM_DIALECTS: [&str; 2] = [DIALECT_ESI, DIALECT_FOUNDATION];
pub const TURBULENCE_MODELS: [&str; 2] = ["kOmegaSST", "SpalartAllmaras"];
pub const VERIFIED_SOLVERS: [&str; 4] = [
    "simpleFoam",
    "rhoSimpleFoam",
    "rhoPimpleFoam",
    "rhoCentralFoam",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dialect {
    Esi,
    Foundation,
}

impl Dialect {
    /// Parse dialect name ('esi' or 'foundation') with validation.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "esi" => Ok(Self::Esi),
            "foundation" => Ok(Self::Foundation),
            other => Err(format!(
                "Unknown OpenFOAM dialect '{other}'; choose 'esi' or 'foundation'."
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Esi => DIALECT_ESI,
            Self::Foundation => DIALECT_FOUNDATION,
        }
    }
}

/// Map ESI solver name to OpenFOAM Foundation v12 foamRun module.
pub fn foundation_solver_module(application: &str) -> &'static str {
    match application {
        "simpleFoam" => "incompressibleFluid",
        "rhoCentralFoam" => "shockFluid",
        _ => "fluid",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroundPlane {
    pub axis: String,
    pub side: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymmetryPlane {
    pub axis: String,
    pub offset: f64,
}

/// Validate symmetry & ground plane definitions do not conflict on axes.
pub fn validate_domain_planes(
    ground_plane: Option<&GroundPlane>,
    symmetry_planes: &[SymmetryPlane],
) -> Result<(), String> {
    if symmetry_planes.len() > 2 {
        return Err("At most 2 symmetry planes are supported.".to_string());
    }
    if symmetry_planes.len() == 2 && symmetry_planes[0].axis == symmetry_planes[1].axis {
        return Err("Symmetry planes must use different axes.".to_string());
    }
    for plane in symmetry_planes {
        if !matches!(plane.axis.as_str(), "x" | "y" | "z") {
            return Err(format!("Unknown axis '{}'; expected x, y, or z.", plane.axis));
        }
    }
    if let Some(gp) = ground_plane {
        if !matches!(gp.axis.as_str(), "x" | "y" | "z") {
            return Err(format!("Unknown ground plane axis '{}'.", gp.axis));
        }
        if !matches!(gp.side.as_str(), "min" | "max") {
            return Err(format!("Unknown ground plane side '{}'.", gp.side));
        }
        if symmetry_planes.iter().any(|p| p.axis == gp.axis) {
            return Err("Ground plane and symmetry plane cannot share an axis.".to_string());
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshSettings {
    pub upstream_lengths: f64,
    pub downstream_lengths: f64,
    pub side_lengths: f64,
    pub top_lengths: f64,
    pub background_cell_count: usize,
    pub surface_refinement_min: usize,
    pub surface_refinement_max: usize,
    pub n_boundary_layers: usize,
    pub boundary_layer_expansion_ratio: f64,
    pub final_layer_thickness_ratio: f64,
    pub use_target_y_plus: bool,
    pub target_y_plus: f64,
    pub feature_refinement_levels: BTreeMap<String, (usize, usize)>,
    pub max_non_orthogonality: f64,
    pub max_skewness: f64,
    pub max_aspect_ratio: f64,
    pub require_mesh_quality_pass: bool,
}

impl Default for MeshSettings {
    fn default() -> Self {
        Self {
            upstream_lengths: 5.0,
            downstream_lengths: 10.0,
            side_lengths: 5.0,
            top_lengths: 5.0,
            background_cell_count: 4,
            surface_refinement_min: 2,
            surface_refinement_max: 4,
            n_boundary_layers: 5,
            boundary_layer_expansion_ratio: 1.2,
            final_layer_thickness_ratio: 0.3,
            use_target_y_plus: true,
            target_y_plus: 1.0,
            feature_refinement_levels: BTreeMap::new(),
            max_non_orthogonality: 65.0,
            max_skewness: 4.0,
            max_aspect_ratio: 1000.0,
            require_mesh_quality_pass: true,
        }
    }
}

/// Return named mesh-density preset (Coarse, Medium, Fine).
pub fn mesh_settings_for_preset(preset: &str) -> Result<MeshSettings, String> {
    match preset.trim().to_ascii_lowercase().as_str() {
        "coarse" => Ok(MeshSettings {
            background_cell_count: 3,
            surface_refinement_min: 1,
            surface_refinement_max: 2,
            n_boundary_layers: 3,
            target_y_plus: 30.0,
            ..MeshSettings::default()
        }),
        "medium" | "" => Ok(MeshSettings::default()),
        "fine" => Ok(MeshSettings {
            background_cell_count: 6,
            surface_refinement_min: 3,
            surface_refinement_max: 6,
            n_boundary_layers: 8,
            target_y_plus: 0.5,
            ..MeshSettings::default()
        }),
        other => Err(format!(
            "Unknown mesh preset '{other}'; choose Coarse, Medium, or Fine."
        )),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolverSettings {
    pub turbulence_model: String,
    pub turbulence_intensity: f64,
    pub max_iterations: usize,
    pub convergence_residual: f64,
    pub n_processors: usize,
    pub mach_ceiling: f64,
    pub flow_through_times: f64,
    pub dialect: Dialect,
}

impl Default for SolverSettings {
    fn default() -> Self {
        Self {
            turbulence_model: "kOmegaSST".to_string(),
            turbulence_intensity: 0.05,
            max_iterations: 1000,
            convergence_residual: 1e-4,
            n_processors: 1,
            mach_ceiling: DEFAULT_MACH_CEILING,
            flow_through_times: 5.0,
            dialect: Dialect::Esi,
        }
    }
}
