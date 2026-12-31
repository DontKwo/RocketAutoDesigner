use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelMesh {
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<[usize; 3]>,
    pub centroids: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub areas: Vec<f64>,
    pub face_regions: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mesh3dPayload {
    pub positions: Vec<f64>,
    pub indices: Vec<usize>,
    pub cp_scalars: Vec<f64>,
    pub cp_range: [f64; 2],
    pub cp_source: String,
    pub axial_scalars: Vec<f64>,
    pub bounds: [f64; 6],
    pub vertex_count: usize,
    pub face_count: usize,
}

fn cross_vec(lhs: [f64; 3], rhs: [f64; 3]) -> [f64; 3] {
    [
        lhs[1] * rhs[2] - lhs[2] * rhs[1],
        lhs[2] * rhs[0] - lhs[0] * rhs[2],
        lhs[0] * rhs[1] - lhs[1] * rhs[0],
    ]
}

fn sub_vec(lhs: [f64; 3], rhs: [f64; 3]) -> [f64; 3] {
    [lhs[0] - rhs[0], lhs[1] - rhs[1], lhs[2] - rhs[2]]
}

fn vec_norm(vec: [f64; 3]) -> f64 {
    (vec[0] * vec[0] + vec[1] * vec[1] + vec[2] * vec[2]).sqrt()
}

fn percentile_sorted(sorted: &[f64], pct: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let pos = (sorted.len() as f64 - 1.0) * (pct / 100.0).clamp(0.0, 1.0);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi.min(sorted.len() - 1)] * frac
}

impl PanelMesh {
    /// Construct a PanelMesh computing face centroids, unit normals, and triangle areas.
    pub fn from_parts(
        vertices: Vec<[f64; 3]>,
        faces: Vec<[usize; 3]>,
        face_regions: Option<Vec<String>>,
    ) -> Self {
        let mut centroids = Vec::with_capacity(faces.len());
        let mut normals = Vec::with_capacity(faces.len());
        let mut areas = Vec::with_capacity(faces.len());
        for face in &faces {
            let p0 = vertices.get(face[0]).copied().unwrap_or([0.0; 3]);
            let p1 = vertices.get(face[1]).copied().unwrap_or([0.0; 3]);
            let p2 = vertices.get(face[2]).copied().unwrap_or([0.0; 3]);
            centroids.push([
                (p0[0] + p1[0] + p2[0]) / 3.0,
                (p0[1] + p1[1] + p2[1]) / 3.0,
                (p0[2] + p1[2] + p2[2]) / 3.0,
            ]);
            let cross = cross_vec(sub_vec(p1, p0), sub_vec(p2, p0));
            let mag = vec_norm(cross);
            areas.push(0.5 * mag);
            if mag > 1e-12 {
                normals.push([cross[0] / mag, cross[1] / mag, cross[2] / mag]);
            } else {
                normals.push([0.0, 0.0, 0.0]);
            }
        }
        Self {
            vertices,
            faces,
            centroids,
            normals,
            areas,
            face_regions,
        }
    }

    /// Return [xmin, xmax, ymin, ymax, zmin, zmax] bounding box extents.
    pub fn bounds(&self) -> [f64; 6] {
        if self.vertices.is_empty() {
            return [0.0; 6];
        }
        let first = self.vertices[0];
        let mut b = [first[0], first[0], first[1], first[1], first[2], first[2]];
        for pt in &self.vertices {
            b[0] = b[0].min(pt[0]);
            b[1] = b[1].max(pt[0]);
            b[2] = b[2].min(pt[1]);
            b[3] = b[3].max(pt[1]);
            b[4] = b[4].min(pt[2]);
            b[5] = b[5].max(pt[2]);
        }
        b
    }

    /// Return total wetted surface area in m^2.
    pub fn wetted_area_m2(&self) -> f64 {
        self.areas.iter().sum()
    }

    /// Compute projected frontal reference area along axis direction.
    pub fn frontal_area_m2(&self, flow_axis: [f64; 3]) -> f64 {
        let norm = vec_norm(flow_axis).max(1e-12);
        let dir = [flow_axis[0] / norm, flow_axis[1] / norm, flow_axis[2] / norm];
        let mut proj_sum = 0.0;
        for (idx, normal) in self.normals.iter().enumerate() {
            let dot = (normal[0] * dir[0] + normal[1] * dir[1] + normal[2] * dir[2]).abs();
            proj_sum += dot * self.areas[idx];
        }
        0.5 * proj_sum
    }

    /// Return triangle count.
    pub fn panel_count(&self) -> usize {
        self.faces.len()
    }
}

/// Serialize PanelMesh into Three.js Indexed BufferGeometry payload with modified-Newtonian Cp.
pub fn serialize_panel_mesh_3d(panel: &PanelMesh, max_faces: usize) -> Mesh3dPayload {
    let n_verts = panel.vertices.len();
    let mut vertex_cp_sum = vec![0.0_f64; n_verts];
    let mut vertex_counts = vec![0_usize; n_verts];
    for (idx, face) in panel.faces.iter().enumerate() {
        let windward = (-panel.normals[idx][0]).clamp(0.0, 1.0);
        let face_cp = 2.0 * windward * windward;
        for &vid in face {
            if vid < n_verts {
                vertex_cp_sum[vid] += face_cp;
                vertex_counts[vid] += 1;
            }
        }
    }
    let cp_scalars: Vec<f64> = vertex_cp_sum
        .iter()
        .zip(vertex_counts.iter())
        .map(|(sum, &cnt)| ((sum / (cnt.max(1) as f64)) * 10_000.0).round() / 10_000.0)
        .collect();

    let mut cp_sorted = cp_scalars.clone();
    cp_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let (cp_lo, mut cp_hi) = if cp_sorted.is_empty() {
        (0.0, 1.4)
    } else {
        (percentile_sorted(&cp_sorted, 2.0), percentile_sorted(&cp_sorted, 98.0))
    };
    if cp_hi - cp_lo < 1e-4 {
        cp_hi = cp_lo + 0.05;
    }

    let bounds = panel.bounds();
    let axial_span = (bounds[1] - bounds[0]).max(1e-6);
    let axial_scalars: Vec<f64> = panel
        .vertices
        .iter()
        .map(|pt| (((pt[0] - bounds[0]) / axial_span) * 10_000.0).round() / 10_000.0)
        .collect();

    let stride = (panel.faces.len() / max_faces.max(1)).max(1);
    let mut indices = Vec::new();
    let mut sampled_faces = 0_usize;
    for (idx, face) in panel.faces.iter().enumerate() {
        if idx % stride == 0 {
            indices.push(face[0]);
            indices.push(face[1]);
            indices.push(face[2]);
            sampled_faces += 1;
        }
    }

    let mut positions = Vec::with_capacity(n_verts * 3);
    for pt in &panel.vertices {
        for coord in pt {
            positions.push((coord * 100_000.0).round() / 100_000.0);
        }
    }

    let rounded_bounds = bounds.map(|coord| (coord * 100_000.0).round() / 100_000.0);
    Mesh3dPayload {
        positions,
        indices,
        cp_scalars,
        cp_range: [
            (cp_lo * 1_000.0).round() / 1_000.0,
            (cp_hi * 1_000.0).round() / 1_000.0,
        ],
        cp_source: "Modified-Newtonian Preview".to_string(),
        axial_scalars,
        bounds: rounded_bounds,
        vertex_count: n_verts,
        face_count: sampled_faces,
    }
}
