pub mod analytical;
pub mod importers;
pub mod mesh;
pub mod palette;
pub mod parametric;
pub mod reference_data;
pub mod sizing_bridge;
pub mod solver_selection;

pub use analytical::{
    compare_cfd_to_analytical, compute_accuracy_envelope_curve, evaluate_analytical_envelope,
    evaluate_flight_condition, AccuracyEnvelope, AnalyticalEvaluation, AnalyticalResultRow,
    CompareSummary, EnvelopeCurvePoint, FlowConditionArgs, GeometryParams,
};
pub use importers::{import_cad_bytes, import_ork_bytes, stl_binary_bytes};
pub use mesh::{
    serialize_panel_mesh_3d, Mesh3dPayload, PanelMesh,
};
pub use parametric::{build_parametric_rocket, build_validation_svg_profile, NOSECONE_SHAPES};
pub use reference_data::{build_validation_benchmarks, ValidationRow};
pub use sizing_bridge::geometry_params_from_sized_vehicle;
pub use solver_selection::{select_solver, SolverSelection, DEFAULT_MACH_CEILING, HARD_MACH_LIMIT};
