import React, { useMemo, useState } from "react";
import { RubberBandScroll, WheelSafeNumberInput } from "@dontkwo/astryx-ui";
import { adjustInflationUsd, convertFromSi, convertToSi, formatValueWithUnit, unitLabel, type UnitSystem } from "../config/units";
import { runSensitivitySweep } from "../api/rocketClient";
import { s } from "../styles";
import type { SensitivityCurveResponse, VehicleConfiguration, VehicleSizingResult } from "../types/sizing";
import type { ProvenanceVehicle } from "../types/vehicle";
import { SvgChart } from "../components/common/SvgChart";
import { ScaleComparisonSvg } from "../components/visualizers/RocketVisuals";

interface ScaleAndTradeViewProps {
  config: VehicleConfiguration;
  result: VehicleSizingResult | null;
  vehicles: ProvenanceVehicle[];
  unitSystem: UnitSystem;
  currencyYear: number;
  theme: "dark" | "light";
}

export function ScaleAndTradeView({
  config,
  result,
  vehicles,
  unitSystem,
  currencyYear,
  theme,
}: ScaleAndTradeViewProps): React.ReactElement {
  const [subTab, setSubTab] = useState<"lineup" | "trade">("lineup");
  const [selectedIds, setSelectedIds] = useState<string[]>([
    "saturn_v",
    "falcon_9",
    "sls_block_1",
    "electron",
    "new_glenn",
  ]);
  const [sweepParam, setSweepParam] = useState("payload_mass_kg");
  const [minVal, setMinVal] = useState(5000);
  const [maxVal, setMaxVal] = useState(140000);
  const [steps, setSteps] = useState(9);
  const [sweepRes, setSweepRes] = useState<SensitivityCurveResponse | null>(null);
  const [sweepBusy, setSweepBusy] = useState(false);

  const selectedVehicles = useMemo(
    () => vehicles.filter((v) => selectedIds.includes(v.id.value)),
    [vehicles, selectedIds]
  );

  const handleAutoMatch = (): void => {
    const targetPayload = config.payload_mass_kg;
    const sorted = [...vehicles]
      .sort(
        (a, b) =>
          Math.abs(a.payload_leo_kg.value - targetPayload) -
          Math.abs(b.payload_leo_kg.value - targetPayload)
      )
      .slice(0, 5);
    setSelectedIds(sorted.map((v) => v.id.value));
  };

  const handleExportSvg = (): void => {
    const svgEl = document.getElementById("scale_lineup.svg_diagram");
    if (!svgEl) return;
    const blob = new Blob([svgEl.outerHTML], { type: "image/svg+xml;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "rocket_scale_lineup.svg";
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleRunTrade = async (): Promise<void> => {
    setSweepBusy(true);
    try {
      const rMin = sweepParam === "payload_mass_kg" ? convertToSi(minVal, "mass", unitSystem) : minVal;
      const rMax = sweepParam === "payload_mass_kg" ? convertToSi(maxVal, "mass", unitSystem) : maxVal;
      const res = await runSensitivitySweep(config, sweepParam, rMin, rMax, steps);
      setSweepRes(res);
    } finally {
      setSweepBusy(false);
    }
  };

  return (
    <div style={s.pageStack}>
      <div style={s.headerStrip}>
        <div style={s.navGroup}>
          <button id="trade.tab_lineup" type="button" style={subTab === "lineup" ? s.tabBtnActive : s.tabBtn} onClick={() => setSubTab("lineup")}>
            Scale Lineup Comparison
          </button>
          <button id="trade.tab_sweep" type="button" style={subTab === "trade" ? s.tabBtnActive : s.tabBtn} onClick={() => setSubTab("trade")}>
            Trade &amp; Sensitivity Sweeps
          </button>
        </div>

        {subTab === "lineup" && (
          <div style={{ display: "flex", gap: "0.5rem" }}>
            <button id="trade.auto_match" type="button" style={s.secondaryBtn} onClick={handleAutoMatch}>
              Auto-Match Nearest
            </button>
            <button id="trade.export_svg" type="button" style={s.primaryBtn} onClick={handleExportSvg}>
              Export SVG Diagram
            </button>
          </div>
        )}
      </div>

      {subTab === "lineup" && (
        <div style={s.pageStack}>
          <div style={s.card}>
            <ScaleComparisonSvg
              config={config}
              result={result}
              referenceVehicles={selectedVehicles}
              unitSystem={unitSystem}
              theme={theme}
            />
          </div>
          <div style={s.card}>
            <div className="ui-rubber-scroll" style={s.scrollBoxShort}>
              <RubberBandScroll>
                <table style={s.table}>
                <thead>
                  <tr>
                    <th style={s.th}>Vehicle</th>
                    <th style={s.th}>Height</th>
                    <th style={s.th}>Core Dia</th>
                    <th style={s.th}>GLOW</th>
                    <th style={s.th}>LEO Payload</th>
                  </tr>
                </thead>
                <tbody>
                  {result && (
                    <tr>
                      <td style={s.td}><strong>{config.name} (Active)</strong></td>
                      <td style={s.td}>{formatValueWithUnit(result.total_height_m, "length", unitSystem, 1)}</td>
                      <td style={s.td}>{formatValueWithUnit(result.core_diameter_m, "length", unitSystem, 2)}</td>
                      <td style={s.td}>{formatValueWithUnit(result.glow_kg, "mass", unitSystem, 0)}</td>
                      <td style={s.td}>{formatValueWithUnit(result.payload_mass_kg, "mass", unitSystem, 0)}</td>
                    </tr>
                  )}
                  {selectedVehicles.map((v) => (
                    <tr key={v.id.value}>
                      <td style={s.td}>{v.name.value}</td>
                      <td style={s.td}>{formatValueWithUnit(v.total_height_m.value, "length", unitSystem, 1)}</td>
                      <td style={s.td}>{formatValueWithUnit(v.core_diameter_m.value, "length", unitSystem, 2)}</td>
                      <td style={s.td}>{formatValueWithUnit(v.glow_kg.value, "mass", unitSystem, 0)}</td>
                      <td style={s.td}>{formatValueWithUnit(v.payload_leo_kg.value, "mass", unitSystem, 0)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              </RubberBandScroll>
            </div>
          </div>
        </div>
      )}

      {subTab === "trade" && (
        <div style={s.pageStack}>
          <div style={s.card}>
            <div style={s.formGrid}>
              <div style={s.fieldWrap}>
                <label htmlFor="trade.param" style={s.fieldLabel}>Sweep Variable</label>
                <select
                  id="trade.param"
                  style={s.input}
                  value={sweepParam}
                  onChange={(e) => {
                    const p = e.target.value;
                    setSweepParam(p);
                    if (p === "payload_mass_kg") { setMinVal(5000); setMaxVal(140000); }
                    else if (p === "core_diameter_m") { setMinVal(3); setMaxVal(12); }
                    else if (p === "expected_reuses") { setMinVal(1); setMaxVal(25); }
                    else { setMinVal(0); setMaxVal(0.2); }
                  }}
                >
                  <option value="payload_mass_kg">Payload Mass ({unitLabel("mass", unitSystem)})</option>
                  <option value="core_diameter_m">Core Diameter (m)</option>
                  <option value="expected_reuses">Expected Reuses</option>
                  <option value="mass_margin_frac">Mass Growth Margin Fraction</option>
                </select>
              </div>
              <div style={s.fieldWrap}>
                <label htmlFor="trade.min" style={s.fieldLabel}>Range Min</label>
                <WheelSafeNumberInput id="trade.min" ariaLabel="Range Minimum" step={0.1} value={minVal} onChange={setMinVal} />
              </div>
              <div style={s.fieldWrap}>
                <label htmlFor="trade.max" style={s.fieldLabel}>Range Max</label>
                <WheelSafeNumberInput id="trade.max" ariaLabel="Range Maximum" step={0.1} value={maxVal} onChange={setMaxVal} />
              </div>
              <div style={s.fieldWrap}>
                <label htmlFor="trade.steps" style={s.fieldLabel}>Points</label>
                <WheelSafeNumberInput id="trade.steps" ariaLabel="Sweep Step Count" value={steps} min={3} max={25} onChange={(v: number) => setSteps(Math.round(v))} />
              </div>
              <div style={{ display: "flex", alignItems: "flex-end" }}>
                <button id="trade.run_sweep" type="button" style={s.primaryBtn} disabled={sweepBusy} onClick={() => void handleRunTrade()}>
                  {sweepBusy ? "Sweeping..." : "Run Trade Sweep"}
                </button>
              </div>
            </div>
          </div>

          {sweepRes && (
            <div style={s.card}>
              <SvgChart
                title={`Sensitivity Trade: ${sweepRes.sweep_parameter}`}
                xLabel={sweepRes.sweep_parameter}
                yLabel={`GLOW (${unitLabel("mass", unitSystem)})`}
                series={[
                  {
                    name: "GLOW",
                    points: sweepRes.points.map((pt) => ({
                      x: pt.parameter_value,
                      y: convertFromSi(pt.glow_kg, "mass", unitSystem),
                    })),
                  },
                  {
                    name: `Flight Cost ($M ${currencyYear})`,
                    points: sweepRes.points.map((pt) => ({
                      x: pt.parameter_value,
                      y: adjustInflationUsd(pt.reusable_flight_cost_usd, 2026, currencyYear) / 1e6,
                    })),
                  },
                ]}
                theme={theme}
              />
            </div>
          )}
        </div>
      )}
    </div>
  );
}
