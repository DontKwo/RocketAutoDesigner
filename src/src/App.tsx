import React, { useCallback, useEffect, useState } from "react";
import { useDismissOnEscape } from "./hooks/useDismissOnEscape";
import type { UnitSystem } from "./config/units";
import { TOOLTIP_REGISTRY } from "./config/tooltipRegistry";
import { ORBIT_REGIME_GUIDE } from "./config/formatters";
import {
  createDefaultVehicleConfiguration,
  createPresetVehicleConfiguration,
  evaluateManualArchitecture,
  getHeritageEngines,
  getHeritageVehicles,
  onBackendDegraded,
} from "./api/tauriClient";
import type { InspectorTarget } from "./types/provenance";
import type { ProvenanceEngine } from "./types/engine";
import type { ProvenanceVehicle } from "./types/vehicle";
import type {
  MissionPreset,
  OptimizationStrategy,
  RocketSizerDesignFileV1,
  SizingSweepResponse,
  VehicleConfiguration,
  VehicleSizingResult,
} from "./types/sizing";
import { HeaderBar, UI_SCALE_STEPS, type WorkspaceTab } from "./components/layout/HeaderBar";
import { ProvenanceDrawer } from "./components/inspector/ProvenanceDrawer";
import { X } from "./components/common/Icons";
import { SizingStudioView } from "./views/SizingStudioView";
import { OptimizationSearchView } from "./views/OptimizationSearchView";
import { HeritageVehiclesView } from "./views/HeritageVehiclesView";
import { HeritageEnginesView } from "./views/HeritageEnginesView";
import { ScaleLineupView } from "./views/ScaleLineupView";

interface ErrorBoundaryProps {
  children: React.ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
  error: Error | null;
}

class ErrorBoundary extends React.Component<ErrorBoundaryProps, ErrorBoundaryState> {
  public override state: ErrorBoundaryState = { hasError: false, error: null };

  public static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { hasError: true, error };
  }

  public override componentDidCatch(error: Error, info: React.ErrorInfo): void {
    console.error("RocketSizer UI Error:", error, info);
  }

  public override render(): React.ReactNode {
    if (this.state.hasError) {
      return (
        <div className="flex min-h-[50vh] flex-col items-center justify-center p-6 text-center">
          <div className="max-w-lg rounded-xl border border-rose-700 bg-rose-950/80 p-6 shadow-2xl">
            <h2 className="mb-2 text-lg font-bold text-rose-200">RocketSizer Rendering Error</h2>
            <p className="mb-4 text-xs font-mono text-rose-300">
              {this.state.error?.message || "An unexpected error occurred while rendering this view."}
            </p>
            <button
              id="app.reload_workstation"
              type="button"
              onClick={() => {
                this.setState({ hasError: false, error: null });
                window.location.reload();
              }}
              className="rounded bg-rose-700 px-4 py-2 text-xs font-semibold text-white hover:bg-rose-600"
            >
              Reload Workstation
            </button>
          </div>
        </div>
      );
    }
    return this.props.children;
  }
}

interface CaseStudySpec {
  id: string;
  presetId: string;
  title: string;
  summary: string;
  orbitGuideId: string;
  orbitPreset: MissionPreset;
  strategy: OptimizationStrategy;
  metricsTag: string;
}

const CASE_STUDY_TUTORIALS: CaseStudySpec[] = [
  {
    id: "help.case_study_falcon_9",
    presetId: "falcon_9",
    title: "Falcon 9 Reusable LEO",
    summary: "9x Merlin 1D + MVac, ASDS downrange booster recovery, subcooled RP-1.",
    orbitGuideId: "leo_100x100",
    orbitPreset: "leo285",
    strategy: "minimize_cost",
    metricsTag: "15,500 kg | LEO 28.5 deg | Cost-Opt",
  },
  {
    id: "help.case_study_electron",
    presetId: "electron",
    title: "SmallSat Electron-Class SSO",
    summary: "9x Rutherford electric-pump + CFRP tanks, parachute booster catch.",
    orbitGuideId: "leo_sso",
    orbitPreset: "sso980",
    strategy: "minimize_glow",
    metricsTag: "300 kg | SSO 97.6 deg | GLOW-Opt",
  },
  {
    id: "help.case_study_saturn_v",
    presetId: "saturn_v",
    title: "Saturn V Heavy Lift",
    summary: "5x F-1 + 5x J-2 + 1x J-2 three-stage Apollo heavy-lift reference.",
    orbitGuideId: "leo_100x100",
    orbitPreset: "leo285",
    strategy: "balanced_trade",
    metricsTag: "118,000 kg | LEO 28.5 deg | Balanced",
  },
  {
    id: "help.case_study_vulcan_vc6l_gto",
    presetId: "vulcan_vc6l_gto",
    title: "Vulcan Centaur VC6L GTO",
    summary: "2x BE-4 + 6x GEM 63XL solids + 2x RL10C-1-1 Centaur V upper stage.",
    orbitGuideId: "gto",
    orbitPreset: "gto",
    strategy: "balanced_trade",
    metricsTag: "15,300 kg | GTO 27.0 deg | Balanced",
  },
];

export function App(): React.ReactElement {
  const [activeTab, setActiveTabRaw] = useState<WorkspaceTab>("optimize");
  const setActiveTab = (next: WorkspaceTab | ((prev: WorkspaceTab) => WorkspaceTab)): void => {
    React.startTransition(() => {
      setActiveTabRaw(next);
    });
  };
  const [unitSystem, setUnitSystem] = useState<UnitSystem>(() => {
    const saved = typeof window !== "undefined" ? window.localStorage.getItem("rocketsizer.unit_system") : null;
    if (saved === "metric" || saved === "imperial") return saved;
    const lang = typeof navigator !== "undefined" ? navigator.language : "en-US";
    return lang === "en-US" ? "imperial" : "metric";
  });
  const [degradedCmd, setDegradedCmd] = useState<string | null>(null);
  const [currencyYear, setCurrencyYear] = useState<number>(2026);
  const [selectedPreset, setSelectedPreset] = useState<string>("saturn_v");
  const [showHelpModal, setShowHelpModal] = useState<boolean>(false);
  const closeHelp = useCallback((): void => {
    setShowHelpModal(false);
    document.getElementById("header.help_btn")?.focus();
  }, []);
  useDismissOnEscape(showHelpModal, closeHelp);
  const [uiScalePct, setUiScalePct] = useState<number>(() => {
    const stored = typeof window !== "undefined" ? Number(window.localStorage.getItem("rocketsizer.ui_scale")) : 0;
    return UI_SCALE_STEPS.includes(stored) ? stored : 100;
  });
  const [theme, setTheme] = useState<"dark" | "light">(() => {
    const saved = typeof window !== "undefined" ? window.localStorage.getItem("rocketsizer.theme") : null;
    return saved === "light" ? "light" : "dark";
  });
  const [config, setConfig] = useState<VehicleConfiguration>(() =>
    createDefaultVehicleConfiguration()
  );
  const [strategy, setStrategy] = useState<OptimizationStrategy>("balanced_trade");

  const [vehicles, setVehicles] = useState<ProvenanceVehicle[]>([]);
  const [engines, setEngines] = useState<ProvenanceEngine[]>([]);
  const [sizingResult, setSizingResult] = useState<VehicleSizingResult | null>(null);
  const [sweepResponse, setSweepResponse] = useState<SizingSweepResponse | null>(null);
  const [inspectorTarget, setInspectorTargetRaw] = useState<InspectorTarget | null>(null);
  const setInspectorTarget = (
    next: InspectorTarget | null | ((prev: InspectorTarget | null) => InspectorTarget | null)
  ): void => {
    React.startTransition(() => {
      setInspectorTargetRaw(next);
    });
  };
  const [loadError, setLoadError] = useState<string | null>(null);

  useEffect(() => {
    if (
      typeof window === "undefined" ||
      !window.location.protocol.startsWith("http") ||
      import.meta.env?.VITE_WASM_DEMO === "true" ||
      (window.location.hostname !== "127.0.0.1" && window.location.hostname !== "localhost")
    ) {
      return;
    }
    const ping = (): void => {
      void fetch("/api/heartbeat", { method: "POST" }).catch(() => {});
    };
    const handlePageHide = (): void => {
      if (import.meta.env?.DEV) return;
      if (typeof navigator !== "undefined" && typeof navigator.sendBeacon === "function") {
        navigator.sendBeacon("/api/shutdown", "{}");
      }
    };
    ping();
    const timer = window.setInterval(ping, 2000);
    window.addEventListener("pagehide", handlePageHide);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("pagehide", handlePageHide);
    };
  }, []);

  useEffect(() => {
    let mounted = true;
    Promise.all([getHeritageVehicles(), getHeritageEngines()])
      .then(([loadedVehicles, loadedEngines]) => {
        if (!mounted) return;
        setVehicles(loadedVehicles);
        setEngines(loadedEngines);
      })
      .catch((err) => {
        if (!mounted) return;
        setLoadError(err instanceof Error ? err.message : "Failed to load aerospace datasets");
      });
    return () => {
      mounted = false;
    };
  }, []);

  useEffect(() => {
    let active = true;
    evaluateManualArchitecture(config)
      .then((res) => {
        if (active) {
          setSizingResult(res);
        }
      })
      .catch((err) => {
        if (active) {
          setLoadError(err instanceof Error ? err.message : "Sizing evaluation error");
        }
      });
    return () => {
      active = false;
    };
  }, [config]);

  useEffect(() => onBackendDegraded(setDegradedCmd), []);

  useEffect(() => {
    if (typeof window !== "undefined") {
      window.localStorage.setItem("rocketsizer.unit_system", unitSystem);
    }
  }, [unitSystem]);

  useEffect(() => {
    const clampedScale = Math.min(130, Math.max(85, uiScalePct));
    document.documentElement.style.fontSize = `${16 * (clampedScale / 100)}px`;
    window.localStorage.setItem("rocketsizer.ui_scale", String(clampedScale));
  }, [uiScalePct]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    window.localStorage.setItem("rocketsizer.theme", theme);
  }, [theme]);

  const handleSelectPreset = (presetId: string): void => {
    if (presetId === "custom") return;
    setSelectedPreset(presetId);
    setConfig({
      ...createPresetVehicleConfiguration(presetId),
      recovery_optimizer_enabled: false,
    });
    setActiveTabRaw("sizing");
  };

  const handleLoadCaseStudy = (study: CaseStudySpec): void => {
    const baseCfg = createPresetVehicleConfiguration(study.presetId);
    const guide = ORBIT_REGIME_GUIDE.find((entry) => entry.id === study.orbitGuideId);
    const perigeeM = guide ? guide.perigeeKm * 1000.0 : baseCfg.orbit.altitude_m;
    const apogeeM = guide ? guide.apogeeKm * 1000.0 : perigeeM;
    const nextCfg: VehicleConfiguration = {
      ...baseCfg,
      recovery_optimizer_enabled: false,
      orbit: {
        ...baseCfg.orbit,
        preset: study.orbitPreset,
        altitude_m: perigeeM,
        perigee_altitude_m: perigeeM,
        apogee_altitude_m: apogeeM,
        eccentricity: guide?.eccentricity ?? baseCfg.orbit.eccentricity,
        inclination_deg: guide?.inclinationDeg ?? baseCfg.orbit.inclination_deg,
      },
    };
    setSelectedPreset(study.presetId);
    setStrategy(study.strategy);
    setConfig(nextCfg);
    setActiveTabRaw("sizing");
    setShowHelpModal(false);
    void evaluateManualArchitecture(nextCfg)
      .then((res) => setSizingResult(res))
      .catch((err) =>
        setLoadError(err instanceof Error ? err.message : "Sizing evaluation error")
      );
  };

  const handleConfigChange = (
    next: VehicleConfiguration | ((prev: VehicleConfiguration) => VehicleConfiguration)
  ): void => {
    setSelectedPreset("custom");
    setConfig(next);
  };

  const handleSaveDesign = (): void => {
    const file: RocketSizerDesignFileV1 = {
      schema: "rocketsizer.design.v1",
      saved_at_iso: new Date().toISOString(),
      project_title: config.name,
      unit_system: unitSystem,
      currency_year: currencyYear,
      strategy,
      config,
    };
    const blob = new Blob([JSON.stringify(file, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = `${config.name.trim().toLowerCase().replace(/[^a-z0-9]+/g, "_") || "design"}.rsizer`;
    link.click();
    URL.revokeObjectURL(url);
  };

  const handleLoadDesignFile = (file: File): void => {
    file
      .text()
      .then((text) => {
        const parsed = JSON.parse(text) as Partial<RocketSizerDesignFileV1>;
        if (parsed.schema !== "rocketsizer.design.v1" || !parsed.config || !Array.isArray(parsed.config.stages)) {
          throw new Error("Not a RocketSizer design file (expected schema rocketsizer.design.v1).");
        }
        setSelectedPreset("custom");
        setConfig(parsed.config);
        if (parsed.unit_system === "metric" || parsed.unit_system === "imperial") setUnitSystem(parsed.unit_system);
        if (typeof parsed.currency_year === "number") setCurrencyYear(parsed.currency_year);
        if (parsed.strategy) setStrategy(parsed.strategy);
        setLoadError(null);
        setActiveTab("sizing");
      })
      .catch((err) => {
        setLoadError(err instanceof Error ? `Could not load design: ${err.message}` : "Could not load design file.");
      });
  };

  const handleSubmitCorrection = (
    target: InspectorTarget,
    correctedValue: string,
    rationale: string
  ): void => {
    const parsedNum = Number(correctedValue);
    setEngines((prev) =>
      prev.map((eng) => {
        if (eng.name.value !== target.entityName) return eng;
        if (target.fieldKey === "isp_vac_s" && !Number.isNaN(parsedNum)) {
          return {
            ...eng,
            isp_vac_s: {
              ...eng.isp_vac_s,
              value: parsedNum,
              notes: `User correction: ${rationale}`,
            },
          };
        }
        return eng;
      })
    );
    setInspectorTarget(null);
  };

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100">
      <HeaderBar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        unitSystem={unitSystem}
        onToggleUnits={() => setUnitSystem((u) => (u === "metric" ? "imperial" : "metric"))}
        currencyYear={currencyYear}
        onChangeCurrencyYear={setCurrencyYear}
        projectTitle={config.name}
        onChangeProjectTitle={(title) => setConfig((prev) => ({ ...prev, name: title }))}
        selectedPreset={selectedPreset}
        onSelectPreset={handleSelectPreset}
        onOpenHelp={() => setShowHelpModal(true)}
        config={config}
        sizingResult={sizingResult}
        uiScalePct={uiScalePct}
        onChangeUiScale={setUiScalePct}
        theme={theme}
        onToggleTheme={() => setTheme((prev) => (prev === "dark" ? "light" : "dark"))}
        onSaveDesign={handleSaveDesign}
        onLoadDesignFile={handleLoadDesignFile}
      />

      {degradedCmd && (
        <div role="alert" data-testid="backend-degraded" className="degraded-banner">
          Approximate fallback model in use: the Rust core did not answer <code>{degradedCmd}</code>. Numbers on screen can differ from the validated model. Reload the page or restart RocketSizer.
        </div>
      )}

      <ErrorBoundary>
        <main className="mx-auto max-w-page-md p-3">
          {loadError && (
            <div className="mb-3 rounded border border-rose-700 bg-rose-950/60 px-3 py-2 text-xs text-rose-200">
              {loadError}
            </div>
          )}

          {activeTab === "optimize" && (
            <OptimizationSearchView
              config={config}
              onChangeConfig={handleConfigChange}
              engines={engines}
              vehicles={vehicles}
              strategy={strategy}
              onChangeStrategy={setStrategy}
              unitSystem={unitSystem}
              currencyYear={currencyYear}
              onOpenInSingleConfig={(nextCfg, nextRes) => {
                setSelectedPreset("custom");
                setConfig(nextCfg);
                setSizingResult(nextRes);
                setActiveTab("sizing");
              }}
            />
          )}

          {activeTab === "sizing" && (
            <SizingStudioView
              config={config}
              onChangeConfig={handleConfigChange}
              engines={engines}
              vehicles={vehicles}
              result={sizingResult}
              unitSystem={unitSystem}
              currencyYear={currencyYear}
              onInspect={setInspectorTarget}
              onBackToSearch={() => setActiveTab("optimize")}
            />
          )}

          {activeTab === "vehicles" && (
            <HeritageVehiclesView
              vehicles={vehicles}
              engines={engines}
              unitSystem={unitSystem}
              currencyYear={currencyYear}
              onInspect={setInspectorTarget}
            />
          )}

          {activeTab === "engines" && (
            <HeritageEnginesView
              engines={engines}
              customEngines={config.custom_engines}
              onAddCustomEngine={(eng) =>
                setConfig((prev) => ({ ...prev, custom_engines: [...prev.custom_engines, eng] }))
              }
              unitSystem={unitSystem}
              onInspect={setInspectorTarget}
            />
          )}

          {activeTab === "lineup" && (
            <ScaleLineupView
              activeResult={sizingResult}
              activeLabel={config.name}
              heritageVehicles={vehicles}
              unitSystem={unitSystem}
            />
          )}
        </main>
      </ErrorBoundary>

      <ProvenanceDrawer
        target={inspectorTarget}
        onClose={() => setInspectorTarget(null)}
        onSubmitCorrection={handleSubmitCorrection}
      />

      {showHelpModal && (
        <div role="dialog" aria-modal="true" aria-labelledby="help-dialog-title" onMouseDown={(event) => { if (event.target === event.currentTarget) closeHelp(); }} className="ui-focus-scrim fixed inset-0 z-50 flex items-center justify-center p-4">
          <div className="ui-mask-reveal ui-rubber-scroll max-h-[85vh] w-full max-w-2xl overflow-y-auto rounded-xl border border-slate-700 bg-slate-900 p-5 shadow-2xl">
            <div className="mb-3 flex items-center justify-between border-b border-slate-800 pb-2">
              <h2 id="help-dialog-title" className="text-base font-bold text-sky-300">RocketSizer In-App Quick Start Guide</h2>
              <button id="header.help_close_btn" type="button" autoFocus onClick={closeHelp} aria-label="Close Quick Start Guide" title={TOOLTIP_REGISTRY["header.help_close_btn"]} className="rounded p-2 text-slate-400 hover:bg-slate-800 hover:text-white">
                <X className="h-4 w-4" />
              </button>
            </div>
            <div className="space-y-3 text-xs leading-relaxed text-slate-300">
              <p>
                <strong>1. Multi-Architecture Optimization Search (Main Page):</strong> Enter your payload mass, payload dimensions, target orbit, and vehicle constraints. RocketSizer automatically searches 2-Stage, 2.5-Stage, 3-Stage, and 3.5-Stage architectures and presents side-by-side winners.
              </p>
              <p>
                <strong>2. Single Config Evaluator (Tab 2):</strong> Click <em>Open in Single Config Evaluator</em> on any winner, load a historical preset from the top selector, or manually pick specific Stage 1 / Stage 2 / Stage 3 engines, strap-on boosters, tank materials, and recovery modes (supports Auto-Size dV and Fixed-GLOW modes).
              </p>
              <p>
                <strong>3. Edit 2D Engine Base Layout:</strong> Drag individual engine circles directly inside the 2D Engine Base Layout view to inspect skirt clearances and TVC gimbal envelopes, or double-click a nozzle to toggle it off.
              </p>
              <p>
                <strong>4. Scale Custom Engines:</strong> Open <em>Scale Rubber Engine</em> in Single Config Evaluator or Heritage Engines to scale any liquid reference engine to custom vacuum thrust and chamber pressure.
              </p>
              <p>
                <strong>5. Inspect Citations &amp; Export:</strong> Click any outlined cell in Heritage Vehicles or Heritage Engines to inspect the cited reference and its verification status, and use Columns and Filters to narrow either table. Use <em>Export Brief</em>, <em>Export Lineup SVG</em>, or <em>Export CSV</em> across views to save results.
              </p>
              <p>
                <strong>6. Save &amp; Load Designs:</strong> Use <em>Save</em> and <em>Load</em> in the header to write or read a <code>.rsizer</code> design file. Use <em>A-</em> / <em>A+</em> to scale all text and layout.
              </p>
              <div className="space-y-2 border-t border-slate-800 pt-3">
                <div className="text-xs font-semibold uppercase tracking-wide text-sky-300">
                  Case Study Tutorials (One-Click Load &amp; Size)
                </div>
                <div className="grid grid-cols-1 gap-2.5 md:grid-cols-2">
                  {CASE_STUDY_TUTORIALS.map((study) => (
                    <button
                      key={study.id}
                      id={study.id}
                      data-testid="help.case_study"
                      type="button"
                      title={`Load ${study.title} case study and evaluate sizing`}
                      onClick={() => handleLoadCaseStudy(study)}
                      className="rounded-lg border border-slate-700 bg-slate-800/50 p-3 text-left transition hover:border-sky-400 hover:bg-slate-800"
                    >
                      <div className="text-xs font-semibold text-sky-300">{study.title}</div>
                      <div className="mt-1 text-xs text-slate-300">{study.summary}</div>
                      <div className="mt-1.5 font-mono text-xs text-slate-400">{study.metricsTag}</div>
                    </button>
                  ))}
                </div>
              </div>
              <div className="rounded-lg border border-amber-800/40 bg-amber-950/25 p-3 text-micro leading-relaxed text-amber-200/90 space-y-1">
                <strong className="text-amber-300 block uppercase tracking-wide">7. Engineering Fidelity Scope &amp; Conceptual Boundaries:</strong>
                RocketSizer is preliminary conceptual architecture synthesis and trade-study software. Sizing utilizes closed-form Barlow pressure vessel mechanics, NASA SP-8007 cylinder buckling criteria, 2-DOF gravity-turn ascent integration, and calibrated TRANSCOST / NAFCOM Cost Estimating Relationships. Excludes 3D Finite Element Analysis (FEA), 6-DOF closed-loop guidance, and solid grain burn regression geometry. Not an authority for flight certification.
              </div>
              <div className="flex items-center justify-between border-t border-slate-800 pt-2 text-xs text-slate-400">
                <span>RocketSizer Desktop &amp; Web Engineering Suite</span>
                <span className="font-mono">v{typeof __APP_VERSION__ !== "undefined" ? __APP_VERSION__ : "0.2.0"}</span>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
export default App;
