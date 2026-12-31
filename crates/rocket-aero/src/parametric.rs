use std::collections::HashSet;

use crate::analytical::GeometryParams;
use crate::mesh::PanelMesh;

pub const DEFAULT_SEGMENTS: usize = 48;
pub const NOSECONE_SHAPES: [&str; 4] = ["conic", "ogive", "von_karman", "lv_haack"];

pub const REGION_NOSECONE: &str = "nosecone";
pub const REGION_BODY_TUBE: &str = "body_tube";
pub const REGION_FIN: &str = "fin";
pub const REGION_BOATTAIL: &str = "boattail";

const FIN_FACE_IDX: [[usize; 3]; 12] = [
    [0, 2, 1],
    [0, 3, 2],
    [4, 5, 6],
    [4, 6, 7],
    [0, 1, 5],
    [0, 5, 4],
    [1, 2, 6],
    [1, 6, 5],
    [2, 3, 7],
    [2, 7, 6],
    [3, 0, 4],
    [3, 4, 7],
];

fn quantize_vertex(pt: [f64; 3]) -> [i64; 3] {
    [
        (pt[0] * 1.0e8).round() as i64,
        (pt[1] * 1.0e8).round() as i64,
        (pt[2] * 1.0e8).round() as i64,
    ]
}

fn surface_of_revolution(
    axial: &[f64],
    radius: &[f64],
    segments: usize,
) -> (Vec<[f64; 3]>, Vec<[usize; 3]>) {
    let n_rings = axial.len();
    let mut vertices = Vec::with_capacity(n_rings * segments);
    for (ring_i, &ax) in axial.iter().enumerate() {
        let rad = radius[ring_i];
        for seg_j in 0..segments {
            let theta = 2.0 * std::f64::consts::PI * (seg_j as f64) / (segments as f64);
            vertices.push([ax, rad * theta.cos(), rad * theta.sin()]);
        }
    }

    let mut faces = Vec::new();
    for ring_i in 0..n_rings.saturating_sub(1) {
        let base_a = ring_i * segments;
        let base_b = (ring_i + 1) * segments;
        let upper_ok = radius[ring_i] > 1e-9;
        let lower_ok = radius[ring_i + 1] > 1e-9;
        for seg_j in 0..segments {
            let seg_next = (seg_j + 1) % segments;
            let a = base_a + seg_j;
            let b = base_a + seg_next;
            let c = base_b + seg_next;
            let d = base_b + seg_j;
            if upper_ok {
                faces.push([a, b, c]);
            }
            if lower_ok {
                faces.push([a, c, d]);
            }
        }
    }
    (vertices, faces)
}

fn nosecone_profile(length: f64, base_radius: f64, shape: &str, n_points: usize) -> (Vec<f64>, Vec<f64>) {
    let mut axial = Vec::with_capacity(n_points);
    let mut radii = Vec::with_capacity(n_points);
    let denom = (n_points.saturating_sub(1)).max(1) as f64;
    for idx in 0..n_points {
        let ax = length * (idx as f64) / denom;
        let rad = match shape {
            "conic" => base_radius * (ax / length),
            "ogive" => {
                let rho = (base_radius * base_radius + length * length) / (2.0 * base_radius);
                let inner = (rho * rho - (length - ax).powi(2)).max(0.0);
                inner.sqrt() + base_radius - rho
            }
            "von_karman" => {
                let cos_arg = (1.0 - 2.0 * ax / length).clamp(-1.0, 1.0);
                let theta = cos_arg.acos();
                base_radius * ((theta - (2.0 * theta).sin() / 2.0).max(0.0) / std::f64::consts::PI).sqrt()
            }
            "lv_haack" => {
                let cos_arg = (1.0 - 2.0 * ax / length).clamp(-1.0, 1.0);
                let theta = cos_arg.acos();
                let haack_term = theta - (2.0 * theta).sin() / 2.0 + (1.0 / 3.0) * theta.sin().powi(3);
                base_radius * (haack_term.max(0.0) / std::f64::consts::PI).sqrt()
            }
            _ => base_radius * (ax / length),
        };
        axial.push(ax);
        radii.push(if idx == 0 { 0.0 } else { rad.clamp(0.0, base_radius) });
    }
    (axial, radii)
}

fn append_aft_cap(vertices: &mut Vec<[f64; 3]>, faces: &mut Vec<[usize; 3]>) {
    let max_x = vertices
        .iter()
        .map(|pt| pt[0])
        .fold(f64::NEG_INFINITY, f64::max);
    let mut ring: Vec<(usize, f64)> = Vec::new();
    for (idx, pt) in vertices.iter().enumerate() {
        if (pt[0] - max_x).abs() <= 1e-9 && pt[1].hypot(pt[2]) > 1e-9 {
            ring.push((idx, pt[2].atan2(pt[1])));
        }
    }
    if ring.len() < 3 {
        return;
    }
    ring.sort_by(|lhs, rhs| lhs.1.partial_cmp(&rhs.1).unwrap_or(std::cmp::Ordering::Equal));
    let center_idx = vertices.len();
    vertices.push([max_x, 0.0, 0.0]);
    for idx in 0..ring.len() {
        let next = (idx + 1) % ring.len();
        faces.push([center_idx, ring[idx].0, ring[next].0]);
    }
}

fn rotate_x_and_translate(vertices: &mut [[f64; 3]], angle_rad: f64, tx: f64) {
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();
    for pt in vertices {
        let y = pt[1] * cos_a - pt[2] * sin_a;
        let z = pt[1] * sin_a + pt[2] * cos_a;
        pt[0] += tx;
        pt[1] = y;
        pt[2] = z;
    }
}

/// Build assembled watertight-ready rocket PanelMesh with exact parametric rings and fins.
pub fn build_parametric_rocket(params: &GeometryParams) -> Result<PanelMesh, String> {
    if !NOSECONE_SHAPES.contains(&params.nosecone_shape.as_str()) {
        return Err(format!("Unsupported nosecone shape '{}'.", params.nosecone_shape));
    }

    let (nose_ax, nose_rad) = nosecone_profile(
        params.nosecone_length,
        0.5 * params.diameter,
        &params.nosecone_shape,
        40,
    );
    let (nose_verts, nose_faces) = surface_of_revolution(&nose_ax, &nose_rad, DEFAULT_SEGMENTS);

    let radius_m = 0.5 * params.diameter;
    let (mut body_verts, mut body_faces) = surface_of_revolution(
        &[params.nosecone_length, params.nosecone_length + params.body_length],
        &[radius_m, radius_m],
        DEFAULT_SEGMENTS,
    );
    if !params.boattail_enabled {
        append_aft_cap(&mut body_verts, &mut body_faces);
    }

    let mut all_verts = Vec::new();
    let mut all_faces = Vec::new();
    let mut all_regions = Vec::new();

    let mut push_part = |verts: &[[f64; 3]], faces: &[[usize; 3]], region: &str| {
        let base_idx = all_verts.len();
        all_verts.extend_from_slice(verts);
        for f in faces {
            all_faces.push([base_idx + f[0], base_idx + f[1], base_idx + f[2]]);
            all_regions.push(region.to_string());
        }
    };

    push_part(&nose_verts, &nose_faces, REGION_NOSECONE);
    push_part(&body_verts, &body_faces, REGION_BODY_TUBE);

    let hz = 0.5 * params.fin_thickness;
    let x_tip_aft = params.fin_sweep + params.fin_tip_chord;
    let base_fin = [
        [0.0, 0.0, -hz],
        [params.fin_root_chord, 0.0, -hz],
        [x_tip_aft, params.fin_span, -hz],
        [params.fin_sweep, params.fin_span, -hz],
        [0.0, 0.0, hz],
        [params.fin_root_chord, 0.0, hz],
        [x_tip_aft, params.fin_span, hz],
        [params.fin_sweep, params.fin_span, hz],
    ];
    let fin_max_x = x_tip_aft.max(params.fin_root_chord);
    let fin_tx = params.nosecone_length + params.body_length - fin_max_x;
    for fin_i in 0..params.fin_count {
        let angle = 2.0 * std::f64::consts::PI * (fin_i as f64) / (params.fin_count as f64);
        let mut fin_verts = base_fin;
        rotate_x_and_translate(&mut fin_verts, angle, fin_tx);
        push_part(&fin_verts, &FIN_FACE_IDX, REGION_FIN);
    }

    if params.boattail_enabled && params.boattail_length > 0.0 {
        let tail_start = params.nosecone_length + params.body_length;
        let (mut tail_verts, mut tail_faces) = surface_of_revolution(
            &[tail_start, tail_start + params.boattail_length],
            &[radius_m, 0.5 * params.boattail_aft_diameter],
            DEFAULT_SEGMENTS,
        );
        append_aft_cap(&mut tail_verts, &mut tail_faces);
        push_part(&tail_verts, &tail_faces, REGION_BOATTAIL);
    }

    let mut dedup_verts = Vec::with_capacity(all_verts.len());
    let mut index_map = vec![0_usize; all_verts.len()];
    let mut coord_to_idx: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    for (idx, &pt) in all_verts.iter().enumerate() {
        let key = quantize_vertex(pt);
        if let Some(&existing) = coord_to_idx.get(&key) {
            index_map[idx] = existing;
        } else {
            let next = dedup_verts.len();
            dedup_verts.push(pt);
            coord_to_idx.insert(key, next);
            index_map[idx] = next;
        }
    }

    let mut remapped_faces = Vec::with_capacity(all_faces.len());
    let mut seen_faces: HashSet<[usize; 3]> = HashSet::new();
    let mut remapped_regions = Vec::with_capacity(all_faces.len());
    for (idx, f) in all_faces.iter().enumerate() {
        let tri = [index_map[f[0]], index_map[f[1]], index_map[f[2]]];
        if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
            continue;
        }
        let mut sorted = tri;
        sorted.sort_unstable();
        let _ = seen_faces.insert(sorted);
        remapped_faces.push(tri);
        remapped_regions.push(all_regions[idx].clone());
    }

    Ok(PanelMesh::from_parts(dedup_verts, remapped_faces, Some(remapped_regions)))
}

use crate::palette::{DARK_SVG_PALETTE, LIGHT_SVG_PALETTE};

/// Generate a crisp 2D orthographic SVG schematic wireframe & cross-section replacing Matplotlib.
pub fn build_validation_svg_profile(panel: &PanelMesh, dark: bool) -> String {
    let b = panel.bounds();
    let len = (b[1] - b[0]).max(1e-3);
    let max_yz = (b[3] - b[2]).max(b[5] - b[4]).max(1e-3);
    let pal = if dark { &DARK_SVG_PALETTE } else { &LIGHT_SVG_PALETTE };
    let bg = pal.bg;
    let stroke = pal.stroke;
    let axis_col = pal.axis;
    let text_col = pal.text;

    let mut edges = String::new();
    let step = (panel.faces.len() / 800).max(1);
    for (idx, face) in panel.faces.iter().enumerate() {
        if idx % step != 0 {
            continue;
        }
        let p0 = panel.vertices[face[0]];
        let p1 = panel.vertices[face[1]];
        let p2 = panel.vertices[face[2]];
        let map_pt = |pt: [f64; 3]| -> (f64, f64) {
            let sx = 40.0 + ((pt[0] - b[0]) / len) * 580.0;
            let sy = 140.0 - (pt[2] / max_yz) * 180.0;
            (sx, sy)
        };
        let (x0, y0) = map_pt(p0);
        let (x1, y1) = map_pt(p1);
        let (x2, y2) = map_pt(p2);
        edges.push_str(&format!(
            "<polygon points=\"{x0:.1},{y0:.1} {x1:.1},{y1:.1} {x2:.1},{y2:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-opacity=\"0.28\" stroke-width=\"0.8\"/>"
        ));
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 280\" role=\"img\" aria-label=\"2D orthographic rocket profile\">\
        <rect width=\"880\" height=\"280\" rx=\"8\" fill=\"{bg}\"/>\
        <line x1=\"32\" y1=\"140\" x2=\"630\" y2=\"140\" stroke=\"{axis_col}\" stroke-dasharray=\"4 4\" stroke-width=\"1\"/>\
        {edges}\
        <circle cx=\"755\" cy=\"140\" r=\"72\" fill=\"none\" stroke=\"{axis_col}\" stroke-dasharray=\"4 4\"/>\
        <circle cx=\"755\" cy=\"140\" r=\"28\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1.6\"/>\
        <text x=\"40\" y=\"28\" fill=\"{text_col}\" font-family=\"monospace\" font-size=\"13\">L = {len:.3} m | Span = {max_yz:.3} m | Panels = {}</text>\
        <text x=\"688\" y=\"28\" fill=\"{text_col}\" font-family=\"monospace\" font-size=\"12\">Aft Cross-Section</text>\
        </svg>",
        panel.panel_count()
    )
}
