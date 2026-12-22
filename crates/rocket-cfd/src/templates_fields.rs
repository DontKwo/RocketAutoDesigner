use crate::settings::{Dialect, SymmetryPlane};
use crate::templates::{foam_header, vec3_str};

pub fn fv_schemes_incompressible() -> String {
    format!(
        "{}\nddtSchemes {{ default steadyState; }}\n\ngradSchemes {{\n    default cellLimited Gauss linear 1;\n    grad(U) cellLimited Gauss linear 1;\n}}\n\ndivSchemes {{\n    default                        none;\n    div(phi,U)                     bounded Gauss linearUpwindV grad(U);\n    div(phi,k)                     bounded Gauss upwind;\n    div(phi,omega)                 bounded Gauss upwind;\n    div(phi,nuTilda)               bounded Gauss upwind;\n    div((nuEff*dev2(T(grad(U)))))  Gauss linear;\n}}\n\nlaplacianSchemes {{ default Gauss linear limited 0.5; }}\ninterpolationSchemes {{ default linear; }}\nsnGradSchemes {{ default limited 0.5; }}\nwallDist {{ method meshWave; }}\n",
        foam_header("dictionary", "fvSchemes")
    )
}

pub fn fv_schemes_compressible(steady: bool) -> String {
    let ddt = if steady { "steadyState" } else { "Euler" };
    let pref = if steady { "bounded " } else { "" };
    format!(
        "{}\nddtSchemes {{ default {ddt}; }}\n\ngradSchemes {{\n    default cellLimited Gauss linear 1;\n    grad(U) cellLimited Gauss linear 1;\n}}\n\ndivSchemes {{\n    default                          none;\n    div(phi,U)                       {pref}Gauss upwind;\n    div(phi,e)                       {pref}Gauss upwind;\n    div(phi,K)                       {pref}Gauss upwind;\n    div(phi,Ekp)                     {pref}Gauss upwind;\n    div(phi,(p|rho))                 Gauss upwind;\n    div(phid,p)                      Gauss upwind;\n    div(phiv,p)                      Gauss upwind;\n    div(phi,k)                       {pref}Gauss upwind;\n    div(phi,omega)                   {pref}Gauss upwind;\n    div(phi,nuTilda)                 {pref}Gauss upwind;\n    div(((rho*nuEff)*dev2(T(grad(U))))) Gauss linear;\n}}\n\nlaplacianSchemes {{ default Gauss linear limited 0.5; }}\ninterpolationSchemes {{ default linear; }}\nsnGradSchemes {{ default limited 0.5; }}\nwallDist {{ method meshWave; }}\n",
        foam_header("dictionary", "fvSchemes")
    )
}

pub fn fv_schemes_rho_central() -> String {
    format!(
        "{}\nfluxScheme      Kurganov;\nddtSchemes {{ default Euler; }}\ngradSchemes {{ default cellLimited Gauss linear 1; }}\n\ndivSchemes {{\n    default             none;\n    div(tauMC)          Gauss linear;\n    div(phi,k)          Gauss upwind;\n    div(phi,omega)      Gauss upwind;\n    div(phi,nuTilda)    Gauss upwind;\n}}\n\nlaplacianSchemes {{ default Gauss linear limited 0.5; }}\ninterpolationSchemes {{\n    default             linear;\n    reconstruct(rho)    vanLeer;\n    reconstruct(U)      vanLeerV;\n    reconstruct(T)      vanLeer;\n}}\nsnGradSchemes {{ default limited 0.5; }}\nwallDist {{ method meshWave; }}\n",
        foam_header("dictionary", "fvSchemes")
    )
}

pub fn fv_solution_incompressible(tol: f64) -> String {
    format!(
        "{}\nsolvers\n{{\n    p {{\n        solver GAMG; smoother symGaussSeidel; agglomerator faceAreaPair; mergeLevels 1;\n        nCellsInCoarsestLevel 100; cacheAgglomeration true; scaleCorrection no; directSolveCoarsest true;\n        tolerance 1e-6; relTol 0.05;\n    }}\n    \"(U|k|omega|nuTilda)\" {{\n        solver smoothSolver; smoother symGaussSeidel; tolerance 1e-7; relTol 0.1;\n    }}\n}}\nSIMPLE\n{{\n    nNonOrthogonalCorrectors 1;\n    pRefCell 0;\n    pRefValue 0;\n    residualControl {{\n        p {tol:.3e};\n        U {tol:.3e};\n        \"(k|omega|nuTilda)\" {tol:.3e};\n    }}\n}}\nrelaxationFactors\n{{\n    fields {{ p 0.2; }}\n    equations {{ U 0.5; k 0.5; omega 0.5; nuTilda 0.5; }}\n}}\n",
        foam_header("dictionary", "fvSolution")
    )
}

pub fn fv_solution_compressible(tol: f64, steady: bool) -> String {
    let algo = if steady { "SIMPLE" } else { "PIMPLE" };
    let extra = if steady {
        String::new()
    } else {
        "\n    nOuterCorrectors 2;\n    nCorrectors 2;\n    nNonOrthogonalCorrectors 1;".to_string()
    };
    let residual_entries = if steady {
        format!(
            "        p {tol:.3e};\n        U {tol:.3e};\n        e {tol:.3e};\n        \"(k|omega|nuTilda)\" {tol:.3e};"
        )
    } else {
        format!(
            "        p {{ tolerance {tol:.3e}; relTol 0; }}\n        U {{ tolerance {tol:.3e}; relTol 0; }}\n        e {{ tolerance {tol:.3e}; relTol 0; }}"
        )
    };
    let final_solvers = if steady {
        String::new()
    } else {
        "\n    \"(p|rho)Final\" { solver GAMG; smoother symGaussSeidel; agglomerator faceAreaPair; mergeLevels 1; nCellsInCoarsestLevel 100; cacheAgglomeration true; scaleCorrection no; directSolveCoarsest true; tolerance 1e-7; relTol 0; }\n    \"(U|e|k|omega|nuTilda)Final\" { solver smoothSolver; smoother symGaussSeidel; tolerance 1e-8; relTol 0; }"
            .to_string()
    };
    let relax_block = if steady {
        "relaxationFactors\n{\n    fields { p 0.2; rho 0.2; }\n    equations { U 0.5; e 0.5; k 0.5; omega 0.5; nuTilda 0.5; }\n}"
    } else {
        "relaxationFactors\n{\n    fields { \"(p|rho)\" 0.3; \"(p|rho)Final\" 1; }\n    equations { \"(U|e|k|omega|nuTilda)\" 0.7; \"(U|e|k|omega|nuTilda)Final\" 1; }\n}"
    };
    format!(
        "{}\nsolvers\n{{\n    \"(p|rho)\" {{ solver GAMG; smoother symGaussSeidel; agglomerator faceAreaPair; mergeLevels 1; nCellsInCoarsestLevel 100; cacheAgglomeration true; scaleCorrection no; directSolveCoarsest true; tolerance 1e-6; relTol 0.05; }}\n    \"(U|e|k|omega|nuTilda)\" {{ solver smoothSolver; smoother symGaussSeidel; tolerance 1e-7; relTol 0.1; }}{final_solvers}\n}}\n{algo}\n{{\n    nNonOrthogonalCorrectors 1;{extra}\n    pRefCell 0;\n    pRefValue 0;\n    residualControl\n    {{\n{residual_entries}\n    }}\n}}\n{relax_block}\n",
        foam_header("dictionary", "fvSolution")
    )
}

pub fn fv_solution_rho_central(dialect: Dialect) -> String {
    let is_f = dialect == Dialect::Foundation;
    let rho_k = if is_f { "\"(rho|rhoU|rhoE).*\"" } else { "\"(rho|rhoU|rhoE)\"" };
    let u_k = if is_f { "\"U.*\"" } else { "U" };
    let e_k = if is_f { "\"e.*\"" } else { "e" };
    let t_k = if is_f { "\"(k|omega|nuTilda).*\"" } else { "\"(k|omega|nuTilda)\"" };
    let pimple = if is_f { "\nPIMPLE\n{}\n" } else { "" };
    format!(
        "{}\nsolvers\n{{\n    {rho_k} {{ solver diagonal; }}\n    {u_k} {{ solver smoothSolver; smoother GaussSeidel; nSweeps 2; tolerance 1e-09; relTol 0.01; }}\n    {e_k} {{ solver smoothSolver; smoother GaussSeidel; nSweeps 2; tolerance 1e-09; relTol 0.1; }}\n    {t_k} {{ solver smoothSolver; smoother GaussSeidel; tolerance 1e-8; relTol 0.1; }}\n}}{pimple}",
        foam_header("dictionary", "fvSolution")
    )
}

pub fn transport_properties(nu: f64, dialect: Dialect) -> String {
    match dialect {
        Dialect::Foundation => format!(
            "{}\nviscosityModel  constant;\nnu              [0 2 -1 0 0 0 0] {nu:.6e};\n",
            foam_header("dictionary", "physicalProperties")
        ),
        Dialect::Esi => format!(
            "{}\ntransportModel  Newtonian;\nnu              [0 2 -1 0 0 0 0] {nu:.6e};\n",
            foam_header("dictionary", "transportProperties")
        ),
    }
}

pub fn thermophysical_properties(dialect: Dialect) -> String {
    let (obj, hf_key) = match dialect {
        Dialect::Foundation => ("physicalProperties", "hf"),
        Dialect::Esi => ("thermophysicalProperties", "Hf"),
    };
    let as_val = 1.716e-5 * (273.15 + 110.4) / 273.15_f64.powf(1.5);
    format!(
        "{}\nthermoType\n{{\n    type            hePsiThermo;\n    mixture         pureMixture;\n    transport       sutherland;\n    thermo          hConst;\n    equationOfState perfectGas;\n    specie          specie;\n    energy          sensibleInternalEnergy;\n}}\n\nmixture\n{{\n    specie {{ molWeight 28.9; }}\n    thermodynamics {{ Cp 1005; {hf_key} 0; }}\n    transport {{ As {as_val:.6e}; Ts 110.4; }}\n}}\n",
        foam_header("dictionary", obj)
    )
}

pub fn turbulence_properties(model: &str, dialect: Dialect) -> String {
    let ras = if model == "kOmegaSST" { "kOmegaSST" } else { "SpalartAllmaras" };
    match dialect {
        Dialect::Foundation => format!(
            "{}\nsimulationType RAS;\nRAS\n{{\n    model           {ras};\n    turbulence      on;\n    printCoeffs     on;\n}}\n",
            foam_header("dictionary", "momentumTransport")
        ),
        Dialect::Esi => format!(
            "{}\nsimulationType RAS;\nRAS\n{{\n    RASModel        {ras};\n    turbulence      on;\n    printCoeffs     on;\n}}\n",
            foam_header("dictionary", "turbulenceProperties")
        ),
    }
}

pub fn decompose_par_dict(n_procs: usize) -> String {
    format!(
        "{}\nnumberOfSubdomains {n_procs};\nmethod          scotch;\n",
        foam_header("dictionary", "decomposeParDict")
    )
}

fn wall_block(patches: &[&str], type_line: &str, value_line: &str) -> String {
    patches
        .iter()
        .map(|p| {
            if value_line.is_empty() {
                format!("    {p}\n    {{\n        {type_line}\n    }}")
            } else {
                format!("    {p}\n    {{\n        {type_line}\n        {value_line}\n    }}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn symmetry_block(symmetry: &[SymmetryPlane]) -> String {
    let mut out = String::new();
    for sp in symmetry {
        out.push_str(&format!(
            "    symmetry_{}\n    {{\n        type symmetryPlane;\n    }}\n",
            sp.axis
        ));
    }
    out
}

pub fn u_field(vel: [f64; 3], patches: &[&str], sym: &[SymmetryPlane]) -> String {
    format!(
        "{}\ndimensions [0 1 -1 0 0 0 0];\ninternalField uniform {};\n\nboundaryField\n{{\n{}\n{}    farField\n    {{\n        type freestreamVelocity;\n        freestreamValue uniform {};\n    }}\n}}\n",
        foam_header("volVectorField", "U"),
        vec3_str(vel),
        wall_block(patches, "type noSlip;", ""),
        symmetry_block(sym),
        vec3_str(vel)
    )
}

pub fn p_field(patches: &[&str], sym: &[SymmetryPlane]) -> String {
    format!(
        "{}\ndimensions [0 2 -2 0 0 0 0];\ninternalField uniform 0;\n\nboundaryField\n{{\n{}\n{}    farField\n    {{\n        type outletInlet;\n        outletValue uniform 0;\n        value uniform 0;\n    }}\n}}\n",
        foam_header("volScalarField", "p"),
        wall_block(patches, "type zeroGradient;", ""),
        symmetry_block(sym),
    )
}

pub fn p_field_compressible(p_static: f64, patches: &[&str], sym: &[SymmetryPlane], supersonic: bool) -> String {
    let ff = if supersonic {
        format!("    farField\n    {{\n        type inletOutlet;\n        inletValue uniform {p_static:.6};\n        value uniform {p_static:.6};\n    }}")
    } else {
        format!("    farField\n    {{\n        type outletInlet;\n        outletValue uniform {p_static:.6};\n        value uniform {p_static:.6};\n    }}")
    };
    format!(
        "{}\ndimensions [1 -1 -2 0 0 0 0];\ninternalField uniform {p_static:.6};\n\nboundaryField\n{{\n{}\n{}{ff}\n}}\n",
        foam_header("volScalarField", "p"),
        wall_block(patches, "type zeroGradient;", ""),
        symmetry_block(sym),
    )
}

pub fn t_field(temp_k: f64, patches: &[&str], sym: &[SymmetryPlane]) -> String {
    format!(
        "{}\ndimensions [0 0 0 1 0 0 0];\ninternalField uniform {temp_k:.6};\n\nboundaryField\n{{\n{}\n{}    farField\n    {{\n        type freestream;\n        freestreamValue uniform {temp_k:.6};\n    }}\n}}\n",
        foam_header("volScalarField", "T"),
        wall_block(patches, "type zeroGradient;", ""),
        symmetry_block(sym),
    )
}

pub fn scalar_turb_field(
    name: &str,
    dims: &str,
    internal: f64,
    wall_type: &str,
    wall_val: &str,
    patches: &[&str],
    sym: &[SymmetryPlane],
) -> String {
    format!(
        "{}\ndimensions {dims};\ninternalField uniform {internal:.6e};\n\nboundaryField\n{{\n{}\n{}    farField\n    {{\n        type freestream;\n        freestreamValue uniform {internal:.6e};\n    }}\n}}\n",
        foam_header("volScalarField", name),
        wall_block(patches, wall_type, wall_val),
        symmetry_block(sym),
    )
}

pub fn alphat_field(patches: &[&str], sym: &[SymmetryPlane]) -> String {
    format!(
        "{}\ndimensions [1 -1 -1 0 0 0 0];\ninternalField uniform 0;\n\nboundaryField\n{{\n{}\n{}    farField\n    {{\n        type calculated;\n        value uniform 0;\n    }}\n}}\n",
        foam_header("volScalarField", "alphat"),
        wall_block(
            patches,
            "type compressible::alphatJayatillekeWallFunction;",
            "Prt 0.85;\n        value uniform 0;"
        ),
        symmetry_block(sym),
    )
}
