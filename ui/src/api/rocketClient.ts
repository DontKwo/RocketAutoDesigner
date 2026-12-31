import type {
  CfdConditionResponse,
  CfdExportResponse,
  CfdGeometryResponse,
  CfdSampleResponse,
  CfdSampleSummary,
  CfdValidationResponse,
  GeometryParams,
  OpenFoamDialect,
} from "../types/cfd";
import type { ProvenanceEngine } from "../types/engine";
import type {
  BaseLayoutResult,
  CostModelParameters,
  EnginePlacementInput,
  HeritageValidationSummary,
  PackingConstraints,
  RecoveryMode,
  RecoveryOptimizationReport,
  RecoveryStrategyCandidate,
  SensitivityCurveResponse,
  SizingRequest,
  SizingSweepResponse,
  TrajectorySimulationResult,
  VehicleConfiguration,
  VehicleCostBreakdown,
  VehicleSizingResult,
} from "../types/sizing";
import type { ProvenanceVehicle } from "../types/vehicle";
import { callWasmBackend } from "./wasmBridge";

interface TauriInternals {
  invoke?: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
}

function getTauriInvoke(): TauriInternals["invoke"] | null {
  if (typeof window === "undefined") return null;
  const internals = (window as unknown as { __TAURI_INTERNALS__?: TauriInternals }).__TAURI_INTERNALS__;
  return internals?.invoke ?? null;
}

async function callBackend<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  const tauriInvoke = getTauriInvoke();
  if (tauriInvoke) {
    const json = await tauriInvoke<string>("engine_dispatch", {
      cmd,
      bodyJson: JSON.stringify(args),
    });
    return JSON.parse(json) as T;
  }

  const isLoopback =
    typeof window !== "undefined" &&
    (window.location.hostname === "127.0.0.1" ||
      window.location.hostname === "localhost" ||
      window.location.hostname === "[::1]");

  if (isLoopback) {
    try {
      const resp = await fetch(`/api/${cmd}`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(args),
        signal: AbortSignal.timeout(30_000),
      });
      if (resp.ok) {
        const parsed = (await resp.json()) as unknown;
        if (parsed !== null && typeof parsed === "object" && "__api_error" in parsed) {
          throw new Error(String((parsed as { __api_error: unknown }).__api_error));
        }
        return parsed as T;
      }
    } catch {
      // Static web hosts without HTTP API fall directly into the WebAssembly worker.
    }
  }

  return callWasmBackend<T>(cmd, args);
}

export async function getLaunchMode(): Promise<"sizer" | "cfd"> {
  if (typeof window !== "undefined") {
    const q = new URLSearchParams(window.location.search).get("mode");
    if (q === "cfd") return "cfd";
  }
  const tauriInvoke = getTauriInvoke();
  if (tauriInvoke) {
    try {
      const mode = await tauriInvoke<string>("get_launch_mode", {});
      return mode === "cfd" ? "cfd" : "sizer";
    } catch {
      return "sizer";
    }
  }
  return "sizer";
}

export async function getHeritageVehicles(): Promise<ProvenanceVehicle[]> {
  return callBackend<ProvenanceVehicle[]>("get_heritage_vehicles", {});
}

export async function getHeritageEngines(): Promise<ProvenanceEngine[]> {
  return callBackend<ProvenanceEngine[]>("get_heritage_engines", {});
}

export async function validateHeritageModels(useCalibration: boolean = true): Promise<HeritageValidationSummary> {
  if (useCalibration) {
    return callBackend<HeritageValidationSummary>("validate_heritage_models", {});
  }
  return callBackend<HeritageValidationSummary>("validate_heritage_models_with_options", { useCalibration: false });
}

export async function evaluateManualArchitecture(config: VehicleConfiguration): Promise<VehicleSizingResult> {
  return callBackend<VehicleSizingResult>("evaluate_manual_architecture", { config });
}

export async function simulateTrajectory(config: VehicleConfiguration): Promise<TrajectorySimulationResult> {
  return callBackend<TrajectorySimulationResult>("simulate_trajectory", { config });
}

export async function runCombinatorialSizing(request: SizingRequest): Promise<SizingSweepResponse> {
  return callBackend<SizingSweepResponse>("run_combinatorial_sizing", { request });
}

export async function solveEngineCirclePacking(
  stageDiameter: number,
  engines: EnginePlacementInput[],
  constraints: PackingConstraints
): Promise<BaseLayoutResult> {
  return callBackend<BaseLayoutResult>("solve_engine_circle_packing", { stageDiameter, engines, constraints });
}

export async function computeCostModel(
  vehicle: VehicleSizingResult,
  parameters: CostModelParameters
): Promise<VehicleCostBreakdown> {
  return callBackend<VehicleCostBreakdown>("compute_cost_model", { vehicle, parameters });
}

export async function runSensitivitySweep(
  baseline: VehicleConfiguration,
  sweepParameter: string,
  rangeMin: number,
  rangeMax: number,
  steps: number
): Promise<SensitivityCurveResponse> {
  return callBackend<SensitivityCurveResponse>("run_sensitivity_sweep", {
    baseline,
    sweepParameter,
    rangeMin,
    rangeMax,
    steps,
  });
}

export async function scaleRubberEngine(
  referenceEngine: ProvenanceEngine,
  targetThrustVacN: number,
  chamberPressureOverrideBar: number | null
): Promise<ProvenanceEngine> {
  return callBackend<ProvenanceEngine>("scale_rubber_engine", {
    referenceEngine,
    targetThrustVacN,
    chamberPressureOverrideBar,
  });
}

export async function evaluateRecoveryStrategyTrade(baseConfig: VehicleConfiguration): Promise<RecoveryOptimizationReport> {
  const flights = Math.max(1, baseConfig.production_quantity || 20);
  const hasBoosters = baseConfig.booster_count > 0 && Boolean(baseConfig.booster_engine_id);
  const hasS3 = baseConfig.stage_count >= 3 && baseConfig.stages.length >= 3;

  const scenarios: Array<{
    id: string;
    label: string;
    boosterMode: RecoveryMode;
    s1Mode: RecoveryMode;
    s2Mode: RecoveryMode;
    s3Mode: RecoveryMode;
    fairingReusable: boolean;
  }> = [
    { id: "expendable", label: "All Expendable (Baseline)", boosterMode: "expendable", s1Mode: "expendable", s2Mode: "expendable", s3Mode: "expendable", fairingReusable: false },
    { id: "s1_asds", label: "Stage 1 Downrange ASDS + Fairing", boosterMode: "expendable", s1Mode: "downrange_landing_asds", s2Mode: "expendable", s3Mode: "expendable", fairingReusable: true },
    { id: "s1_rtls", label: "Stage 1 RTLS Propulsive + Fairing", boosterMode: "expendable", s1Mode: "return_to_launch_site_rtls", s2Mode: "expendable", s3Mode: "expendable", fairingReusable: true },
    { id: "s1_chute", label: "Stage 1 Parachute / Mid-Air + Fairing", boosterMode: "expendable", s1Mode: "parachute_mid_air_catch", s2Mode: "expendable", s3Mode: "expendable", fairingReusable: true },
  ];

  if (hasBoosters) {
    scenarios.push({ id: "boosters_s1_asds", label: "Strap-On Boosters Parachute + S1 ASDS", boosterMode: "parachute_mid_air_catch", s1Mode: "downrange_landing_asds", s2Mode: "expendable", s3Mode: "expendable", fairingReusable: true });
  }
  scenarios.push({ id: "s1_s2_reuse", label: "Stage 1 ASDS + Stage 2 Heatshield", boosterMode: hasBoosters ? "parachute_mid_air_catch" : "expendable", s1Mode: "downrange_landing_asds", s2Mode: "downrange_landing_asds", s3Mode: "expendable", fairingReusable: true });
  scenarios.push({ id: "full_reuse", label: "Full Reusability", boosterMode: hasBoosters ? "return_to_launch_site_rtls" : "expendable", s1Mode: "return_to_launch_site_rtls", s2Mode: "return_to_launch_site_rtls", s3Mode: hasS3 ? "return_to_launch_site_rtls" : "expendable", fairingReusable: true });

  const results = await Promise.all(
    scenarios.map(async (scen) => {
      const cfg: VehicleConfiguration = {
        ...baseConfig,
        booster_recovery_mode: scen.boosterMode,
        fairing_reusable: scen.fairingReusable,
        stages: baseConfig.stages.map((st, idx) => ({
          ...st,
          recovery_mode: idx === 0 ? scen.s1Mode : idx === 1 ? scen.s2Mode : idx === 2 ? scen.s3Mode : st.recovery_mode,
        })),
      };
      return { scen, sized: await evaluateManualArchitecture(cfg) };
    })
  );

  const baseline = results[0].sized;
  const baselineTotUsd = baseline.cost_breakdown.total_ddte_usd + baseline.cost_breakdown.reusable_flight_cost_usd * flights;
  const candidates: RecoveryStrategyCandidate[] = results.map(({ scen, sized }) => {
    const flightUsd = sized.cost_breakdown.reusable_flight_cost_usd;
    const ddteUsd = sized.cost_breakdown.total_ddte_usd;
    const totalUsd = ddteUsd + flightUsd * flights;
    const deltaPerFlight = baseline.cost_breakdown.reusable_flight_cost_usd - flightUsd;
    const deltaDdte = ddteUsd - baseline.cost_breakdown.total_ddte_usd;
    const breakeven = scen.id === "expendable" ? 0 : deltaPerFlight > 0 ? Math.max(1, Math.ceil(deltaDdte / deltaPerFlight)) : null;
    const recHw = sized.stages.reduce((acc, st) => acc + st.recovery_hardware_kg, 0);
    const recProp = sized.stages.reduce((acc, st) => acc + st.recovery_propellant_kg, 0);
    return {
      id: scen.id,
      label: scen.label,
      booster_mode: scen.boosterMode,
      s1_mode: scen.s1Mode,
      s2_mode: scen.s2Mode,
      s3_mode: scen.s3Mode,
      fairing_reusable: scen.fairingReusable,
      feasible: sized.feasible,
      glow_kg: sized.glow_kg,
      delta_glow_kg: sized.glow_kg - baseline.glow_kg,
      delta_glow_pct: ((sized.glow_kg - baseline.glow_kg) / Math.max(1, baseline.glow_kg)) * 100,
      recovery_hardware_dry_kg: recHw,
      recovery_propellant_reserve_kg: recProp,
      payload_lost_kg: 0,
      payload_lost_pct: 0,
      ddte_usd: ddteUsd,
      extra_ddte_usd: ddteUsd - baseline.cost_breakdown.total_ddte_usd,
      cost_per_flight_usd: flightUsd,
      turnaround_refurb_usd: sized.cost_breakdown.refurbishment_cost_usd + sized.cost_breakdown.recovery_ops_cost_usd,
      total_campaign_cost_usd: totalUsd,
      net_campaign_savings_usd: baselineTotUsd - totalUsd,
      breakeven_flights: breakeven,
    };
  });

  const feasibleBest = candidates.filter((c) => c.feasible).sort((a, b) => a.total_campaign_cost_usd - b.total_campaign_cost_usd)[0] ?? candidates[0];
  return {
    planned_flights: flights,
    expendable_baseline_cost_per_flight_usd: baseline.cost_breakdown.reusable_flight_cost_usd,
    expendable_baseline_ddte_usd: baseline.cost_breakdown.total_ddte_usd,
    expendable_baseline_glow_kg: baseline.glow_kg,
    candidates,
    recommended_id: feasibleBest.id,
  };
}

export async function sizerToCfdParams(config: VehicleConfiguration): Promise<GeometryParams> {
  return callBackend<GeometryParams>("sizer_to_cfd_params", { config });
}

export async function cfdGetDefaults(): Promise<{
  geometry: GeometryParams;
  noseconeShapes: string[];
  meshPresets: string[];
  turbulenceModels: string[];
  dialects: OpenFoamDialect[];
  samples: CfdSampleSummary[];
}> {
  return callBackend("cfd_defaults", {});
}

export async function cfdBuildGeometry(geometry: GeometryParams, theme: "dark" | "light"): Promise<CfdGeometryResponse> {
  return callBackend<CfdGeometryResponse>("cfd_geometry", { geometry, theme });
}

export async function cfdImportCad(filename: string, contentBase64: string, unitScale: number, theme: "dark" | "light"): Promise<CfdGeometryResponse> {
  return callBackend<CfdGeometryResponse>("cfd_import_cad", { filename, contentBase64, unitScale, theme });
}

export async function cfdImportOrk(filename: string, contentBase64: string, theme: "dark" | "light"): Promise<CfdGeometryResponse> {
  return callBackend<CfdGeometryResponse>("cfd_import_ork", { filename, contentBase64, theme });
}

export async function cfdEvaluateCondition(
  geometry: GeometryParams,
  altitudeM: number,
  velocityMps: number,
  alphaDeg: number,
  betaDeg: number,
  meshPreset: string
): Promise<CfdConditionResponse> {
  return callBackend<CfdConditionResponse>("cfd_condition", {
    geometry,
    altitudeM,
    velocityMps,
    alphaDeg,
    betaDeg,
    meshPreset,
  });
}

export async function cfdExportCase(
  geometry: GeometryParams,
  altitudeM: number,
  velocityMps: number,
  alphaDeg: number,
  meshPreset: string,
  turbulenceModel: string,
  dialect: OpenFoamDialect
): Promise<CfdExportResponse> {
  return callBackend<CfdExportResponse>("cfd_export_case", {
    geometry,
    altitudeM,
    velocityMps,
    alphaDeg,
    meshPreset,
    turbulenceModel,
    dialect,
  });
}

export async function cfdLoadSample(sampleId: string, geometry: GeometryParams): Promise<CfdSampleResponse> {
  return callBackend<CfdSampleResponse>("cfd_sample_result", { sampleId, geometry });
}

export async function cfdGetValidation(mach: number, reynolds: number): Promise<CfdValidationResponse> {
  return callBackend<CfdValidationResponse>("cfd_validation", { mach, reynolds });
}

export async function cfdGenerateTaccScript(
  host: string,
  allocation: string,
  nodes: number,
  tasksPerNode: number,
  walltime: string,
  application: string
): Promise<{ ok: boolean; script: string }> {
  return callBackend("cfd_tacc_script", {
    jobName: "rocket_cfd_case",
    remoteCaseDir: "/scratch/rocketautodesigner/case_01",
    application,
    settings: { host, allocation, nodes, tasksPerNode, walltime },
  });
}

export async function cfdProbeDesktopEnv(): Promise<{ wslDistros: string[]; openfoamBashrc: string | null; dockerAvailable: boolean } | null> {
  const tauriInvoke = getTauriInvoke();
  if (!tauriInvoke) return null;
  try {
    const json = await tauriInvoke<string>("cfd_probe_environment", {});
    return JSON.parse(json) as { wslDistros: string[]; openfoamBashrc: string | null; dockerAvailable: boolean };
  } catch {
    return null;
  }
}
