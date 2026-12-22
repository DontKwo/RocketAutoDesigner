import React, { useEffect, useState } from "react";
import { RubberBandScroll, SplitPaneLayout, WheelSafeNumberInput } from "@dontkwo/astryx-ui";
import { DEFAULT_ADVANCED_MODEL_DEFAULTS, buildConstraintCheckItems } from "../config/formatters";
import { buildDesignJustificationMarkdown } from "../config/reportGenerator";
import { adjustInflationUsd, convertFromSi, convertToSi, formatValueWithUnit, unitLabel, type UnitSystem } from "../config/units";
import {
  evaluateRecoveryStrategyTrade,
  simulateTrajectory,
  solveEngineCirclePacking,
} from "../api/rocketClient";
import { s } from "../styles";
import type { ProvenanceEngine } from "../types/engine";
import type {
  BaseLayoutResult,
  RecoveryMode,
  RecoveryOptimizationReport,
  TrajectorySimulationResult,
  VehicleConfiguration,
  VehicleSizingResult,
} from "../types/sizing";
import { SvgChart } from "../components/common/SvgChart";
import { BaseLayoutSvg, VehicleSchematicSvg } from "../components/visualizers/RocketVisuals";

interface SingleConfigViewProps {
  config: VehicleConfiguration;
  onChangeConfig: (next: VehicleConfiguration) => void;
  result: VehicleSizingResult | null;
  engines: ProvenanceEngine[];
  unitSystem: UnitSystem;
  currencyYear: number;
  theme: "dark" | "light";
  onOpenOrbitGuide: () => void;
  onSendToCfd: () => void;
}

type StudioSubTab = "schematic" | "structures" | "trajectory";

const STAGE_ENG_IDS = ["studio.s1_eng", "studio.s2_eng", "studio.s3_eng"] as const;
const STAGE_REC_IDS = ["studio.s1_rec", "studio.s2_rec", "studio.s3_rec"] as const;
const STAGE_SPLIT_IDS = ["studio.s1_split", "studio.s2_split", "studio.s3_split"] as const;

interface StageSelectOption {
  value: string;
  label: string;
}

function StageSelect({
  selectId,
  label,
  ariaLabel,
  value,
  options,
  onSelect,
}: {
  selectId: string;
  label: string;
  ariaLabel: string;
  value: string;
  options: StageSelectOption[];
  onSelect: (nextValue: string) => void;
}): React.ReactElement {
  return (
    <div style={s.fieldWrap}>
      <label htmlFor={selectId} style={s.fieldLabel}>{label}</label>
      <select
        id={selectId}
        data-testid="studio.stage_select"
        aria-label={ariaLabel}
        style={s.input}
        value={value}
        onChange={(ev) => onSelect(ev.target.value)}
      >
        {options.map((opt) => (
          <option key={opt.value} value={opt.value}>{opt.label}</option>
        ))}
      </select>
    </div>
  );
}

export function SingleConfigView({
  config,
  onChangeConfig,
  result,
  engines,
  unitSystem,
  currencyYear,
  theme,
  onOpenOrbitGuide,
  onSendToCfd,
}: SingleConfigViewProps): React.ReactElement {
  const [subTab, setSubTab] = useState<StudioSubTab>("schematic");
  const [baseLayout, setBaseLayout] = useState<BaseLayoutResult | null>(null);
  const [trajectory, setTrajectory] = useState<TrajectorySimulationResult | null>(null);
  const [recReport, setRecReport] = useState<RecoveryOptimizationReport | null>(null);
  const [showTvc, setShowTvc] = useState(true);
  const [showMargin, setShowMargin] = useState(true);
  const advDefaults = config.advanced_defaults ?? DEFAULT_ADVANCED_MODEL_DEFAULTS;
  const [tvcAngleDeg, setTvcAngleDeg] = useState(advDefaults.tvc_angle_deg);

  useEffect(() => {
    if (!result || result.stages.length === 0) return;
    const s1 = result.stages[0];
    const engineSpec = engines.find((e) => e.id.value === s1.engine_id);
    const nozzleDia = engineSpec?.nozzle_diameter_m.value ?? 1.0;
    const leverArm = nozzleDia * advDefaults.gimbal_lever_arm_ratio;
    const placements = Array.from({ length: s1.engine_count }, (_, idx) => ({
      id: `${s1.engine_id}_${idx + 1}`,
      nozzle_diameter_m: nozzleDia,
      gimbal_lever_arm_m: leverArm,
      tvc_angle_deg: tvcAngleDeg,
      custom_x_m: null,
      custom_y_m: null,
      enabled: true,
    }));
    void solveEngineCirclePacking(config.core_diameter_m, placements, {
      no_touch_margin_m: advDefaults.no_touch_margin_m,
      skirt_clearance_m: advDefaults.skirt_clearance_m,
      skirt_wall_thickness_m: advDefaults.skirt_wall_thickness_m,
      default_tvc_angle_deg: tvcAngleDeg,
    })
      .then(setBaseLayout)
      .catch(() => setBaseLayout(null));
  }, [result, engines, config.core_diameter_m, tvcAngleDeg, advDefaults]);

  useEffect(() => {
    if (subTab !== "trajectory") return;
    void simulateTrajectory(config)
      .then(setTrajectory)
      .catch(() => setTrajectory(null));
    void evaluateRecoveryStrategyTrade(config)
      .then(setRecReport)
      .catch(() => setRecReport(null));
  }, [subTab, config]);

  const handleDownloadBrief = (): void => {
    if (!result) return;
    const md = buildDesignJustificationMarkdown(config, result, engines, [], unitSystem, currencyYear);
    const blob = new Blob([md], { type: "text/markdown;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = `${config.name.toLowerCase().replace(/[^a-z0-9]+/g, "_")}_brief.md`;
    anchor.click();
    URL.revokeObjectURL(url);
  };

  const updateStage = (idx: number, patch: Partial<VehicleConfiguration["stages"][number]>): void => {
    const nextStages = config.stages.map((st, i) => (i === idx ? { ...st, ...patch } : st));
    onChangeConfig({ ...config, stages: nextStages });
  };

  const constraints = result ? buildConstraintCheckItems(result, config, unitSystem) : [];
  const adjFlightCost = result
    ? adjustInflationUsd(result.cost_breakdown.reusable_flight_cost_usd, 2026, currencyYear)
    : 0;

  const leftControls = (
    <div style={s.pageStack}>
      <div style={s.card}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.5rem", marginBottom: "0.75rem" }}>
          <h2 style={s.sectionTitle}>Vehicle Configuration</h2>
          <div style={{ display: "flex", gap: "0.4rem" }}>
            <button
              id="studio.mode_2stage"
              type="button"
              style={config.stage_count === 2 ? s.tabBtnActive : s.secondaryBtn}
              onClick={() => {
                const s1 = config.stages[0];
                const s2 = config.stages[1];
                const sum = Math.max(1e-6, s1.delta_v_split_frac + s2.delta_v_split_frac);
                onChangeConfig({
                  ...config,
                  stage_count: 2,
                  stages: [
                    { ...s1, delta_v_split_frac: s1.delta_v_split_frac / sum },
                    { ...s2, delta_v_split_frac: s2.delta_v_split_frac / sum },
                  ],
                });
              }}
            >
              2-Stage
            </button>
            <button
              id="studio.mode_3stage"
              type="button"
              style={config.stage_count === 3 ? s.tabBtnActive : s.secondaryBtn}
              onClick={() => {
                const s1 = config.stages[0];
                const s2 = config.stages[1];
                const s3 = config.stages[2] ?? { ...s2, stage_number: 3, delta_v_split_frac: 0.2 };
                const s1Next = s1.delta_v_split_frac * 0.8;
                const s2Next = s2.delta_v_split_frac * 0.8;
                const s3Next = config.stages[2] ? s3.delta_v_split_frac : 0.2;
                const total = Math.max(1e-6, s1Next + s2Next + s3Next);
                onChangeConfig({
                  ...config,
                  stage_count: 3,
                  stages: [
                    { ...s1, delta_v_split_frac: s1Next / total },
                    { ...s2, delta_v_split_frac: s2Next / total },
                    { ...s3, stage_number: 3, delta_v_split_frac: s3Next / total },
                  ],
                });
              }}
            >
              3-Stage
            </button>
          </div>
        </div>

        <div style={s.formGrid}>
          <div style={s.fieldWrap}>
            <label htmlFor="studio.payload" style={s.fieldLabel}>
              Payload ({unitLabel("mass", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="studio.payload"
              ariaLabel="Payload Mass"
              value={Math.round(convertFromSi(config.payload_mass_kg, "mass", unitSystem))}
              min={10}
              onChange={(val: number) => onChangeConfig({ ...config, payload_mass_kg: convertToSi(val, "mass", unitSystem) })}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="studio.core_dia" style={s.fieldLabel}>
              Core Dia ({unitLabel("length", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="studio.core_dia"
              ariaLabel="Core Diameter"
              step={0.1}
              value={Number(convertFromSi(config.core_diameter_m, "length", unitSystem).toFixed(2))}
              min={0.3}
              onChange={(val: number) => onChangeConfig({ ...config, core_diameter_m: convertToSi(val, "length", unitSystem) })}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="studio.reuses" style={s.fieldLabel}>
              Expected Reuses
            </label>
            <WheelSafeNumberInput
              id="studio.reuses"
              ariaLabel="Expected Reuses"
              value={config.expected_reuses}
              min={1}
              max={100}
              onChange={(val: number) => onChangeConfig({ ...config, expected_reuses: Math.max(1, Math.round(val)) })}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="studio.margin" style={s.fieldLabel}>
              Mass Margin (%)
            </label>
            <WheelSafeNumberInput
              id="studio.margin"
              ariaLabel="Mass Margin Percent"
              step={0.5}
              value={Number((config.mass_margin_frac * 100).toFixed(1))}
              min={0}
              max={35}
              onChange={(val: number) => onChangeConfig({ ...config, mass_margin_frac: val / 100 })}
            />
          </div>
        </div>
      </div>

      {config.stages.map((st, idx) => (
        <div key={st.stage_number} style={s.card}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: "0.65rem" }}>
            <strong>Stage {st.stage_number}</strong>
            <span style={s.mutedText}>Delta-V Share {(st.delta_v_split_frac * 100).toFixed(0)}%</span>
          </div>
          <div style={s.formGrid}>
            <StageSelect
              selectId={STAGE_ENG_IDS[idx] ?? "studio.s1_eng"}
              label="Engine"
              ariaLabel={`Stage ${st.stage_number} Engine`}
              value={st.engine_id}
              options={engines.map((eng) => ({ value: eng.id.value, label: `${eng.name.value} (${eng.propellant.value})` }))}
              onSelect={(nextVal) => updateStage(idx, { engine_id: nextVal })}
            />
            <div style={s.fieldWrap}>
              <label htmlFor={`st-${st.stage_number}-cnt`} style={s.fieldLabel}>
                Count
              </label>
              <WheelSafeNumberInput
                id={`st-${st.stage_number}-cnt`}
                ariaLabel={`Stage ${st.stage_number} Engine Count`}
                value={st.engine_count}
                min={1}
                max={33}
                onChange={(val: number) => updateStage(idx, { engine_count: Math.max(1, Math.round(val)) })}
              />
            </div>
            <StageSelect
              selectId={STAGE_REC_IDS[idx] ?? "studio.s1_rec"}
              label="Recovery"
              ariaLabel={`Stage ${st.stage_number} Recovery Mode`}
              value={st.recovery_mode}
              options={[
                { value: "expendable", label: "Expendable" },
                { value: "downrange_landing_asds", label: "Downrange ASDS" },
                { value: "return_to_launch_site_rtls", label: "RTLS Propulsive" },
                { value: "parachute_mid_air_catch", label: "Parachute / Catch" },
              ]}
              onSelect={(nextVal) => updateStage(idx, { recovery_mode: nextVal as RecoveryMode })}
            />
            <div style={s.fieldWrap}>
              <label htmlFor={STAGE_SPLIT_IDS[idx] ?? "studio.s1_split"} style={s.fieldLabel}>
                Delta-V Split (%)
              </label>
              <WheelSafeNumberInput
                id={STAGE_SPLIT_IDS[idx] ?? "studio.s1_split"}
                ariaLabel={`Stage ${st.stage_number} Delta-V Split`}
                step={1}
                value={Math.round(st.delta_v_split_frac * 100)}
                min={5}
                max={95}
                onChange={(val: number) => updateStage(idx, { delta_v_split_frac: val / 100 })}
              />
            </div>
          </div>
        </div>
      ))}
    </div>
  );

  const rightWorkspace = (
    <div style={s.pageStack}>
      <div style={s.headerStrip}>
        <div style={s.navGroup}>
          {(
            [
              { id: "schematic", label: "Schematic & Layout" },
              { id: "structures", label: "Structures & Checks" },
              { id: "trajectory", label: "Trajectory & Recovery" },
            ] as const
          ).map((item) => (
            <button
              key={item.id}
              id={`studio.subtab_${item.id}`}
              data-testid="studio.subtab"
              type="button"
              style={subTab === item.id ? s.tabBtnActive : s.tabBtn}
              onClick={() => setSubTab(item.id)}
            >
              {item.label}
            </button>
          ))}
        </div>

        <div style={{ display: "flex", gap: "0.5rem", flexWrap: "wrap" }}>
          <button id="studio.orbit_guide" type="button" style={s.secondaryBtn} onClick={onOpenOrbitGuide}>
            Orbit Guide
          </button>
          <button id="studio.export_brief" type="button" style={s.secondaryBtn} onClick={handleDownloadBrief} disabled={!result}>
            Export Brief
          </button>
          <button
            id="studio.send_to_cfd"
            data-testid="studio.send_to_cfd"
            type="button"
            style={s.primaryBtn}
            disabled={!result}
            onClick={onSendToCfd}
          >
            Analyze in Aero &amp; CFD
          </button>
        </div>
      </div>

      {result && (
        <div style={s.kpiRow}>
          <div style={s.kpiTile}>
            <div style={s.kpiLabel}>Gross Liftoff Mass</div>
            <div style={s.kpiVal}>{formatValueWithUnit(result.glow_kg, "mass", unitSystem, 0)}</div>
          </div>
          <div style={s.kpiTile}>
            <div style={s.kpiLabel}>Total Dry Mass</div>
            <div style={s.kpiVal}>{formatValueWithUnit(result.total_dry_mass_kg, "mass", unitSystem, 0)}</div>
          </div>
          <div style={s.kpiTile}>
            <div style={s.kpiLabel}>Flight Cost ({currencyYear})</div>
            <div style={s.kpiVal}>{formatValueWithUnit(adjFlightCost, "cost", unitSystem, 1)}</div>
          </div>
          <div style={s.kpiTile}>
            <div style={s.kpiLabel}>Liftoff T/W0</div>
            <div style={s.kpiVal}>{result.liftoff_tw0.toFixed(2)}</div>
          </div>
        </div>
      )}

      {subTab === "schematic" && result && (
        <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(20rem, 1fr))", gap: "var(--sp-4)" }}>
          <div style={s.card}>
            <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>Dimensioned Vehicle Schematic</h3>
            <VehicleSchematicSvg config={config} result={result} unitSystem={unitSystem} theme={theme} />
          </div>

          <div style={s.card}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.5rem", flexWrap: "wrap", marginBottom: "0.65rem" }}>
              <h3 style={s.sectionTitle}>2D Engine Base Layout</h3>
              <div style={{ display: "flex", gap: "0.4rem", flexWrap: "wrap" }}>
                <button id="studio.toggle_tvc" type="button" style={showTvc ? s.tabBtnActive : s.secondaryBtn} onClick={() => setShowTvc((v) => !v)}>
                  TVC
                </button>
                <button id="studio.toggle_margin" type="button" style={showMargin ? s.tabBtnActive : s.secondaryBtn} onClick={() => setShowMargin((v) => !v)}>
                  Margin
                </button>
              </div>
            </div>
            {baseLayout && (
              <>
                <BaseLayoutSvg layout={baseLayout} unitSystem={unitSystem} theme={theme} showTvc={showTvc} showMargin={showMargin} />
                <div style={{ ...s.formGrid, marginTop: "0.75rem" }}>
                  <div style={s.fieldWrap}>
                    <label htmlFor="studio.tvc_deg" style={s.fieldLabel}>TVC Gimbal (deg)</label>
                    <WheelSafeNumberInput
                      id="studio.tvc_deg"
                      ariaLabel="TVC Gimbal Angle Degrees"
                      step={0.5}
                      value={tvcAngleDeg}
                      min={0}
                      max={15}
                      onChange={setTvcAngleDeg}
                    />
                  </div>
                  <div style={s.subCard}>
                    <div style={s.kpiLabel}>Base Clearance Margin</div>
                    <strong>{formatValueWithUnit(baseLayout.clearance_margin_m, "length", unitSystem, 2)} ({baseLayout.fits ? "Fits" : "Over Skirt"})</strong>
                  </div>
                </div>
              </>
            )}
          </div>
        </div>
      )}

      {subTab === "structures" && result && (
        <div style={s.pageStack}>
          <div style={s.card}>
            <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>Flight Feasibility &amp; Envelope Checks</h3>
            <div className="ui-rubber-scroll" style={s.scrollBox}>
              <RubberBandScroll>
                <table style={s.table}>
                  <thead>
                    <tr>
                      <th style={s.th}>Check</th>
                      <th style={s.th}>Actual</th>
                      <th style={s.th}>Target Limit</th>
                      <th style={s.th}>Status</th>
                    </tr>
                  </thead>
                  <tbody>
                    {constraints.map((chk) => (
                      <tr key={chk.id}>
                        <td style={s.td}>{chk.label}</td>
                        <td style={s.td}>{chk.actualStr}</td>
                        <td style={s.td}>{chk.limitStr}</td>
                        <td style={s.td}>
                          <span style={chk.passed ? s.badgePass : s.badgeWarn}>{chk.passed ? "Pass" : "Violation"}</span>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </RubberBandScroll>
            </div>
          </div>

          <div style={s.card}>
            <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>Stage Mass &amp; Propulsion Breakdown</h3>
            <div className="ui-rubber-scroll" style={s.scrollBox}>
              <RubberBandScroll>
                <table style={s.table}>
                  <thead>
                    <tr>
                      <th style={s.th}>Stage</th>
                      <th style={s.th}>Propellant Mass</th>
                      <th style={s.th}>Inert Mass</th>
                      <th style={s.th}>Prop Fraction</th>
                      <th style={s.th}>Burn Time</th>
                      <th style={s.th}>Delta-V</th>
                    </tr>
                  </thead>
                  <tbody>
                    {result.stages.map((st) => (
                      <tr key={st.stage_number}>
                        <td style={s.td}>Stage {st.stage_number} ({st.engine_count}x {st.engine_name})</td>
                        <td style={s.td}>{formatValueWithUnit(st.propellant_mass_kg, "mass", unitSystem, 0)}</td>
                        <td style={s.td}>{formatValueWithUnit(st.inert_mass_kg, "mass", unitSystem, 0)}</td>
                        <td style={s.td}>{(st.propellant_mass_fraction * 100).toFixed(2)}%</td>
                        <td style={s.td}>{st.burn_time_s.toFixed(1)} s</td>
                        <td style={s.td}>{formatValueWithUnit(st.delta_v_delivered_m_s, "velocity", unitSystem, 0)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </RubberBandScroll>
            </div>
          </div>
        </div>
      )}

      {subTab === "trajectory" && (
        <div style={s.pageStack}>
          {trajectory && (
            <div style={s.card}>
              <SvgChart
                title={`Ascent Trajectory (Max-Q: ${(trajectory.max_q_pa / 1000).toFixed(1)} kPa, Peak ${trajectory.peak_accel_g.toFixed(2)} g)`}
                xLabel="Mission Elapsed Time (s)"
                yLabel={`Altitude (${unitLabel("altitude", unitSystem)})`}
                series={[
                  {
                    name: "Altitude",
                    points: trajectory.points.map((pt) => ({
                      x: pt.time_s,
                      y: convertFromSi(pt.altitude_m, "altitude", unitSystem),
                    })),
                  },
                ]}
                theme={theme}
              />
            </div>
          )}

          {recReport && (
            <div style={s.card}>
              <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>
                Recovery Trade Study (Recommended: {recReport.recommended_id})
              </h3>
              <div className="ui-rubber-scroll" style={s.scrollBox}>
                <RubberBandScroll>
                  <table style={s.table}>
                    <thead>
                      <tr>
                        <th style={s.th}>Architecture</th>
                        <th style={s.th}>GLOW</th>
                        <th style={s.th}>Flight Cost</th>
                        <th style={s.th}>Break-Even Flights</th>
                        <th style={s.th}>Net Savings</th>
                      </tr>
                    </thead>
                    <tbody>
                      {recReport.candidates.map((cand) => (
                        <tr key={cand.id}>
                          <td style={s.td}>{cand.label}</td>
                          <td style={s.td}>{formatValueWithUnit(cand.glow_kg, "mass", unitSystem, 0)}</td>
                          <td style={s.td}>{formatValueWithUnit(adjustInflationUsd(cand.cost_per_flight_usd, 2026, currencyYear), "cost", unitSystem, 1)}</td>
                          <td style={s.td}>{cand.breakeven_flights ?? "--"}</td>
                          <td style={s.td}>{formatValueWithUnit(adjustInflationUsd(cand.net_campaign_savings_usd, 2026, currencyYear), "cost", unitSystem, 1)}</td>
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

  return <SplitPaneLayout primary={leftControls} secondary={rightWorkspace} />;
}
