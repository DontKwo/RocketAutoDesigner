import React, { useMemo, useState } from "react";
import { EmptyState, RubberBandScroll, SplitPaneLayout, WheelSafeNumberInput } from "@dontkwo/astryx-ui";
import { adjustInflationUsd, convertFromSi, convertToSi, formatValueWithUnit, unitLabel, type UnitSystem } from "../config/units";
import { runCombinatorialSizing } from "../api/rocketClient";
import { computeEllipticalOrbitMetrics } from "../config/presets";
import { s } from "../styles";
import type {
  OptimizationStrategy,
  SizingRequest,
  SizingSweepResponse,
  VehicleConfiguration,
  VehicleSizingResult,
} from "../types/sizing";
import { SvgChart } from "../components/common/SvgChart";

interface OptimizationViewProps {
  config: VehicleConfiguration;
  onChangeConfig: (next: VehicleConfiguration) => void;
  sweep: SizingSweepResponse | null;
  onChangeSweep: (next: SizingSweepResponse | null) => void;
  unitSystem: UnitSystem;
  currencyYear: number;
  theme: "dark" | "light";
  onOpenOrbitGuide: () => void;
  onInspectCandidate: (result: VehicleSizingResult) => void;
}

export function OptimizationView({
  config,
  onChangeConfig,
  sweep,
  onChangeSweep,
  unitSystem,
  currencyYear,
  theme,
  onOpenOrbitGuide,
  onInspectCandidate,
}: OptimizationViewProps): React.ReactElement {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [strategy, setStrategy] = useState<OptimizationStrategy>("minimize_cost");
  const [dvGridSteps, setDvGridSteps] = useState(5);
  const [include3Stage, setInclude3Stage] = useState(true);
  const [includeBoosters, setIncludeBoosters] = useState(true);

  const orbitMetrics = useMemo(() => computeEllipticalOrbitMetrics(config.orbit), [config.orbit]);

  const handleRunSearch = async (): Promise<void> => {
    setBusy(true);
    setError(null);
    try {
      const req: SizingRequest = {
        base_config: config,
        strategy,
        glow_weight: 0.4,
        cost_weight: 0.5,
        dry_mass_weight: 0.1,
        allow_same_engine_stages: true,
        include_boosters: includeBoosters,
        dv_grid_steps: dvGridSteps,
        max_results: 48,
      };
      const res = await runCombinatorialSizing(req);
      onChangeSweep(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Combinatorial sizing sweep failed.");
    } finally {
      setBusy(false);
    }
  };

  const candidates = useMemo(() => {
    if (!sweep) return [];
    const seen = new Set<string>();
    const out: VehicleSizingResult[] = [];
    const groups = [sweep.best_result, ...sweep.pareto_frontier, ...sweep.top_candidates];
    for (const item of groups) {
      if (!item) continue;
      const key = `${item.glow_kg.toFixed(1)}-${item.cost_breakdown.reusable_flight_cost_usd.toFixed(0)}-${item.stages.map((st) => `${st.engine_name}${st.engine_count}`).join("+")}`;
      if (!seen.has(key)) {
        seen.add(key);
        out.push(item);
      }
    }
    return out;
  }, [sweep]);

  const paretoPoints = useMemo(
    () =>
      candidates
        .slice(0, 24)
        .map((c) => ({
          x: Math.round(convertFromSi(c.glow_kg, "mass", unitSystem)),
          y: Number((adjustInflationUsd(c.cost_breakdown.reusable_flight_cost_usd, 2026, currencyYear) / 1e6).toFixed(2)),
        }))
        .sort((a, b) => a.x - b.x),
    [candidates, unitSystem, currencyYear]
  );

  const winners = useMemo(() => {
    const out: Array<{ label: string; res: VehicleSizingResult }> = [];
    const specs: Array<{ label: string; stages: number; booster: boolean }> = [
      { label: "2-Stage Core + Upper", stages: 2, booster: false },
      { label: "2.5-Stage Core + Boosters", stages: 2, booster: true },
      ...(include3Stage
        ? [
            { label: "3-Stage Heavy Core", stages: 3, booster: false },
            { label: "3.5-Stage Super Heavy", stages: 3, booster: true },
          ]
        : []),
    ];
    for (const spec of specs) {
      const match = candidates.find(
        (c) => c.stages.length === spec.stages && (c.stages[0]?.strapon_count ?? 0) > 0 === spec.booster
      );
      if (match) out.push({ label: spec.label, res: match });
    }
    if (out.length === 0 && sweep?.best_result) {
      out.push({ label: "Best Overall Architecture", res: sweep.best_result });
    }
    return out;
  }, [candidates, include3Stage, sweep]);

  const leftControls = (
    <div style={s.pageStack}>
      <div style={s.card}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.5rem", marginBottom: "0.75rem" }}>
          <h2 style={s.sectionTitle}>Mission &amp; Envelope</h2>
          <button
            id="opt.run_search"
            data-testid="opt.run_search"
            type="button"
            style={s.primaryBtn}
            disabled={busy}
            onClick={() => {
              void handleRunSearch();
            }}
          >
            {busy ? "Searching..." : "Run Search"}
          </button>
        </div>

        <div style={s.formGrid}>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.payload_mass" style={s.fieldLabel}>
              Payload ({unitLabel("mass", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="opt.payload_mass"
              ariaLabel="Payload Mass"
              value={Math.round(convertFromSi(config.payload_mass_kg, "mass", unitSystem))}
              min={10}
              onChange={(val: number) =>
                onChangeConfig({ ...config, payload_mass_kg: convertToSi(val, "mass", unitSystem) })
              }
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.core_dia" style={s.fieldLabel}>
              Core Dia ({unitLabel("length", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="opt.core_dia"
              ariaLabel="Core Diameter"
              step={0.1}
              value={Number(convertFromSi(config.core_diameter_m, "length", unitSystem).toFixed(2))}
              min={0.3}
              onChange={(val: number) =>
                onChangeConfig({ ...config, core_diameter_m: convertToSi(val, "length", unitSystem) })
              }
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.payload_dia" style={s.fieldLabel}>
              Payload Dia ({unitLabel("length", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="opt.payload_dia"
              ariaLabel="Payload Diameter"
              step={0.1}
              value={Number(convertFromSi(config.payload_diameter_m, "length", unitSystem).toFixed(2))}
              min={0.3}
              onChange={(val: number) =>
                onChangeConfig({ ...config, payload_diameter_m: convertToSi(val, "length", unitSystem) })
              }
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.payload_len" style={s.fieldLabel}>
              Payload Len ({unitLabel("length", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="opt.payload_len"
              ariaLabel="Payload Length"
              step={0.5}
              value={Number(convertFromSi(config.payload_length_m, "length", unitSystem).toFixed(1))}
              min={0.5}
              onChange={(val: number) =>
                onChangeConfig({ ...config, payload_length_m: convertToSi(val, "length", unitSystem) })
              }
            />
          </div>
        </div>
      </div>

      <div style={s.card}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.5rem", marginBottom: "0.75rem" }}>
          <h2 style={s.sectionTitle}>Target Orbit</h2>
          <button id="opt.orbit_guide_btn" type="button" style={s.secondaryBtn} onClick={onOpenOrbitGuide}>
            Orbit Guide
          </button>
        </div>

        <div style={s.formGrid}>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.perigee" style={s.fieldLabel}>
              Perigee ({unitLabel("altitude", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="opt.perigee"
              ariaLabel="Perigee Altitude"
              value={Math.round(convertFromSi(config.orbit.perigee_altitude_m ?? config.orbit.altitude_m, "altitude", unitSystem))}
              min={80}
              onChange={(val: number) => {
                const m = convertToSi(val, "altitude", unitSystem);
                onChangeConfig({
                  ...config,
                  orbit: { ...config.orbit, preset: "custom", altitude_m: m, perigee_altitude_m: m },
                });
              }}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.apogee" style={s.fieldLabel}>
              Apogee ({unitLabel("altitude", unitSystem)})
            </label>
            <WheelSafeNumberInput
              id="opt.apogee"
              ariaLabel="Apogee Altitude"
              value={Math.round(convertFromSi(config.orbit.apogee_altitude_m ?? config.orbit.altitude_m, "altitude", unitSystem))}
              min={80}
              onChange={(val: number) => {
                const m = convertToSi(val, "altitude", unitSystem);
                onChangeConfig({
                  ...config,
                  orbit: { ...config.orbit, preset: "custom", apogee_altitude_m: m },
                });
              }}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.inclination" style={s.fieldLabel}>
              Inclination (deg)
            </label>
            <WheelSafeNumberInput
              id="opt.inclination"
              ariaLabel="Orbit Inclination"
              step={0.5}
              value={config.orbit.inclination_deg}
              min={0}
              max={180}
              onChange={(val: number) =>
                onChangeConfig({ ...config, orbit: { ...config.orbit, inclination_deg: val } })
              }
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="opt.dv_margin" style={s.fieldLabel}>
              Delta-V Margin (%)
            </label>
            <WheelSafeNumberInput
              id="opt.dv_margin"
              ariaLabel="Delta-V Margin Percent"
              step={0.5}
              value={config.orbit.dv_margin_pct ?? 0}
              min={0}
              max={25}
              onChange={(val: number) =>
                onChangeConfig({ ...config, orbit: { ...config.orbit, dv_margin_pct: val } })
              }
            />
          </div>
        </div>

        <div style={{ ...s.subCard, marginTop: "0.75rem", fontSize: "0.8125rem" }}>
          Nominal Required Delta-V: <strong>{formatValueWithUnit(orbitMetrics.nominalTotalDvMs, "velocity", unitSystem, 0)}</strong> (e = {orbitMetrics.eccentricity.toFixed(4)})
        </div>
      </div>

      <details style={s.card}>
        <summary style={{ cursor: "pointer", fontWeight: 600, fontSize: "0.95rem" }}>
          Search Architecture Options
        </summary>
        <div style={{ display: "flex", flexDirection: "column", gap: "0.5rem", marginTop: "0.75rem" }}>
          <div style={s.formGrid}>
            <div style={s.fieldWrap}>
              <label htmlFor="opt.strategy" style={s.fieldLabel}>Objective</label>
              <select
                id="opt.strategy"
                style={s.input}
                value={strategy}
                onChange={(e) => setStrategy(e.target.value as OptimizationStrategy)}
              >
                <option value="minimize_cost">Minimize Flight Cost</option>
                <option value="minimize_glow">Minimize GLOW</option>
                <option value="balanced_trade">Balanced Mass / Cost</option>
                <option value="pareto_frontier">Pareto Frontier</option>
              </select>
            </div>
            <div style={s.fieldWrap}>
              <label htmlFor="opt.dv_grid_steps" style={s.fieldLabel}>Delta-V Grid Steps</label>
              <WheelSafeNumberInput
                id="opt.dv_grid_steps"
                ariaLabel="Delta-V Grid Steps"
                value={dvGridSteps}
                min={3}
                max={12}
                onChange={(val: number) => setDvGridSteps(Math.max(3, Math.min(12, Math.round(val))))}
              />
            </div>
          </div>
          <label style={s.optionRow}>
            <input id="opt.include_3stage" type="checkbox" checked={include3Stage} onChange={(e) => setInclude3Stage(e.target.checked)} />
            <span>Include 3-Stage Configurations</span>
          </label>
          <label style={s.optionRow}>
            <input id="opt.include_boosters" type="checkbox" checked={includeBoosters} onChange={(e) => setIncludeBoosters(e.target.checked)} />
            <span>Include Strap-On Boosters (2.5 / 3.5-Stage)</span>
          </label>
        </div>
      </details>
    </div>
  );

  const rightWorkspace = (
    <div style={s.pageStack}>
      {error && (
        <div style={{ ...s.card, borderColor: "var(--ui-danger)", color: "var(--ui-danger)" }}>
          {error}
        </div>
      )}

      {!sweep ? (
        <EmptyState
          title="Multi-Architecture Launch Vehicle Search"
          hint="Configure mission payload, core diameter, and orbital target on the left, then select Run Search to evaluate heritage propulsion combinations."
          action={
            <button
              id="opt.run_search_empty"
              type="button"
              style={s.primaryBtn}
              disabled={busy}
              onClick={() => {
                void handleRunSearch();
              }}
            >
              {busy ? "Running Search..." : "Run Combinatorial Search"}
            </button>
          }
        />
      ) : (
        <>
          <div style={s.kpiRow}>
            <div style={s.kpiTile}>
              <div style={s.kpiLabel}>Evaluated Combinations</div>
              <div style={s.kpiVal}>{sweep.evaluated_count.toLocaleString()}</div>
            </div>
            <div style={s.kpiTile}>
              <div style={s.kpiLabel}>Feasible Designs</div>
              <div style={s.kpiVal}>{sweep.feasible_count.toLocaleString()}</div>
            </div>
            <div style={s.kpiTile}>
              <div style={s.kpiLabel}>Search Time</div>
              <div style={s.kpiVal}>{sweep.solver_elapsed_ms.toFixed(0)} ms</div>
            </div>
            <div style={s.kpiTile}>
              <div style={s.kpiLabel}>Lowest GLOW Winner</div>
              <div style={s.kpiVal}>
                {winners[0]?.res ? formatValueWithUnit(winners[0].res.glow_kg, "mass", unitSystem, 0) : "--"}
              </div>
            </div>
          </div>

          <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(17rem, 1fr))", gap: "var(--sp-3)" }}>
            {winners.map((win) => {
              const res = win.res;
              if (!res) return null;
              const adjCost = adjustInflationUsd(res.cost_breakdown.reusable_flight_cost_usd, 2026, currencyYear);
              return (
                <div key={win.label} style={s.card}>
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: "0.5rem" }}>
                    <strong>{win.label}</strong>
                    <span style={res.feasible ? s.badgePass : s.badgeWarn}>
                      {res.feasible ? "Feasible" : "Violations"}
                    </span>
                  </div>
                  <div style={s.formGrid}>
                    <div>
                      <div style={s.kpiLabel}>GLOW</div>
                      <strong>{formatValueWithUnit(res.glow_kg, "mass", unitSystem, 0)}</strong>
                    </div>
                    <div>
                      <div style={s.kpiLabel}>Flight Cost</div>
                      <strong>{formatValueWithUnit(adjCost, "cost", unitSystem, 1)}</strong>
                    </div>
                    <div>
                      <div style={s.kpiLabel}>T/W0 | PL %</div>
                      <strong>{res.liftoff_tw0.toFixed(2)} | {(res.payload_fraction * 100).toFixed(2)}%</strong>
                    </div>
                    <div>
                      <div style={s.kpiLabel}>Stack Height</div>
                      <strong>{formatValueWithUnit(res.total_height_m, "length", unitSystem, 1)}</strong>
                    </div>
                  </div>
                  <div style={{ ...s.mutedText, margin: "0.65rem 0" }}>
                    {res.stages.map((st) => `S${st.stage_number}: ${st.engine_count}x ${st.engine_name}`).join(" | ")}
                  </div>
                  <button
                    id={`opt.open_winner_${win.res.stages.length}`}
                    data-testid="opt.open_winner"
                    type="button"
                    style={s.primaryBtn}
                    onClick={() => onInspectCandidate(res)}
                  >
                    Open in Studio
                  </button>
                </div>
              );
            })}
          </div>

          {paretoPoints.length >= 2 && (
            <div style={s.card}>
              <SvgChart
                title="Pareto Frontier: Flight Cost ($M) vs Gross Liftoff Mass"
                xLabel={`GLOW (${unitLabel("mass", unitSystem)})`}
                yLabel={`Cost ($M ${currencyYear})`}
                series={[{ name: "Feasible Designs", points: paretoPoints }]}
                theme={theme}
              />
            </div>
          )}

          <div style={s.card}>
            <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>Top Ranked Candidates</h3>
            <div className="ui-rubber-scroll" style={s.scrollBox}>
              <RubberBandScroll>
                <table style={s.table}>
                <thead>
                  <tr>
                    <th style={s.th}>Stages</th>
                    <th style={s.th}>GLOW</th>
                    <th style={s.th}>Flight Cost</th>
                    <th style={s.th}>T/W0</th>
                    <th style={s.th}>PL %</th>
                    <th style={s.th}>Status</th>
                    <th style={s.th}>Action</th>
                  </tr>
                </thead>
                <tbody>
                  {candidates.slice(0, 20).map((cand, idx) => {
                    const adj = adjustInflationUsd(cand.cost_breakdown.reusable_flight_cost_usd, 2026, currencyYear);
                    return (
                      <tr key={idx}>
                        <td style={s.td}>{cand.stages.map((st) => `${st.engine_count}x ${st.engine_name}`).join(" / ")}</td>
                        <td style={s.td}>{formatValueWithUnit(cand.glow_kg, "mass", unitSystem, 0)}</td>
                        <td style={s.td}>{formatValueWithUnit(adj, "cost", unitSystem, 1)}</td>
                        <td style={s.td}>{cand.liftoff_tw0.toFixed(2)}</td>
                        <td style={s.td}>{(cand.payload_fraction * 100).toFixed(2)}%</td>
                        <td style={s.td}>
                          <span style={cand.feasible ? s.badgePass : s.badgeWarn}>{cand.feasible ? "Feasible" : "Check"}</span>
                        </td>
                        <td style={s.td}>
                          <button
                            id={`opt.inspect_row_${idx}`}
                            data-testid="opt.inspect_row"
                            type="button"
                            style={s.secondaryBtn}
                            onClick={() => onInspectCandidate(cand)}
                          >
                            Inspect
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
        </>
      )}
    </div>
  );

  return <SplitPaneLayout primary={leftControls} secondary={rightWorkspace} />;
}
