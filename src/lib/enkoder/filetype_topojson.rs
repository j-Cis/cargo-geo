#![allow(clippy::missing_panics_doc)]
use crate::modele::{Geometria, WarstwaWektorowa};
use anyhow::{Context, Result};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

// --- 1. ArcBuilder (Twoja sprawdzona logika dedyplikacji) ---
struct ArcBuilder {
    arcs: Vec<Vec<(i32, i32)>>,
    arc_index: HashMap<((i32, i32), (i32, i32)), usize>,
}

impl ArcBuilder {
    fn new() -> Self {
        Self { arcs: Vec::new(), arc_index: HashMap::new() }
    }

    fn add_segment(&mut self, segment: Vec<(i32, i32)>) -> i32 {
        if segment.len() < 2 { return 0; }
        let start = *segment.first().unwrap();
        let end = *segment.last().unwrap();

        // Sprawdzamy identyczny kierunek
        if let Some(&id) = self.arc_index.get(&(start, end)) {
            if self.arcs[id] == segment { return id as i32; }
        }
        // Sprawdzamy lustrzane odbicie (Mapshaper: arcId = ~arcId)
        if let Some(&id) = self.arc_index.get(&(end, start)) {
            if self.arcs[id].len() == segment.len() {
                if self.arcs[id].iter().eq(segment.iter().rev()) {
                    return !(id as i32); 
                }
            }
        }

        let new_idx = self.arcs.len();
        self.arcs.push(segment);
        self.arc_index.insert((start, end), new_idx);
        new_idx as i32
    }
}

fn delta_encode(points: &[(i32, i32)]) -> Vec<[i32; 2]> {
    let mut delta = Vec::with_capacity(points.len());
    let (mut px, mut py) = (0, 0);
    for &(x, y) in points {
        delta.push([x - px, y - py]);
        px = x; py = y;
    }
    delta
}

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    if warstwa.obiekty.is_empty() { return Ok(()); }

    // --- KROK 1: Wyznaczanie BBox ---
    let mut min_x = f32::MAX; let mut min_y = f32::MAX;
    let mut max_x = f32::MIN; let mut max_y = f32::MIN;
    for obiekt in &warstwa.obiekty {
        let mut upd = |p: (f32, f32)| {
            if p.0 < min_x { min_x = p.0; } if p.1 < min_y { min_y = p.1; }
            if p.0 > max_x { max_x = p.0; } if p.1 > max_y { max_y = p.1; }
        };
        match &obiekt.geometria {
            Geometria::Point(p) => upd(*p),
            Geometria::MultiPoint(pts) | Geometria::LineString(pts) => pts.iter().for_each(|p| upd(*p)),
            Geometria::Polygon(rs) | Geometria::MultiLineString(rs) => rs.iter().flatten().for_each(|p| upd(*p)),
            Geometria::MultiPolygon(ps) => ps.iter().flatten().flatten().for_each(|p| upd(*p)),
        }
    }

    // --- KROK 2: Kwantyzacja (Siatka Milionowa) ---
    let q_factor = 999_999.0;
    let scale_x = if max_x > min_x { (max_x - min_x) / q_factor } else { 1.0 };
    let scale_y = if max_y > min_y { (max_y - min_y) / q_factor } else { 1.0 };
    let q = |p: (f32, f32)| -> (i32, i32) {
        (((p.0 - min_x) / scale_x).round() as i32, ((p.1 - min_y) / scale_y).round() as i32)
    };

    // --- KROK 3: Analiza Węzłów (Sekret Mapshapera) ---
    // Liczymy ile razy dany punkt pojawia się w całej mapie.
    let mut point_usage: HashMap<(i32, i32), u32> = HashMap::new();
    
    // Najpierw przygotujemy wszystkie linie w formie skwantowanej
    let mut all_q_lines: Vec<Vec<(i32, i32)>> = Vec::new();
    for obiekt in &warstwa.obiekty {
        let raw_lines = match &obiekt.geometria {
            Geometria::LineString(pts) => vec![pts.clone()],
            Geometria::MultiLineString(ls) | Geometria::Polygon(ls) => ls.clone(),
            Geometria::MultiPolygon(mp) => mp.iter().flatten().cloned().collect(),
            _ => continue,
        };
        for line in raw_lines {
            let mut q_line = Vec::new();
            for p in line {
                let qp = q(p);
                if q_line.last() != Some(&qp) {
                    q_line.push(qp);
                    *point_usage.entry(qp).or_insert(0) += 1;
                }
            }
            // Ważne: Punkty startowe i końcowe ZAWSZE są węzłami (wymusza cięcie)
            if let Some(&f) = q_line.first() { *point_usage.entry(f).or_insert(0) += 100; }
            if let Some(&l) = q_line.last() { *point_usage.entry(l).or_insert(0) += 100; }
            all_q_lines.push(q_line);
        }
    }

    // --- KROK 4: Budowanie Topologii (Cięcie linii na łuki w węzłach) ---
    let mut builder = ArcBuilder::new();
    let mut line_ptr = 0;

    let mut process_line = |line: &[(i32, i32)]| -> Vec<i32> {
        let mut arc_ids = Vec::new();
        let mut current_arc = Vec::new();

        for (i, &pt) in line.iter().enumerate() {
            current_arc.push(pt);
            // Tniemy, jeśli to węzeł (użyty przez >1 linię) i nie jest to początek segmentu
            let is_node = *point_usage.get(&pt).unwrap_or(&0) > 1;
            if is_node && current_arc.len() > 1 {
                arc_ids.push(builder.add_segment(current_arc.clone()));
                current_arc = vec![pt]; // Zaczynamy nowy łuk od tego samego punktu
            }
        }
        if current_arc.len() > 1 {
            arc_ids.push(builder.add_segment(current_arc));
        }
        arc_ids
    };

    let mut geometries = Vec::new();
    for obiekt in &warstwa.obiekty {
        let mut geom_obj = match &obiekt.geometria {
            Geometria::Point(p) => json!({"type": "Point", "coordinates": [q(*p).0, q(*p).1]}),
            Geometria::MultiPoint(pts) => {
                let q_pts: Vec<[i32; 2]> = pts.iter().map(|&p| [q(p).0, q(p).1]).collect();
                json!({"type": "MultiPoint", "coordinates": q_pts})
            },
            Geometria::LineString(_) => {
                let ids = process_line(&all_q_lines[line_ptr]); line_ptr += 1;
                json!({"type": "LineString", "arcs": ids})
            },
            Geometria::MultiLineString(lines) => {
                let mut multi_arcs = Vec::new();
                for _ in lines { multi_arcs.push(process_line(&all_q_lines[line_ptr])); line_ptr += 1; }
                json!({"type": "MultiLineString", "arcs": multi_arcs})
            },
            Geometria::Polygon(rings) => {
                let mut poly_arcs = Vec::new();
                for _ in rings { poly_arcs.push(process_line(&all_q_lines[line_ptr])); line_ptr += 1; }
                json!({"type": "Polygon", "arcs": poly_arcs})
            },
            Geometria::MultiPolygon(polys) => {
                let mut mp_arcs = Vec::new();
                for poly in polys {
                    let mut poly_arcs = Vec::new();
                    for _ in poly { poly_arcs.push(process_line(&all_q_lines[line_ptr])); line_ptr += 1; }
                    mp_arcs.push(poly_arcs);
                }
                json!({"type": "MultiPolygon", "arcs": mp_arcs})
            },
        };

        if let Some(obj) = geom_obj.as_object_mut() {
            obj.insert("properties".to_string(), json!(obiekt.atrybuty));
        }
        geometries.push(geom_obj);
    }

    // --- KROK 5: Delta Encoding i Zapis ---
    let mut encoded_arcs = Vec::new();
    for arc in &builder.arcs { encoded_arcs.push(delta_encode(arc)); }

    let topojson = json!({
        "type": "Topology",
        "transform": { "scale": [scale_x, scale_y], "translate": [min_x, min_y] },
        "objects": { &warstwa.id: { "type": "GeometryCollection", "geometries": geometries } },
        "arcs": encoded_arcs
    });

    let file = fs::File::create(sciezka).context("Błąd tworzenia pliku TopoJSON")?;
    serde_json::to_writer(file, &topojson).context("Błąd zapisu TopoJSON")?;
    Ok(())
}