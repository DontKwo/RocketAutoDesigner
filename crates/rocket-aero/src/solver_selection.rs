use serde::{Deserialize, Serialize};

pub const DEFAULT_MACH_CEILING: f64 = 3.0;
pub const HARD_MACH_LIMIT: f64 = 8.0;

pub const REGIME_INCOMPRESSIBLE: &str = "incompressible";
pub const REGIME_SUBSONIC_COMPRESSIBLE: &str = "subsonic_compressible";
pub const REGIME_TRANSONIC: &str = "transonic";
pub const REGIME_SUPERSONIC: &str = "supersonic";

const INCOMPRESSIBLE_CEILING: f64 = 0.3;
const SUBSONIC_COMPRESSIBLE_CEILING: f64 = 0.8;
const TRANSONIC_CEILING: f64 = 1.2;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolverSelection {
    pub regime: String,
    pub application: String,
    pub compressible: bool,
    pub steady: bool,
    pub warnings: Vec<String>,
}

/// Classify Mach number into aerodynamic flow regime and verified OpenFOAM solver.
pub fn select_solver(mach: f64, mach_ceiling: f64) -> Result<SolverSelection, String> {
    if mach_ceiling > HARD_MACH_LIMIT {
        return Err(format!(
            "Mach ceiling {mach_ceiling} exceeds hard limit {HARD_MACH_LIMIT}; calorically perfect model breaks down above M={HARD_MACH_LIMIT}."
        ));
    }
    if mach < 0.0 || !mach.is_finite() {
        return Err(format!("Mach number must be non-negative and finite, got {mach}."));
    }
    if mach > mach_ceiling {
        return Err(format!(
            "Mach {mach} exceeds configured ceiling {mach_ceiling}."
        ));
    }
    if mach < INCOMPRESSIBLE_CEILING {
        return Ok(SolverSelection {
            regime: REGIME_INCOMPRESSIBLE.to_string(),
            application: "simpleFoam".to_string(),
            compressible: false,
            steady: true,
            warnings: Vec::new(),
        });
    }
    if mach < SUBSONIC_COMPRESSIBLE_CEILING {
        return Ok(SolverSelection {
            regime: REGIME_SUBSONIC_COMPRESSIBLE.to_string(),
            application: "rhoSimpleFoam".to_string(),
            compressible: true,
            steady: true,
            warnings: Vec::new(),
        });
    }
    if mach < TRANSONIC_CEILING {
        return Ok(SolverSelection {
            regime: REGIME_TRANSONIC.to_string(),
            application: "rhoPimpleFoam".to_string(),
            compressible: true,
            steady: false,
            warnings: vec![
                "Transonic flow (0.8 <= M < 1.2) has unsteady shock/boundary-layer interactions; running transient rhoPimpleFoam.".to_string(),
            ],
        });
    }
    Ok(SolverSelection {
        regime: REGIME_SUPERSONIC.to_string(),
        application: "rhoCentralFoam".to_string(),
        compressible: true,
        steady: false,
        warnings: vec![
            "Supersonic automation uses fixed upwind-biased schemes; verify mesh resolution around shocks.".to_string(),
        ],
    })
}

/// Provide concise physical assumptions description for the active Mach regime.
pub fn explain_physics_regime(mach: f64) -> String {
    if mach < INCOMPRESSIBLE_CEILING {
        "Incompressible steady RANS (simpleFoam): density variation below 5%, pressure-velocity SIMPLE coupling.".to_string()
    } else if mach < SUBSONIC_COMPRESSIBLE_CEILING {
        "Subsonic compressible RANS (rhoSimpleFoam): Prandtl-Glauert density compressibility effects active.".to_string()
    } else if mach < TRANSONIC_CEILING {
        "Transonic transient URANS (rhoPimpleFoam): mixed subsonic/supersonic shock wave drag rise.".to_string()
    } else {
        "Supersonic density-based solver (rhoCentralFoam): Kurganov-Tadmor oblique shock and expansion capture.".to_string()
    }
}
