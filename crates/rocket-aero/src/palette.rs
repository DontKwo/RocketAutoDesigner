pub struct SvgThemePalette {
    pub bg: &'static str,
    pub stroke: &'static str,
    pub axis: &'static str,
    pub text: &'static str,
}

pub const DARK_SVG_PALETTE: SvgThemePalette = SvgThemePalette {
    bg: "#0d1322",
    stroke: "#38bdf8",
    axis: "#475569",
    text: "#e2e8f0",
};

pub const LIGHT_SVG_PALETTE: SvgThemePalette = SvgThemePalette {
    bg: "#f8fafc",
    stroke: "#0284c7",
    axis: "#94a3b8",
    text: "#0f172a",
};
