import type { CSSProperties } from "react";

export interface ChartThemePalette {
  bg: string;
  surface: string;
  grid: string;
  axis: string;
  text: string;
  muted: string;
  accent: string;
  secondary: string;
  success: string;
  warning: string;
  danger: string;
  series: string[];
  viewportBg: number;
  viewportGridMajor: number;
  viewportGridMinor: number;
}

const DARK_PALETTE: ChartThemePalette = {
  bg: "#0b0f17",
  surface: "#131924",
  grid: "#243044",
  axis: "#64748b",
  text: "#f1f5f9",
  muted: "#94a3b8",
  accent: "#38bdf8",
  secondary: "#a78bfa",
  success: "#22c55e",
  warning: "#f59e0b",
  danger: "#ef4444",
  series: ["#38bdf8", "#22c55e", "#f59e0b", "#a78bfa", "#fb7185", "#2dd4bf", "#facc15"],
  viewportBg: 0x0b0f17,
  viewportGridMajor: 0x334155,
  viewportGridMinor: 0x1e293b,
};

const LIGHT_PALETTE: ChartThemePalette = {
  bg: "#f4f6f9",
  surface: "#ffffff",
  grid: "#cbd5e1",
  axis: "#64748b",
  text: "#0f172a",
  muted: "#475569",
  accent: "#1d4ed8",
  secondary: "#7c3aed",
  success: "#15803d",
  warning: "#b45309",
  danger: "#b91c1c",
  series: ["#1d4ed8", "#15803d", "#b45309", "#7c3aed", "#be123c", "#0f766e", "#a16207"],
  viewportBg: 0xf4f6f9,
  viewportGridMajor: 0x94a3b8,
  viewportGridMinor: 0xe2e8f0,
};

export function getChartPalette(theme: "dark" | "light"): ChartThemePalette {
  return theme === "light" ? LIGHT_PALETTE : DARK_PALETTE;
}

export function cpScalarRgb(tNorm: number): [number, number, number] {
  const clamped = Math.max(0, Math.min(1, tNorm));
  if (clamped < 0.25) {
    const frac = clamped / 0.25;
    const green = 0.25 + 0.55 * frac;
    return [0.1, green, 0.92];
  }
  if (clamped < 0.5) {
    const frac = (clamped - 0.25) / 0.25;
    const red = 0.1 + 0.2 * frac;
    const green = 0.8 + 0.1 * frac;
    const blue = 0.92 - 0.62 * frac;
    return [red, green, blue];
  }
  if (clamped < 0.75) {
    const frac = (clamped - 0.5) / 0.25;
    const red = 0.3 + 0.65 * frac;
    const green = 0.9 - 0.15 * frac;
    const blue = 0.3 - 0.2 * frac;
    return [red, green, blue];
  }
  const frac = (clamped - 0.75) / 0.25;
  const green = 0.75 - 0.58 * frac;
  return [0.95, green, 0.1];
}

export const APP_STYLES: Record<string, CSSProperties> = {
  pageStack: {
    display: "flex",
    flexDirection: "column",
    gap: "var(--sp-4)",
  },
  headerStrip: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "var(--sp-3)",
    flexWrap: "wrap",
  },
  navGroup: {
    display: "flex",
    alignItems: "center",
    gap: "0.35rem",
    flexWrap: "wrap",
    background: "var(--ui-surface-2)",
    border: "1px solid var(--ui-border)",
    borderRadius: "var(--ui-radius)",
    padding: "0.25rem",
  },
  tabBtn: {
    minHeight: "var(--ctl-min)",
    padding: "0 0.85rem",
    borderRadius: "calc(var(--ui-radius) - 2px)",
    border: "1px solid transparent",
    background: "transparent",
    color: "var(--ui-text)",
    fontSize: "0.875rem",
    fontWeight: 500,
    cursor: "pointer",
    display: "inline-flex",
    alignItems: "center",
    gap: "0.4rem",
    whiteSpace: "nowrap",
  },
  tabBtnActive: {
    minHeight: "var(--ctl-min)",
    padding: "0 0.85rem",
    borderRadius: "calc(var(--ui-radius) - 2px)",
    border: "1px solid var(--ui-accent)",
    background: "var(--ui-accent)",
    color: "var(--ui-accent-text)",
    fontSize: "0.875rem",
    fontWeight: 600,
    cursor: "pointer",
    display: "inline-flex",
    alignItems: "center",
    gap: "0.4rem",
    whiteSpace: "nowrap",
  },
  primaryBtn: {
    minHeight: "var(--ctl-min)",
    padding: "0 1rem",
    borderRadius: "var(--ui-radius)",
    border: "1px solid var(--ui-accent)",
    background: "var(--ui-accent)",
    color: "var(--ui-accent-text)",
    fontSize: "0.875rem",
    fontWeight: 600,
    cursor: "pointer",
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    gap: "0.45rem",
    whiteSpace: "nowrap",
  },
  secondaryBtn: {
    minHeight: "var(--ctl-min)",
    padding: "0 0.85rem",
    borderRadius: "var(--ui-radius)",
    border: "1px solid var(--ui-border)",
    background: "var(--ui-surface)",
    color: "var(--ui-text)",
    fontSize: "0.875rem",
    fontWeight: 500,
    cursor: "pointer",
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    gap: "0.4rem",
    whiteSpace: "nowrap",
  },
  card: {
    background: "var(--ui-surface)",
    border: "1px solid var(--ui-border)",
    borderRadius: "var(--ui-radius-lg)",
    padding: "var(--sp-4)",
  },
  subCard: {
    background: "var(--ui-surface-2)",
    border: "1px solid var(--ui-border)",
    borderRadius: "var(--ui-radius)",
    padding: "var(--sp-3)",
  },
  kpiRow: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit, minmax(11.5rem, 1fr))",
    gap: "var(--sp-3)",
  },
  kpiTile: {
    background: "var(--ui-surface)",
    border: "1px solid var(--ui-border)",
    borderRadius: "var(--ui-radius)",
    padding: "0.75rem 0.9rem",
  },
  kpiLabel: {
    fontSize: "0.75rem",
    color: "var(--ui-muted)",
    marginBottom: "0.2rem",
  },
  kpiVal: {
    fontSize: "1.125rem",
    fontWeight: 700,
    color: "var(--ui-text)",
    fontVariantNumeric: "tabular-nums",
  },
  formGrid: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit, minmax(9.5rem, 1fr))",
    gap: "0.65rem",
  },
  fieldWrap: {
    display: "flex",
    flexDirection: "column",
    gap: "0.25rem",
  },
  fieldLabel: {
    fontSize: "0.78rem",
    fontWeight: 500,
    color: "var(--ui-muted)",
  },
  input: {
    minHeight: "var(--ctl-min)",
    width: "100%",
    padding: "0.45rem 0.65rem",
    borderRadius: "var(--ui-radius)",
    border: "1px solid var(--ui-border)",
    background: "var(--ui-bg)",
    color: "var(--ui-text)",
    fontSize: "0.875rem",
  },
  table: {
    width: "100%",
    borderCollapse: "collapse",
    fontSize: "0.84rem",
    fontVariantNumeric: "tabular-nums",
  },
  th: {
    textAlign: "left",
    padding: "0.6rem 0.65rem",
    borderBottom: "1px solid var(--ui-border)",
    color: "var(--ui-muted)",
    fontWeight: 600,
    whiteSpace: "nowrap",
  },
  td: {
    padding: "0.55rem 0.65rem",
    borderBottom: "1px solid var(--ui-border)",
    color: "var(--ui-text)",
    whiteSpace: "nowrap",
  },
  badgePass: {
    display: "inline-block",
    padding: "0.2rem 0.55rem",
    borderRadius: "999px",
    border: "1px solid var(--ui-success)",
    color: "var(--ui-success)",
    fontSize: "0.75rem",
    fontWeight: 600,
  },
  badgeWarn: {
    display: "inline-block",
    padding: "0.2rem 0.55rem",
    borderRadius: "999px",
    border: "1px solid var(--ui-danger)",
    color: "var(--ui-danger)",
    fontSize: "0.75rem",
    fontWeight: 600,
  },
  mutedText: {
    fontSize: "0.8125rem",
    color: "var(--ui-muted)",
  },
  sectionTitle: {
    fontSize: "1rem",
    fontWeight: 600,
    color: "var(--ui-text)",
    margin: 0,
  },
  optionRow: {
    display: "flex",
    alignItems: "center",
    gap: "0.5rem",
    minHeight: "36px",
  },
  viewportFrame: {
    width: "100%",
    height: "360px",
    borderRadius: "var(--ui-radius)",
    border: "1px solid var(--ui-border)",
    overflow: "hidden",
    position: "relative",
  },
  svgBaseLayout: {
    width: "100%",
    maxWidth: "320px",
    height: "auto",
    display: "block",
    margin: "0 auto",
    borderRadius: "var(--ui-radius)",
  },
  scrollBox: {
    maxHeight: "26rem",
  },
  scrollBoxTall: {
    maxHeight: "34rem",
  },
  scrollBoxShort: {
    maxHeight: "16rem",
  },
};
