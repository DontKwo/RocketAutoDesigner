use std::collections::HashMap;
use std::io::{Cursor, Read};

use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

use crate::analytical::GeometryParams;
use crate::mesh::PanelMesh;

const MAX_ORK_BYTES: usize = 16 * 1024 * 1024;

fn quantize_coord(pt: [f64; 3]) -> [i64; 3] {
    [
        (pt[0] * 1.0e7).round() as i64,
        (pt[1] * 1.0e7).round() as i64,
        (pt[2] * 1.0e7).round() as i64,
    ]
}

fn push_triangle_unique(
    verts: &mut Vec<[f64; 3]>,
    faces: &mut Vec<[usize; 3]>,
    lookup: &mut HashMap<[i64; 3], usize>,
    tri: [[f64; 3]; 3],
) {
    let mut ids = [0_usize; 3];
    for (idx, &pt) in tri.iter().enumerate() {
        let key = quantize_coord(pt);
        if let Some(&existing) = lookup.get(&key) {
            ids[idx] = existing;
        } else {
            let next = verts.len();
            verts.push(pt);
            lookup.insert(key, next);
            ids[idx] = next;
        }
    }
    if ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2] {
        faces.push(ids);
    }
}

fn parse_binary_stl(raw: &[u8]) -> Result<PanelMesh, String> {
    if raw.len() < 84 {
        return Err("Binary STL header truncated.".to_string());
    }
    let tri_count = u32::from_le_bytes([raw[80], raw[81], raw[82], raw[83]]) as usize;
    let expected = 84_usize.saturating_add(tri_count.saturating_mul(50));
    if raw.len() < expected || tri_count == 0 {
        return Err("Binary STL length does not match triangle count.".to_string());
    }
    let mut verts = Vec::with_capacity(tri_count);
    let mut faces = Vec::with_capacity(tri_count);
    let mut lookup = HashMap::with_capacity(tri_count);

    let read_f32 = |slice: &[u8]| -> f64 {
        f64::from(f32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    };
    for idx in 0..tri_count {
        let off = 84 + idx * 50;
        let tri = [
            [read_f32(&raw[off + 12..]), read_f32(&raw[off + 16..]), read_f32(&raw[off + 20..])],
            [read_f32(&raw[off + 24..]), read_f32(&raw[off + 28..]), read_f32(&raw[off + 32..])],
            [read_f32(&raw[off + 36..]), read_f32(&raw[off + 40..]), read_f32(&raw[off + 44..])],
        ];
        push_triangle_unique(&mut verts, &mut faces, &mut lookup, tri);
    }
    Ok(PanelMesh::from_parts(verts, faces, None))
}

fn parse_ascii_stl(text: &str) -> Result<PanelMesh, String> {
    let mut verts = Vec::new();
    let mut faces = Vec::new();
    let mut lookup = HashMap::new();
    let mut current: Vec<[f64; 3]> = Vec::with_capacity(3);

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("vertex") {
            let coords: Vec<f64> = rest
                .split_whitespace()
                .filter_map(|tok| tok.parse::<f64>().ok())
                .collect();
            if coords.len() == 3 {
                current.push([coords[0], coords[1], coords[2]]);
                if current.len() == 3 {
                    push_triangle_unique(
                        &mut verts,
                        &mut faces,
                        &mut lookup,
                        [current[0], current[1], current[2]],
                    );
                    current.clear();
                }
            }
        }
    }
    if faces.is_empty() {
        return Err("STL file contains no valid triangular facets.".to_string());
    }
    Ok(PanelMesh::from_parts(verts, faces, None))
}

fn parse_obj(text: &str) -> Result<PanelMesh, String> {
    let mut verts = Vec::new();
    let mut faces = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        match parts.next() {
            Some("v") => {
                let coords: Vec<f64> = parts.filter_map(|tok| tok.parse::<f64>().ok()).collect();
                if coords.len() >= 3 {
                    verts.push([coords[0], coords[1], coords[2]]);
                }
            }
            Some("f") => {
                let mut indices = Vec::new();
                for token in parts {
                    let raw_idx = token.split('/').next().unwrap_or("");
                    if let Ok(parsed) = raw_idx.parse::<isize>() {
                        let resolved = if parsed > 0 {
                            (parsed - 1) as usize
                        } else {
                            verts.len().saturating_sub((-parsed) as usize)
                        };
                        indices.push(resolved);
                    }
                }
                for fan_i in 1..indices.len().saturating_sub(1) {
                    faces.push([indices[0], indices[fan_i], indices[fan_i + 1]]);
                }
            }
            _ => {}
        }
    }
    if faces.is_empty() {
        return Err("OBJ file contains no polygonal faces.".to_string());
    }
    Ok(PanelMesh::from_parts(verts, faces, None))
}

fn parse_ply(text: &str) -> Result<PanelMesh, String> {
    let mut lines = text.lines();
    let mut n_verts = 0_usize;
    let mut n_faces = 0_usize;
    let mut header_done = false;
    for line in &mut lines {
        let t = line.trim();
        if t.starts_with("element vertex ") {
            n_verts = t.trim_start_matches("element vertex ").parse().unwrap_or(0);
        } else if t.starts_with("element face ") {
            n_faces = t.trim_start_matches("element face ").parse().unwrap_or(0);
        } else if t == "end_header" {
            header_done = true;
            break;
        }
    }
    if !header_done || n_verts == 0 || n_faces == 0 {
        return Err("Unsupported or incomplete ASCII PLY mesh.".to_string());
    }
    let mut verts = Vec::with_capacity(n_verts);
    for _ in 0..n_verts {
        let line = lines.next().ok_or("Truncated PLY vertex section")?;
        let coords: Vec<f64> = line.split_whitespace().filter_map(|t| t.parse().ok()).collect();
        if coords.len() < 3 {
            return Err("Invalid PLY vertex line.".to_string());
        }
        verts.push([coords[0], coords[1], coords[2]]);
    }
    let mut faces = Vec::with_capacity(n_faces);
    for _ in 0..n_faces {
        let line = lines.next().ok_or("Truncated PLY face section")?;
        let vals: Vec<usize> = line.split_whitespace().filter_map(|t| t.parse().ok()).collect();
        if vals.len() >= 4 && vals[0] >= 3 {
            for fan_i in 1..(vals[0] - 1) {
                faces.push([vals[1], vals[1 + fan_i], vals[2 + fan_i]]);
            }
        }
    }
    Ok(PanelMesh::from_parts(verts, faces, None))
}

/// Import STL/OBJ/PLY bytes into scaled PanelMesh (unit factor -> meters).
pub fn import_cad_bytes(filename: &str, raw: &[u8], unit_scale: f64) -> Result<PanelMesh, String> {
    let lower = filename.trim().to_ascii_lowercase();
    let mut mesh = if lower.ends_with(".stl") {
        let looks_ascii = raw.starts_with(b"solid")
            && raw.len() >= 84
            && std::str::from_utf8(&raw[..raw.len().min(512)]).is_ok();
        if looks_ascii {
            let text = String::from_utf8_lossy(raw);
            parse_ascii_stl(&text).or_else(|_| parse_binary_stl(raw))?
        } else {
            parse_binary_stl(raw)?
        }
    } else if lower.ends_with(".obj") {
        parse_obj(&String::from_utf8_lossy(raw))?
    } else if lower.ends_with(".ply") {
        parse_ply(&String::from_utf8_lossy(raw))?
    } else {
        return Err(format!("Unsupported CAD mesh extension '{filename}'; use .stl, .obj, or .ply."));
    };

    if (unit_scale - 1.0).abs() > 1e-9 && unit_scale > 0.0 {
        for pt in &mut mesh.vertices {
            pt[0] *= unit_scale;
            pt[1] *= unit_scale;
            pt[2] *= unit_scale;
        }
        mesh = PanelMesh::from_parts(mesh.vertices, mesh.faces, mesh.face_regions);
    }
    Ok(mesh)
}

/// Serialize a PanelMesh as OpenFOAM-ready binary STL bytes.
pub fn stl_binary_bytes(panel: &PanelMesh) -> Vec<u8> {
    let tri_count = panel.faces.len() as u32;
    let mut out = Vec::with_capacity(84 + panel.faces.len() * 50);
    let mut header = [0_u8; 80];
    let banner = b"RocketAutoDesigner PanelMesh Binary STL";
    header[..banner.len()].copy_from_slice(banner);
    out.extend_from_slice(&header);
    out.extend_from_slice(&tri_count.to_le_bytes());
    let push_vec = |buf: &mut Vec<u8>, v: [f64; 3]| {
        buf.extend_from_slice(&(v[0] as f32).to_le_bytes());
        buf.extend_from_slice(&(v[1] as f32).to_le_bytes());
        buf.extend_from_slice(&(v[2] as f32).to_le_bytes());
    };
    for (idx, face) in panel.faces.iter().enumerate() {
        let normal = panel.normals.get(idx).copied().unwrap_or([0.0, 0.0, 0.0]);
        push_vec(&mut out, normal);
        push_vec(&mut out, panel.vertices[face[0]]);
        push_vec(&mut out, panel.vertices[face[1]]);
        push_vec(&mut out, panel.vertices[face[2]]);
        out.extend_from_slice(&0_u16.to_le_bytes());
    }
    out
}

fn parse_positive_ork_val(raw: &str, fallback: f64) -> f64 {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return fallback;
    }
    let token = if let Some(rest) = lower.strip_prefix("auto") {
        rest.split_whitespace().next().unwrap_or("")
    } else {
        &lower
    };
    token
        .parse::<f64>()
        .ok()
        .filter(|&v| v.is_finite() && v > 0.0)
        .unwrap_or(fallback)
}

/// Import zipped or raw XML OpenRocket (.ork) bytes into normalized GeometryParams.
pub fn import_ork_bytes(raw_bytes: &[u8]) -> Result<(String, GeometryParams), String> {
    if raw_bytes.len() > MAX_ORK_BYTES {
        return Err("OpenRocket file exceeds 16 MB limit.".to_string());
    }
    let trimmed_start = raw_bytes
        .iter()
        .position(|&b| !b.is_ascii_whitespace())
        .unwrap_or(0);
    let xml_text = if raw_bytes.get(trimmed_start) == Some(&b'<') {
        String::from_utf8_lossy(raw_bytes).into_owned()
    } else {
        let cursor = Cursor::new(raw_bytes);
        let mut archive = ZipArchive::new(cursor)
            .map_err(|_| "Unrecognized OpenRocket (.ork) file: expected XML or zip archive.".to_string())?;
        let mut target_name = None;
        for idx in 0..archive.len() {
            let entry = archive.by_index(idx).map_err(|e| e.to_string())?;
            let entry_name = entry.name().map_err(|e| e.to_string())?;
            let lower = entry_name.to_ascii_lowercase();
            if lower.ends_with(".ork") || lower.ends_with(".xml") {
                target_name = Some(entry_name.into_owned());
                break;
            }
        }
        let name = target_name.ok_or("OpenRocket archive contains no .ork or .xml definition.")?;
        let mut entry = archive.by_name(&name).map_err(|e| e.to_string())?;
        if entry.size() > MAX_ORK_BYTES as u64 {
            return Err("OpenRocket inner XML exceeds 16 MB limit.".to_string());
        }
        let mut buf = String::new();
        entry.read_to_string(&mut buf).map_err(|e| e.to_string())?;
        buf
    };

    let head_upper = xml_text[..xml_text.len().min(2048)].to_ascii_uppercase();
    if head_upper.contains("<!DOCTYPE") || head_upper.contains("<!ENTITY") {
        return Err("Unsafe DOCTYPE/ENTITY declaration in OpenRocket XML.".to_string());
    }

    let mut reader = Reader::from_str(&xml_text);
    reader.config_mut().trim_text(true);
    let mut stack: Vec<String> = Vec::new();
    let mut params = GeometryParams::default();
    let mut design_name = "OpenRocket Design".to_string();
    let mut body_len_sum = 0.0;
    let mut max_radius = 0.0_f64;
    let mut nose_shape_param = 0.0_f64;
    let mut raw_nose_shape = String::new();
    let mut boattail_fore_r = 0.0_f64;
    let mut boattail_aft_r = 0.0_f64;
    let mut trans_len = 0.0_f64;
    params.boattail_enabled = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ev)) => {
                let tag = String::from_utf8_lossy(ev.name().as_ref()).into_owned();
                stack.push(tag);
            }
            Ok(Event::End(_)) => {
                stack.pop();
            }
            Ok(Event::Text(txt)) => {
                let text_value = txt.unescape().unwrap_or_default().into_owned();
                let current = stack.last().map(String::as_str).unwrap_or("");
                let parent = stack.iter().rev().nth(1).map(String::as_str).unwrap_or("");
                match (parent, current) {
                    ("rocket", "name") if !text_value.trim().is_empty() => design_name = text_value.trim().to_string(),
                    ("nosecone", "shape") => raw_nose_shape = text_value.trim().to_ascii_lowercase(),
                    ("nosecone", "shapeparameter") => nose_shape_param = text_value.trim().parse().unwrap_or(0.0),
                    ("nosecone", "length") => params.nosecone_length = parse_positive_ork_val(&text_value, params.nosecone_length),
                    ("nosecone", "aftradius") => max_radius = max_radius.max(parse_positive_ork_val(&text_value, 0.0)),
                    ("bodytube", "length") => body_len_sum += parse_positive_ork_val(&text_value, 0.0),
                    ("bodytube", "radius") => max_radius = max_radius.max(parse_positive_ork_val(&text_value, 0.0)),
                    ("trapezoidfinset", "fincount") | ("ellipticalfinset", "fincount") => {
                        if let Ok(cnt) = text_value.trim().parse::<f64>() {
                            params.fin_count = (cnt.round() as usize).clamp(3, 8);
                        }
                    }
                    ("trapezoidfinset", "height") | ("ellipticalfinset", "height") => {
                        params.fin_span = parse_positive_ork_val(&text_value, params.fin_span);
                    }
                    ("trapezoidfinset", "rootchord") | ("ellipticalfinset", "rootchord") => {
                        params.fin_root_chord = parse_positive_ork_val(&text_value, params.fin_root_chord);
                    }
                    ("trapezoidfinset", "tipchord") => {
                        params.fin_tip_chord = parse_positive_ork_val(&text_value, params.fin_tip_chord);
                    }
                    ("trapezoidfinset", "sweeplength") => {
                        params.fin_sweep = parse_positive_ork_val(&text_value, 0.0);
                    }
                    ("trapezoidfinset", "thickness") | ("ellipticalfinset", "thickness") => {
                        params.fin_thickness = parse_positive_ork_val(&text_value, params.fin_thickness);
                    }
                    ("transition", "length") => trans_len = parse_positive_ork_val(&text_value, 0.0),
                    ("transition", "foreradius") => boattail_fore_r = parse_positive_ork_val(&text_value, max_radius),
                    ("transition", "aftradius") => boattail_aft_r = parse_positive_ork_val(&text_value, boattail_fore_r),
                    _ => {}
                }
            }
            Ok(Event::DocType(_)) => {
                return Err("Unsafe DTD declaration in OpenRocket XML.".to_string());
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("Malformed OpenRocket XML: {err}")),
            _ => {}
        }
    }

    if max_radius <= 0.0 {
        return Err("OpenRocket file contains no nosecone or body tube with non-zero radius.".to_string());
    }
    params.diameter = ((max_radius * 2.0) * 100_000.0).round() / 100_000.0;
    if body_len_sum > 0.0 {
        params.body_length = body_len_sum;
    }
    params.nosecone_shape = match raw_nose_shape.as_str() {
        "conical" | "conic" => "conic".to_string(),
        "lv_haack" | "lv-haack" => "lv_haack".to_string(),
        "vonkarman" | "von_karman" => "von_karman".to_string(),
        "haack" | "haack_series" => {
            if (nose_shape_param - (1.0 / 3.0)).abs() < 0.1 {
                "lv_haack".to_string()
            } else {
                "von_karman".to_string()
            }
        }
        _ => "ogive".to_string(),
    };
    if trans_len > 0.0 && boattail_aft_r > 0.0 && boattail_aft_r < boattail_fore_r.max(max_radius) * 0.99 {
        params.boattail_enabled = true;
        params.boattail_length = trans_len;
        params.boattail_aft_diameter = (boattail_aft_r * 2.0).max(0.01);
    }
    Ok((design_name, params.normalized()))
}
