use serde::Deserialize;
use std::sync::OnceLock;

use super::models::vehicle::ProvenanceVehicle;

#[derive(Debug, Clone, Deserialize)]
pub struct OrgFactorDefault {
    pub f8_flight: f64,
    pub f8_ddte: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrgFactorRule {
    pub label: String,
    #[serde(default)]
    pub id_exact: Vec<String>,
    #[serde(default)]
    pub id_prefixes: Vec<String>,
    #[serde(default)]
    pub mfr_contains_any: Vec<String>,
    pub f8_flight: f64,
    pub f8_ddte: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecoveryHwOverride {
    pub vehicle_id: String,
    pub frac: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrefixRecoveryOverride {
    pub id_prefix: String,
    pub frac: f64,
    pub s1_max_accel_g: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BoosterRecoveryMultOverride {
    pub vehicle_id: String,
    pub mult: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalibrationTerms {
    pub calibration_vehicle_ids: Vec<String>,
    pub default_org_factor: OrgFactorDefault,
    pub org_factor_rules: Vec<OrgFactorRule>,
    pub al2219_override_vehicle_ids: Vec<String>,
    pub s1_recovery_hw_overrides: Vec<RecoveryHwOverride>,
    pub s2_recovery_hw_prefix_overrides: Vec<PrefixRecoveryOverride>,
    pub booster_recovery_mult_overrides: Vec<BoosterRecoveryMultOverride>,
    pub gov_heavy_program_ids: Vec<String>,
}

pub struct StructuralCalibration {
    pub force_al2219_s1: bool,
    pub s1_recovery_hw_frac: f64,
    pub s2_recovery_hw_frac: f64,
    pub booster_recovery_mult: f64,
    pub s1_max_accel_g: f64,
}

const CALIBRATION_JSON: &str = include_str!("../data/calibration_terms.json");
static CALIBRATION_STORE: OnceLock<CalibrationTerms> = OnceLock::new();

pub fn load_calibration_terms() -> &'static CalibrationTerms {
    CALIBRATION_STORE.get_or_init(|| {
        serde_json::from_str(CALIBRATION_JSON).expect("calibration_terms.json must parse")
    })
}

pub fn is_calibration_vehicle(vehicle_id: &str) -> bool {
    load_calibration_terms()
        .calibration_vehicle_ids
        .iter()
        .any(|id| id == vehicle_id)
}

fn rule_matches(rule: &OrgFactorRule, id: &str, mfr_lower: &str) -> bool {
    let exact_ok = rule.id_exact.is_empty() || rule.id_exact.iter().any(|x| x == id);
    let prefix_ok =
        rule.id_prefixes.is_empty() || rule.id_prefixes.iter().any(|p| id.starts_with(p));
    let mfr_ok =
        rule.mfr_contains_any.is_empty() || rule.mfr_contains_any.iter().any(|m| mfr_lower.contains(m));
    exact_ok && prefix_ok && mfr_ok
}

pub fn resolve_org_factor_f8(
    veh: &ProvenanceVehicle,
    use_calibration: bool,
) -> ((f64, f64), Option<String>) {
    let terms = load_calibration_terms();
    let default = (terms.default_org_factor.f8_flight, terms.default_org_factor.f8_ddte);
    if !use_calibration {
        return (default, None);
    }
    let mfr = veh.manufacturer.value.to_ascii_lowercase();
    let id = veh.id.value.as_str();
    for rule in &terms.org_factor_rules {
        if rule_matches(rule, id, &mfr) {
            return (
                (rule.f8_flight, rule.f8_ddte),
                Some(format!("{} f8=({:.2}, {:.2})", rule.label, rule.f8_flight, rule.f8_ddte)),
            );
        }
    }
    (default, None)
}

pub fn resolve_structural_calibration(
    veh: &ProvenanceVehicle,
    use_calibration: bool,
) -> StructuralCalibration {
    if !use_calibration {
        return StructuralCalibration {
            force_al2219_s1: false,
            s1_recovery_hw_frac: 0.0,
            s2_recovery_hw_frac: 0.0,
            booster_recovery_mult: 1.0,
            s1_max_accel_g: 4.0,
        };
    }
    let terms = load_calibration_terms();
    let id = veh.id.value.as_str();
    let force_al2219_s1 = terms.al2219_override_vehicle_ids.iter().any(|x| x == id);
    let s1_recovery_hw_frac = terms
        .s1_recovery_hw_overrides
        .iter()
        .find(|x| x.vehicle_id == id)
        .map_or(0.0, |x| x.frac);
    let prefix_ov = terms
        .s2_recovery_hw_prefix_overrides
        .iter()
        .find(|x| id.starts_with(&x.id_prefix));
    let s2_recovery_hw_frac = prefix_ov.map_or(0.0, |x| x.frac);
    let s1_max_accel_g = prefix_ov.map_or(4.0, |x| x.s1_max_accel_g);
    let booster_recovery_mult = terms
        .booster_recovery_mult_overrides
        .iter()
        .find(|x| x.vehicle_id == id)
        .map_or(1.0, |x| x.mult);
    StructuralCalibration {
        force_al2219_s1,
        s1_recovery_hw_frac,
        s2_recovery_hw_frac,
        booster_recovery_mult,
        s1_max_accel_g,
    }
}

pub fn is_gov_heavy_program(vehicle_id: &str, use_calibration: bool) -> bool {
    if !use_calibration {
        return false;
    }
    load_calibration_terms()
        .gov_heavy_program_ids
        .iter()
        .any(|id| id == vehicle_id)
}

pub fn describe_vehicle_calibration(veh: &ProvenanceVehicle) -> (bool, String) {
    let mut notes: Vec<String> = Vec::new();
    let (_, org_note) = resolve_org_factor_f8(veh, true);
    if let Some(msg) = org_note {
        notes.push(msg);
    }
    let st = resolve_structural_calibration(veh, true);
    if st.force_al2219_s1 {
        notes.push("S1 Al-2219 penalty (1.12x)".to_string());
    }
    if st.s1_recovery_hw_frac > 0.0 {
        notes.push(format!("S1 recovery +{:.1}%", st.s1_recovery_hw_frac * 100.0));
    }
    if st.s2_recovery_hw_frac > 0.0 {
        notes.push(format!("S2 recovery +{:.0}%", st.s2_recovery_hw_frac * 100.0));
    }
    if (st.booster_recovery_mult - 1.0).abs() > 1e-6 {
        notes.push(format!("Booster recovery {st_b:.3}x", st_b = st.booster_recovery_mult));
    }
    if is_gov_heavy_program(&veh.id.value, true) {
        notes.push("Low-cadence standing army surcharge".to_string());
    }
    let has_override = !notes.is_empty();
    (has_override, notes.join("; "))
}
