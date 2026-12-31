import React, { useMemo } from "react";
import { getChartPalette } from "../../config/theme";

export interface ChartSeries {
  name: string;
  points: Array<{ x: number; y: number }>;
  color?: string;
}

interface SvgChartProps {
  title: string;
  xLabel: string;
  yLabel: string;
  series: ChartSeries[];
  theme: "dark" | "light";
  logY?: boolean;
  heightPx?: number;
}

function fmtTick(tickValue: number): string {
  if (tickValue === 0) return "0";
  const abs = Math.abs(tickValue);
  if (abs >= 1e6 || abs < 1e-3) return tickValue.toExponential(1);
  if (abs >= 100) return tickValue.toFixed(0);
  if (abs >= 10) return tickValue.toFixed(1);
  return tickValue.toFixed(2);
}

export function SvgChart({
  title,
  xLabel,
  yLabel,
  series,
  theme,
  logY = false,
  heightPx = 280,
}: SvgChartProps): React.ReactElement {
  const pal = getChartPalette(theme);
  const w = 720;
  const h = heightPx;
  const padL = 64;
  const padR = 24;
  const padT = 34;
  const padB = 46;
  const plotW = w - padL - padR;
  const plotH = h - padT - padB;

  const { xMin, xMax, yMin, yMax, polylines } = useMemo(() => {
    const allPts = series.flatMap((ser) => ser.points);
    if (allPts.length === 0) {
      return { xMin: 0, xMax: 1, yMin: 0, yMax: 1, polylines: [] as Array<{ name: string; color: string; d: string }> };
    }
    const xs = allPts.map((p) => p.x);
    const rawYs = allPts.map((p) => (logY ? Math.log10(Math.max(p.y, 1e-12)) : p.y));
    const minX = Math.min(...xs);
    const maxX = Math.max(...xs) === minX ? minX + 1 : Math.max(...xs);
    const minY = Math.min(...rawYs);
    const maxY = Math.max(...rawYs) === minY ? minY + 1 : Math.max(...rawYs);

    const lines = series.map((ser, sIdx) => {
      const coords = ser.points.map((pt) => {
        const yVal = logY ? Math.log10(Math.max(pt.y, 1e-12)) : pt.y;
        const sx = padL + ((pt.x - minX) / (maxX - minX)) * plotW;
        const sy = padT + (1 - (yVal - minY) / (maxY - minY)) * plotH;
        return `${sx.toFixed(1)},${sy.toFixed(1)}`;
      }).join(" ");
      return {
        name: ser.name,
        color: ser.color ?? pal.series[sIdx % pal.series.length],
        d: coords,
      };
    });
    return { xMin: minX, xMax: maxX, yMin: minY, yMax: maxY, polylines: lines };
  }, [series, logY, pal.series, plotW, plotH]);

  const yTicks = [0, 0.25, 0.5, 0.75, 1];
  const xTicks = [0, 0.25, 0.5, 0.75, 1];

  return (
    <svg
      viewBox={`0 0 ${w} ${h}`}
      role="img"
      aria-label={title}
      style={{ width: "100%", height: "auto", display: "block", background: pal.surface, borderRadius: "var(--ui-radius)" }}
    >
      <text x={padL} y={20} fill={pal.text} fontSize="13" fontWeight="600">
        {title}
      </text>

      {yTicks.map((frac) => {
        const py = padT + (1 - frac) * plotH;
        const yTickValue = yMin + frac * (yMax - yMin);
        const label = logY ? `1e${yTickValue.toFixed(0)}` : fmtTick(yTickValue);
        return (
          <g key={`y-${frac}`}>
            <line x1={padL} y1={py} x2={w - padR} y2={py} stroke={pal.grid} strokeWidth="1" />
            <text x={padL - 8} y={py + 4} fill={pal.muted} fontSize="12" textAnchor="end">
              {label}
            </text>
          </g>
        );
      })}

      {xTicks.map((frac) => {
        const px = padL + frac * plotW;
        const xTickValue = xMin + frac * (xMax - xMin);
        return (
          <g key={`x-${frac}`}>
            <line x1={px} y1={padT} x2={px} y2={h - padB} stroke={pal.grid} strokeWidth="1" />
            <text x={px} y={h - padB + 16} fill={pal.muted} fontSize="12" textAnchor="middle">
              {fmtTick(xTickValue)}
            </text>
          </g>
        );
      })}

      {polylines.map((line) => (
        <polyline
          key={line.name}
          fill="none"
          stroke={line.color}
          strokeWidth="2.2"
          strokeLinejoin="round"
          points={line.d}
        />
      ))}

      <text x={padL + plotW / 2} y={h - 8} fill={pal.muted} fontSize="11" textAnchor="middle">
        {xLabel}
      </text>
      <text
        x={16}
        y={padT + plotH / 2}
        fill={pal.muted}
        fontSize="11"
        textAnchor="middle"
        transform={`rotate(-90, 16, ${padT + plotH / 2})`}
      >
        {yLabel}
      </text>

      {polylines.length > 0 && (
        <g transform={`translate(${w - padR - 140}, ${padT + 8})`}>
          {polylines.slice(0, 6).map((line, idx) => (
            <g key={line.name} transform={`translate(0, ${idx * 15})`}>
              <line x1="0" y1="0" x2="14" y2="0" stroke={line.color} strokeWidth="2.5" />
              <text x="19" y="4" fill={pal.text} fontSize="11">
                {line.name}
              </text>
            </g>
          ))}
        </g>
      )}
    </svg>
  );
}
