import React from "react";
import { formatValueWithUnit, type UnitSystem } from "../../config/units";
import { APP_STYLES, getChartPalette } from "../../config/theme";
import type { BaseLayoutResult, VehicleConfiguration, VehicleSizingResult } from "../../types/sizing";
import type { ProvenanceVehicle } from "../../types/vehicle";

interface SchematicProps {
  config: VehicleConfiguration;
  result: VehicleSizingResult;
  unitSystem: UnitSystem;
  theme: "dark" | "light";
  showDimensions?: boolean;
}

export function VehicleSchematicSvg({
  config,
  result,
  unitSystem,
  theme,
  showDimensions = true,
}: SchematicProps): React.ReactElement {
  const pal = getChartPalette(theme);
  const w = 360;
  const h = 420;
  const totalH = Math.max(10, result.total_height_m);
  const maxDia = Math.max(2, result.max_width_m, result.core_diameter_m);
  const scalePx = Math.min(310 / totalH, 160 / maxDia);
  const cx = w * 0.54;
  const groundY = h - 34;

  let curY = groundY;
  const stageRects: Array<{ label: string; y: number; hPx: number; wPx: number; color: string }> = [];
  result.stages.forEach((st, idx) => {
    const hPx = Math.max(18, st.stage_height_m * scalePx);
    const wPx = Math.max(14, result.core_diameter_m * scalePx);
    curY -= hPx;
    stageRects.push({
      label: `S${st.stage_number} (${st.engine_count}x)`,
      y: curY,
      hPx,
      wPx,
      color: pal.series[idx % pal.series.length],
    });
  });

  const fairingH = Math.max(24, (result.fairing.nose_length_m + result.fairing.barrel_length_m) * scalePx);
  const fairingW = Math.max(14, result.fairing.outer_diameter_m * scalePx);
  const fairingTopY = Math.max(22, curY - fairingH);
  const coreW = Math.max(14, result.core_diameter_m * scalePx);

  return (
    <svg
      viewBox={`0 0 ${w} ${h}`}
      role="img"
      aria-label={`${config.name} dimensioned schematic`}
      style={{ width: "100%", height: "auto", display: "block", background: pal.surface, borderRadius: "var(--ui-radius)" }}
    >
      <line x1="20" y1={groundY} x2={w - 20} y2={groundY} stroke={pal.axis} strokeWidth="1.5" />

      <path
        d={`M ${cx} ${fairingTopY} Q ${cx - fairingW * 0.5} ${fairingTopY + fairingH * 0.55}, ${cx - fairingW * 0.5} ${curY} L ${cx + fairingW * 0.5} ${curY} Q ${cx + fairingW * 0.5} ${fairingTopY + fairingH * 0.55}, ${cx} ${fairingTopY} Z`}
        fill={pal.grid}
        stroke={pal.accent}
        strokeWidth="1.6"
      />

      {stageRects.map((st) => (
        <g key={st.label}>
          <rect
            x={cx - st.wPx * 0.5}
            y={st.y}
            width={st.wPx}
            height={st.hPx}
            fill={st.color}
            fillOpacity="0.22"
            stroke={st.color}
            strokeWidth="1.6"
          />
          <text x={cx + st.wPx * 0.5 + 8} y={st.y + st.hPx * 0.55} fill={pal.text} fontSize="11">
            {st.label}
          </text>
        </g>
      ))}

      {config.booster_count > 0 && stageRects[0] && (
        <>
          <rect
            x={cx - coreW * 0.5 - 16}
            y={groundY - stageRects[0].hPx * 0.88}
            width="12"
            height={stageRects[0].hPx * 0.88}
            fill={pal.warning}
            fillOpacity="0.35"
            stroke={pal.warning}
          />
          <rect
            x={cx + coreW * 0.5 + 4}
            y={groundY - stageRects[0].hPx * 0.88}
            width="12"
            height={stageRects[0].hPx * 0.88}
            fill={pal.warning}
            fillOpacity="0.35"
            stroke={pal.warning}
          />
        </>
      )}

      {showDimensions && (
        <g>
          <line x1="56" y1={fairingTopY} x2="56" y2={groundY} stroke={pal.accent} strokeWidth="1.2" strokeDasharray="3 3" />
          <text x="48" y={(fairingTopY + groundY) * 0.5} fill={pal.accent} fontSize="11" textAnchor="middle" transform={`rotate(-90, 48, ${(fairingTopY + groundY) * 0.5})`}>
            H: {formatValueWithUnit(result.total_height_m, "length", unitSystem, 1)}
          </text>
          <text x={w * 0.5} y={h - 10} fill={pal.muted} fontSize="11" textAnchor="middle">
            Core Dia: {formatValueWithUnit(result.core_diameter_m, "length", unitSystem, 2)} | GLOW: {formatValueWithUnit(result.glow_kg, "mass", unitSystem, 0)}
          </text>
        </g>
      )}
    </svg>
  );
}

interface BaseLayoutSvgProps {
  layout: BaseLayoutResult;
  unitSystem: UnitSystem;
  theme: "dark" | "light";
  showTvc?: boolean;
  showMargin?: boolean;
}

export function BaseLayoutSvg({
  layout,
  unitSystem,
  theme,
  showTvc = true,
  showMargin = true,
}: BaseLayoutSvgProps): React.ReactElement {
  const pal = getChartPalette(theme);
  const size = 320;
  const cx = size * 0.5;
  const cy = size * 0.5;
  const maxDia = Math.max(layout.stage_diameter_m, layout.required_diameter_m, 1);
  const pxPerM = (size * 0.72) / maxDia;

  return (
    <svg
      viewBox={`0 0 ${size} ${size}`}
      role="img"
      aria-label="2D engine base layout"
      style={{ ...APP_STYLES.svgBaseLayout, background: pal.surface }}
    >
      <circle
        cx={cx}
        cy={cy}
        r={0.5 * layout.stage_diameter_m * pxPerM}
        fill="none"
        stroke={pal.axis}
        strokeDasharray="4 4"
        strokeWidth="1.5"
      />
      <circle
        cx={cx}
        cy={cy}
        r={0.5 * layout.usable_diameter_m * pxPerM}
        fill="none"
        stroke={pal.accent}
        strokeWidth="1.4"
      />
      {layout.placements.map((pl) => {
        const px = cx + pl.x_m * pxPerM;
        const py = cy - pl.y_m * pxPerM;
        const rNozzle = Math.max(6, pl.nozzle_radius_m * pxPerM);
        const rSwept = Math.max(rNozzle, pl.gimbal_sweep_radius_m * pxPerM);
        return (
          <g key={pl.id}>
            {showTvc && (
              <circle
                cx={px}
                cy={py}
                r={rSwept}
                fill={pal.accent}
                fillOpacity="0.10"
                stroke={pal.accent}
                strokeDasharray="2 2"
              />
            )}
            {showMargin && (
              <circle
                cx={px}
                cy={py}
                r={rSwept + 3}
                fill="none"
                stroke={pal.warning}
                strokeOpacity="0.45"
                strokeWidth="1"
              />
            )}
            <circle
              cx={px}
              cy={py}
              r={rNozzle}
              fill={pal.surface}
              stroke={layout.fits ? pal.success : pal.danger}
              strokeWidth="1.8"
            />
            <text x={px} y={py + 4} fill={pal.text} fontSize="12" textAnchor="middle">
              {pl.index + 1}
            </text>
          </g>
        );
      })}
      <text x={cx} y={size - 10} fill={pal.muted} fontSize="12" textAnchor="middle">
        Required: {formatValueWithUnit(layout.required_diameter_m, "length", unitSystem, 2)} / Limit: {formatValueWithUnit(layout.usable_diameter_m, "length", unitSystem, 2)}
      </text>
    </svg>
  );
}

interface ScaleComparisonSvgProps {
  config: VehicleConfiguration;
  result: VehicleSizingResult | null;
  referenceVehicles: ProvenanceVehicle[];
  unitSystem: UnitSystem;
  theme: "dark" | "light";
}

export function ScaleComparisonSvg({
  config,
  result,
  referenceVehicles,
  unitSystem,
  theme,
}: ScaleComparisonSvgProps): React.ReactElement {
  const pal = getChartPalette(theme);
  const w = 780;
  const h = 360;
  const items = [
    {
      name: config.name,
      heightM: result?.total_height_m ?? 60,
      diaM: result?.core_diameter_m ?? config.core_diameter_m,
      glowKg: result?.glow_kg ?? 500_000,
      active: true,
    },
    ...referenceVehicles.slice(0, 5).map((v) => ({
      name: v.name.value,
      heightM: v.total_height_m.value,
      diaM: v.core_diameter_m.value,
      glowKg: v.glow_kg.value,
      active: false,
    })),
  ];
  const maxH = Math.max(...items.map((it) => it.heightM), 20);
  const scale = 250 / maxH;
  const colW = (w - 40) / items.length;
  const baseY = h - 54;

  return (
    <svg
      id="scale_lineup.svg_diagram"
      viewBox={`0 0 ${w} ${h}`}
      role="img"
      aria-label="Vehicle scale lineup comparison"
      style={{ width: "100%", height: "auto", display: "block", background: pal.surface, borderRadius: "var(--ui-radius)" }}
    >
      <line x1="20" y1={baseY} x2={w - 20} y2={baseY} stroke={pal.axis} strokeWidth="1.5" />
      {items.map((item, idx) => {
        const cx = 20 + colW * (idx + 0.5);
        const hPx = Math.max(20, item.heightM * scale);
        const wPx = Math.max(10, Math.min(48, item.diaM * scale));
        const color = item.active ? pal.accent : pal.series[(idx + 1) % pal.series.length];
        return (
          <g key={`${item.name}-${idx}`}>
            <rect
              x={cx - wPx * 0.5}
              y={baseY - hPx}
              width={wPx}
              height={hPx}
              rx="3"
              fill={color}
              fillOpacity={item.active ? 0.35 : 0.2}
              stroke={color}
              strokeWidth="1.6"
            />
            <polygon
              points={`${cx - wPx * 0.5},${baseY - hPx} ${cx + wPx * 0.5},${baseY - hPx} ${cx},${baseY - hPx - Math.min(22, hPx * 0.25)}`}
              fill={color}
              fillOpacity="0.45"
              stroke={color}
            />
            <text x={cx} y={baseY - hPx - 28} fill={pal.muted} fontSize="12" textAnchor="middle">
              {formatValueWithUnit(item.heightM, "length", unitSystem, 1)}
            </text>
            <text x={cx} y={baseY + 18} fill={pal.text} fontSize="12" fontWeight={item.active ? "700" : "500"} textAnchor="middle">
              {item.name.length > 21 ? `${item.name.slice(0, 19)}..` : item.name}
            </text>
            <text x={cx} y={baseY + 34} fill={pal.muted} fontSize="12" textAnchor="middle">
              {formatValueWithUnit(item.glowKg, "mass", unitSystem, 0)}
            </text>
          </g>
        );
      })}
    </svg>
  );
}
