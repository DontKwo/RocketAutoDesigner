import React, { useCallback, useEffect, useState } from "react";
import { AppShell, ErrorBanner, StyledFilePicker, ThemeToggle, ToolbarWithDisclosure } from "@dontkwo/astryx-ui";
import {
  evaluateManualArchitecture,
  getHeritageEngines,
  getHeritageVehicles,
  getLaunchMode,
  sizerToCfdParams,
} from "./api/rocketClient";
import { createDefaultVehicleConfiguration, createPresetVehicleConfiguration } from "./config/presets";
import type { UnitSystem } from "./config/units";
import { useDismissOnEscape } from "./hooks/useDismissOnEscape";
import { s } from "./styles";
import type { GeometryParams } from "./types/cfd";
import type { ProvenanceEngine } from "./types/engine";
import type { InspectorTarget } from "./types/provenance";
import type { SizingSweepResponse, VehicleConfiguration, VehicleSizingResult } from "./types/sizing";
import type { ProvenanceVehicle } from "./types/vehicle";
import { OrbitGuideModal, ProvenanceModal, QuickGuideModal } from "./components/modals/OrbitAndHelpModals";
import { AeroCfdView } from "./views/AeroCfdView";
import { HeritageView } from "./views/HeritageView";
import { OptimizationView } from "./views/OptimizationView";
import { ScaleAndTradeView } from "./views/ScaleAndTradeView";
import { SingleConfigView } from "./views/SingleConfigView";

type WorkspaceTab = "optimize" | "studio" | "cfd" | "heritage" | "trade";

export default function App(): React.ReactElement {
  const [activeTab, setActiveTab] = useState<WorkspaceTab>("optimize");
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  const [unitSystem, setUnitSystem] = useState<UnitSystem>("metric");
  const [currencyYear, setCurrencyYear] = useState(2026);
  const [selectedPreset, setSelectedPreset] = useState("saturn_v");
  const [config, setConfig] = useState<VehicleConfiguration>(() => createDefaultVehicleConfiguration());
  const [sizingResult, setSizingResult] = useState<VehicleSizingResult | null>(null);
  const [optSweep, setOptSweep] = useState<SizingSweepResponse | null>(null);
  const [vehicles, setVehicles] = useState<ProvenanceVehicle[]>([]);
  const [engines, setEngines] = useState<ProvenanceEngine[]>([]);
  const [cfdGeometry, setCfdGeometry] = useState<GeometryParams | null>(null);
  const [orbitOpen, setOrbitOpen] = useState(false);
  const [helpOpen, setHelpOpen] = useState(false);
  const [inspector, setInspector] = useState<InspectorTarget | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useDismissOnEscape(
    orbitOpen || helpOpen || Boolean(inspector),
    useCallback(() => {
      setOrbitOpen(false);
      setHelpOpen(false);
      setInspector(null);
    }, [])
  );

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  useEffect(() => {
    void getLaunchMode().then((mode) => {
      if (mode === "cfd") setActiveTab("cfd");
    });
    void Promise.all([getHeritageVehicles(), getHeritageEngines()])
      .then(([vList, eList]) => {
        setVehicles(vList);
        setEngines(eList);
      })
      .catch((err) => setErrorMsg(err instanceof Error ? err.message : "Failed loading heritage catalog."));
  }, []);

  useEffect(() => {
    void evaluateManualArchitecture(config)
      .then((res) => {
        setSizingResult(res);
        setErrorMsg(null);
      })
      .catch((err) => setErrorMsg(err instanceof Error ? err.message : "Vehicle evaluation failed."));
  }, [config]);

  const handlePresetChange = (presetId: string): void => {
    setSelectedPreset(presetId);
    setConfig(createPresetVehicleConfiguration(presetId));
  };

  const handleSendToCfd = async (): Promise<void> => {
    try {
      const geom = await sizerToCfdParams(config);
      setCfdGeometry(geom);
      setActiveTab("cfd");
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "Failed projecting sized vehicle into Aero & CFD.");
    }
  };

  const handleSaveDesign = (): void => {
    const blob = new Blob([JSON.stringify({ schema: "rocketautodesigner.v1", config }, null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${config.name.toLowerCase().replace(/[^a-z0-9]+/g, "_")}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleLoadDesignFile = async (file: File): Promise<void> => {
    try {
      const parsed = JSON.parse(await file.text()) as { config?: VehicleConfiguration } & Partial<VehicleConfiguration>;
      const next = parsed.config ?? (parsed.stages && parsed.orbit ? (parsed as VehicleConfiguration) : null);
      if (!next) {
        setErrorMsg("Unsupported vehicle JSON schema.");
        return;
      }
      setConfig(next);
      setErrorMsg(null);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "Failed to load vehicle JSON.");
    }
  };

  const navButtons = (
    <nav aria-label="Primary workspaces" style={s.navGroup}>
      {(
        [
          { id: "optimize", label: "Optimize" },
          { id: "studio", label: "Studio" },
          { id: "cfd", label: "Aero & CFD" },
          { id: "heritage", label: "Heritage" },
          { id: "trade", label: "Scale & Trade" },
        ] as const
      ).map((item) => (
        <button
          key={item.id}
          id={`nav.${item.id}`}
          data-testid="nav.tab"
          type="button"
          style={activeTab === item.id ? s.tabBtnActive : s.tabBtn}
          onClick={() => setActiveTab(item.id)}
        >
          {item.label}
        </button>
      ))}
    </nav>
  );

  const overflowButtons = (
    <>
      <select
        id="header.preset_select"
        aria-label="Active vehicle preset"
        style={{ ...s.input, width: "auto" }}
        value={selectedPreset}
        onChange={(e) => handlePresetChange(e.target.value)}
      >
        <option value="saturn_v">Saturn V Heavy Lift</option>
        <option value="falcon_9">Falcon 9 Block 5</option>
        <option value="electron">Electron SmallSat</option>
        <option value="sls_block_1">SLS Block 1</option>
        <option value="vulcan_vc6l">Vulcan Centaur VC6L</option>
        <option value="new_glenn">Blue Origin New Glenn</option>
        <option value="starship">Starship Super Heavy</option>
      </select>
      <button
        id="header.unit_toggle"
        type="button"
        style={s.secondaryBtn}
        onClick={() => setUnitSystem((u) => (u === "metric" ? "imperial" : "metric"))}
      >
        {unitSystem === "metric" ? "Metric (SI)" : "Imperial (US)"}
      </button>
      <button
        id="header.currency_toggle"
        type="button"
        style={s.secondaryBtn}
        onClick={() => setCurrencyYear((y) => (y === 2026 ? 2020 : 2026))}
      >
        Basis: {currencyYear} USD
      </button>
      <button id="header.save_json" type="button" style={s.secondaryBtn} onClick={handleSaveDesign}>
        Save JSON
      </button>
      <StyledFilePicker
        label="Open JSON"
        accept=".json,application/json"
        onSelectFile={(file: File) => {
          void handleLoadDesignFile(file);
        }}
      />
      <button id="header.help_btn" type="button" style={s.secondaryBtn} onClick={() => setHelpOpen(true)}>
        Presets Guide
      </button>
      <button id="header.orbit_btn" type="button" style={s.secondaryBtn} onClick={() => setOrbitOpen(true)}>
        Orbit Regimes
      </button>
    </>
  );

  const actionsBar = (
    <ToolbarWithDisclosure
      primaryActions={[
        navButtons,
        <ThemeToggle key="theme" theme={theme} onToggle={() => setTheme((t) => (t === "dark" ? "light" : "dark"))} />,
      ]}
      secondaryActions={overflowButtons}
      moreLabel="More options"
    />
  );

  return (
    <AppShell
      markText="RD"
      title="RocketAutoDesigner"
      subtitle={`${config.name} | Launch Vehicle Sizing & OpenFOAM CFD Studio`}
      headerActions={actionsBar}
    >
      {errorMsg && <ErrorBanner message={errorMsg} isError />}

      {activeTab === "optimize" && (
        <OptimizationView
          config={config}
          onChangeConfig={setConfig}
          sweep={optSweep}
          onChangeSweep={setOptSweep}
          unitSystem={unitSystem}
          currencyYear={currencyYear}
          theme={theme}
          onOpenOrbitGuide={() => setOrbitOpen(true)}
          onInspectCandidate={(cand) => {
            setSizingResult(cand);
            setActiveTab("studio");
          }}
        />
      )}

      {activeTab === "studio" && (
        <SingleConfigView
          config={config}
          onChangeConfig={setConfig}
          result={sizingResult}
          engines={engines}
          unitSystem={unitSystem}
          currencyYear={currencyYear}
          theme={theme}
          onOpenOrbitGuide={() => setOrbitOpen(true)}
          onSendToCfd={() => {
            void handleSendToCfd();
          }}
        />
      )}

      {activeTab === "cfd" && (
        <AeroCfdView
          theme={theme}
          externalGeometry={cfdGeometry}
          onImportFromSizer={() => {
            void handleSendToCfd();
          }}
        />
      )}

      {activeTab === "heritage" && (
        <HeritageView
          vehicles={vehicles}
          engines={engines}
          unitSystem={unitSystem}
          currencyYear={currencyYear}
          onInspectField={setInspector}
          onAddCustomEngine={(eng) => {
            setEngines((prev) => [eng, ...prev]);
            setConfig((prev) => ({
              ...prev,
              custom_engines: [...prev.custom_engines, eng],
            }));
          }}
          onSelectVehicleAsPreset={(veh) => {
            setConfig((prev) => ({
              ...prev,
              name: veh.name.value,
              payload_mass_kg: Math.max(50, veh.payload_leo_kg.value),
              core_diameter_m: Math.max(0.5, veh.core_diameter_m.value),
            }));
            setActiveTab("studio");
          }}
        />
      )}

      {activeTab === "trade" && (
        <ScaleAndTradeView
          config={config}
          result={sizingResult}
          vehicles={vehicles}
          unitSystem={unitSystem}
          currencyYear={currencyYear}
          theme={theme}
        />
      )}

      <OrbitGuideModal
        open={orbitOpen}
        onClose={() => setOrbitOpen(false)}
        onSelectRegime={(perigeeKm, apogeeKm, ecc, incDeg) => {
          setConfig((prev) => ({
            ...prev,
            orbit: {
              ...prev.orbit,
              preset: "custom",
              altitude_m: perigeeKm * 1000,
              perigee_altitude_m: perigeeKm * 1000,
              apogee_altitude_m: apogeeKm * 1000,
              eccentricity: ecc,
              inclination_deg: incDeg,
            },
          }));
        }}
      />

      <QuickGuideModal
        open={helpOpen}
        onClose={() => setHelpOpen(false)}
        onLoadTutorial={(id) => {
          handlePresetChange(id);
          setActiveTab("studio");
        }}
      />

      <ProvenanceModal target={inspector} onClose={() => setInspector(null)} />
    </AppShell>
  );
}
