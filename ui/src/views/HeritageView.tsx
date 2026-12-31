import React, { useEffect, useMemo, useState } from "react";
import { RubberBandScroll, WheelSafeNumberInput } from "@dontkwo/astryx-ui";
import { adjustInflationUsd, formatValueWithUnit, type UnitSystem } from "../config/units";
import { scaleRubberEngine, validateHeritageModels } from "../api/rocketClient";
import { s } from "../styles";
import type { ProvenanceEngine } from "../types/engine";
import type { InspectorTarget } from "../types/provenance";
import type { HeritageValidationSummary } from "../types/sizing";
import type { ProvenanceVehicle } from "../types/vehicle";

interface HeritageViewProps {
  vehicles: ProvenanceVehicle[];
  engines: ProvenanceEngine[];
  unitSystem: UnitSystem;
  currencyYear: number;
  onInspectField: (target: InspectorTarget) => void;
  onAddCustomEngine: (eng: ProvenanceEngine) => void;
  onSelectVehicleAsPreset: (veh: ProvenanceVehicle) => void;
}

type HeritageSubTab = "vehicles" | "engines" | "validation";

export function HeritageView({
  vehicles,
  engines,
  unitSystem,
  currencyYear,
  onInspectField,
  onAddCustomEngine,
  onSelectVehicleAsPreset,
}: HeritageViewProps): React.ReactElement {
  const [subTab, setSubTab] = useState<HeritageSubTab>("vehicles");
  const [query, setQuery] = useState("");
  const [useCalibration, setUseCalibration] = useState(true);
  const [validation, setValidation] = useState<HeritageValidationSummary | null>(null);

  const [rubberRefId, setRubberRefId] = useState("merlin_1d");
  const [targetThrustKn, setTargetThrustKn] = useState(1200);
  const [rubberPcBar, setRubberPcBar] = useState(110);
  const [scaledPreview, setScaledPreview] = useState<ProvenanceEngine | null>(null);

  useEffect(() => {
    if (subTab !== "validation") return;
    void validateHeritageModels(useCalibration).then(setValidation).catch(() => setValidation(null));
  }, [subTab, useCalibration]);

  const filteredVehicles = useMemo(() => {
    const q = query.trim().toLowerCase();
    return vehicles.filter(
      (v) =>
        !q ||
        v.name.value.toLowerCase().includes(q) ||
        v.manufacturer.value.toLowerCase().includes(q) ||
        v.country.value.toLowerCase().includes(q)
    );
  }, [vehicles, query]);

  const filteredEngines = useMemo(() => {
    const q = query.trim().toLowerCase();
    return engines.filter(
      (e) =>
        !q ||
        e.name.value.toLowerCase().includes(q) ||
        e.manufacturer.value.toLowerCase().includes(q) ||
        e.propellant.value.toLowerCase().includes(q)
    );
  }, [engines, query]);

  const liquidEngines = useMemo(() => engines.filter((e) => e.propulsion_type.value === "liquid"), [engines]);

  const handleScaleRubber = async (): Promise<void> => {
    const base = engines.find((e) => e.id.value === rubberRefId);
    if (!base) return;
    const scaled = await scaleRubberEngine(base, targetThrustKn * 1000, rubberPcBar);
    setScaledPreview(scaled);
  };

  return (
    <div style={s.pageStack}>
      <div style={s.headerStrip}>
        <div style={s.navGroup}>
          <button id="heritage.tab_vehicles" type="button" style={subTab === "vehicles" ? s.tabBtnActive : s.tabBtn} onClick={() => setSubTab("vehicles")}>
            Vehicles ({vehicles.length})
          </button>
          <button id="heritage.tab_engines" type="button" style={subTab === "engines" ? s.tabBtnActive : s.tabBtn} onClick={() => setSubTab("engines")}>
            Engines ({engines.length})
          </button>
          <button id="heritage.tab_validation" type="button" style={subTab === "validation" ? s.tabBtnActive : s.tabBtn} onClick={() => setSubTab("validation")}>
            Model Validation
          </button>
        </div>

        {subTab !== "validation" && (
          <input
            id="heritage.search_input"
            aria-label="Search heritage catalog"
            placeholder="Filter by name, manufacturer, propellant..."
            style={{ ...s.input, maxWidth: "20rem" }}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        )}
      </div>

      {subTab === "vehicles" && (
        <div style={s.card}>
          <div className="ui-rubber-scroll" style={s.scrollBoxTall}>
            <RubberBandScroll>
              <table style={s.table}>
                <thead>
                  <tr>
                    <th style={s.th}>Vehicle</th>
                    <th style={s.th}>Organization</th>
                    <th style={s.th}>LEO Payload</th>
                    <th style={s.th}>GLOW</th>
                    <th style={s.th}>Cost ({currencyYear})</th>
                    <th style={s.th}>Success</th>
                    <th style={s.th}>Action</th>
                  </tr>
                </thead>
                <tbody>
                  {filteredVehicles.map((v) => {
                    const adjCost = adjustInflationUsd(v.launch_cost_adj_usd.value, 2026, currencyYear);
                    return (
                      <tr key={v.id.value}>
                        <td style={s.td}>
                          <button
                            id={`heritage.veh_${v.id.value}`}
                            data-testid="heritage.veh_inspect"
                            type="button"
                            style={{ background: "none", border: "none", color: "var(--ui-accent)", cursor: "pointer", padding: 0, fontWeight: 600 }}
                            onClick={() => onInspectField({ entityName: v.name.value, fieldLabel: "Vehicle Name", fieldKey: "name", provenance: v.name })}
                          >
                            {v.name.value}
                          </button>
                        </td>
                        <td style={s.td}>{v.manufacturer.value} ({v.country.value})</td>
                        <td style={s.td}>
                          <button
                            id={`heritage.veh_pl_${v.id.value}`}
                            data-testid="heritage.veh_pl_inspect"
                            type="button"
                            style={{ background: "none", border: "none", color: "inherit", cursor: "pointer", padding: 0 }}
                            onClick={() => onInspectField({ entityName: v.name.value, fieldLabel: "LEO Payload", fieldKey: "payload_leo_kg", provenance: v.payload_leo_kg })}
                          >
                            {formatValueWithUnit(v.payload_leo_kg.value, "mass", unitSystem, 0)}
                          </button>
                        </td>
                        <td style={s.td}>{formatValueWithUnit(v.glow_kg.value, "mass", unitSystem, 0)}</td>
                        <td style={s.td}>{formatValueWithUnit(adjCost, "cost", unitSystem, 1)}</td>
                        <td style={s.td}>{(v.launch_success_rate.value * 100).toFixed(1)}% ({v.successful_launches.value}/{v.total_launches.value})</td>
                        <td style={s.td}>
                          <button
                            id={`heritage.seed_${v.id.value}`}
                            data-testid="heritage.seed_sizer"
                            type="button"
                            style={s.secondaryBtn}
                            onClick={() => onSelectVehicleAsPreset(v)}
                          >
                            Load into Studio
                          </button>
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </RubberBandScroll>
          </div>
        </div>
      )}

      {subTab === "engines" && (
        <div style={s.pageStack}>
          <div style={s.card}>
            <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>Parametric Rubber Engine Scaler</h3>
            <div style={s.formGrid}>
              <div style={s.fieldWrap}>
                <label htmlFor="rubber.ref" style={s.fieldLabel}>Reference Engine</label>
                <select id="rubber.ref" style={s.input} value={rubberRefId} onChange={(e) => setRubberRefId(e.target.value)}>
                  {liquidEngines.map((e) => (
                    <option key={e.id.value} value={e.id.value}>{e.name.value}</option>
                  ))}
                </select>
              </div>
              <div style={s.fieldWrap}>
                <label htmlFor="rubber.thrust" style={s.fieldLabel}>Target Vac Thrust (kN)</label>
                <WheelSafeNumberInput id="rubber.thrust" ariaLabel="Target Vacuum Thrust kN" step={50} value={targetThrustKn} min={5} onChange={setTargetThrustKn} />
              </div>
              <div style={s.fieldWrap}>
                <label htmlFor="rubber.pc" style={s.fieldLabel}>Chamber Pressure (bar)</label>
                <WheelSafeNumberInput id="rubber.pc" ariaLabel="Chamber Pressure bar" step={5} value={rubberPcBar} min={10} onChange={setRubberPcBar} />
              </div>
              <div style={{ display: "flex", alignItems: "flex-end", gap: "0.5rem" }}>
                <button id="heritage.scale_rubber" type="button" style={s.primaryBtn} onClick={() => void handleScaleRubber()}>
                  Scale Engine
                </button>
                {scaledPreview && (
                  <button
                    id="heritage.add_scaled_engine"
                    type="button"
                    style={s.secondaryBtn}
                    onClick={() => onAddCustomEngine(scaledPreview)}
                  >
                    Add {scaledPreview.name.value}
                  </button>
                )}
              </div>
            </div>
            {scaledPreview && (
              <div style={{ ...s.subCard, marginTop: "0.65rem", fontSize: "0.84rem" }}>
                Scaled Dry Mass: <strong>{formatValueWithUnit(scaledPreview.dry_mass_kg.value, "mass", unitSystem, 0)}</strong> | Vac Isp: <strong>{scaledPreview.isp_vac_s.value.toFixed(1)} s</strong> | Nozzle Dia: <strong>{formatValueWithUnit(scaledPreview.nozzle_diameter_m.value, "length", unitSystem, 2)}</strong>
              </div>
            )}
          </div>

          <div style={s.card}>
            <div className="ui-rubber-scroll" style={s.scrollBox}>
              <RubberBandScroll>
                <table style={s.table}>
                  <thead>
                    <tr>
                      <th style={s.th}>Engine</th>
                      <th style={s.th}>Propellant</th>
                      <th style={s.th}>Cycle</th>
                      <th style={s.th}>Vac Thrust</th>
                      <th style={s.th}>Vac Isp</th>
                      <th style={s.th}>Dry Mass</th>
                    </tr>
                  </thead>
                  <tbody>
                    {filteredEngines.map((eng) => (
                      <tr key={eng.id.value}>
                        <td style={s.td}>
                          <button
                            id={`heritage.eng_${eng.id.value}`}
                            data-testid="heritage.eng_inspect"
                            type="button"
                            style={{ background: "none", border: "none", color: "var(--ui-accent)", cursor: "pointer", padding: 0, fontWeight: 600 }}
                            onClick={() => onInspectField({ entityName: eng.name.value, fieldLabel: "Engine Name", fieldKey: "name", provenance: eng.name })}
                          >
                            {eng.name.value}
                          </button>
                        </td>
                        <td style={s.td}>{eng.propellant.value}</td>
                        <td style={s.td}>{eng.cycle.value}</td>
                        <td style={s.td}>{formatValueWithUnit(eng.thrust_vac_n.value, "force", unitSystem, 1)}</td>
                        <td style={s.td}>{eng.isp_vac_s.value.toFixed(1)} s</td>
                        <td style={s.td}>{formatValueWithUnit(eng.dry_mass_kg.value, "mass", unitSystem, 0)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </RubberBandScroll>
            </div>
          </div>
        </div>
      )}

      {subTab === "validation" && (
        <div style={s.pageStack}>
          <div style={s.card}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.75rem", flexWrap: "wrap" }}>
              <div>
                <h3 style={s.sectionTitle}>Historical Model Calibration &amp; Accuracy</h3>
                <div style={s.mutedText}>Median structural and cost prediction errors across flown orbital launch vehicles.</div>
              </div>
              <label style={s.optionRow}>
                <input id="heritage.use_calibration" type="checkbox" checked={useCalibration} onChange={(e) => setUseCalibration(e.target.checked)} />
                <span>Apply Organization Calibration Overrides</span>
              </label>
            </div>
            {validation && (
              <div style={{ ...s.kpiRow, marginTop: "0.75rem" }}>
                <div style={s.subCard}>
                  <div style={s.kpiLabel}>Structural Dry Mass MdAPE</div>
                  <div style={s.kpiVal}>{(validation.structural_mdape_pct ?? validation.structural_mape_pct).toFixed(1)}%</div>
                </div>
                <div style={s.subCard}>
                  <div style={s.kpiLabel}>Launch Cost MdAPE</div>
                  <div style={s.kpiVal}>{(validation.cost_mdape_pct ?? validation.cost_mape_pct).toFixed(1)}%</div>
                </div>
                <div style={s.subCard}>
                  <div style={s.kpiLabel}>Out-of-Sample Struct MAPE</div>
                  <div style={s.kpiVal}>{(validation.out_of_sample_structural_mape_pct ?? validation.structural_mape_pct).toFixed(1)}%</div>
                </div>
                <div style={s.subCard}>
                  <div style={s.kpiLabel}>Validated Vehicles</div>
                  <div style={s.kpiVal}>{validation.entries.length}</div>
                </div>
              </div>
            )}
          </div>

          {validation && (
            <div style={s.card}>
              <div className="ui-rubber-scroll" style={s.scrollBox}>
                <RubberBandScroll>
                  <table style={s.table}>
                  <thead>
                    <tr>
                      <th style={s.th}>Vehicle</th>
                      <th style={s.th}>Class</th>
                      <th style={s.th}>Actual Dry</th>
                      <th style={s.th}>Pred Dry</th>
                      <th style={s.th}>Dry Error</th>
                      <th style={s.th}>Cost Error</th>
                    </tr>
                  </thead>
                  <tbody>
                    {validation.entries.map((entry) => (
                      <tr key={entry.vehicle_id}>
                        <td style={s.td}>{entry.vehicle_name}</td>
                        <td style={s.td}>{entry.category}</td>
                        <td style={s.td}>{formatValueWithUnit(entry.actual_total_dry_kg, "mass", unitSystem, 0)}</td>
                        <td style={s.td}>{formatValueWithUnit(entry.predicted_total_dry_kg, "mass", unitSystem, 0)}</td>
                        <td style={s.td}>{entry.total_dry_error_pct.toFixed(1)}%</td>
                        <td style={s.td}>{entry.launch_cost_error_pct.toFixed(1)}%</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                </RubberBandScroll>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
