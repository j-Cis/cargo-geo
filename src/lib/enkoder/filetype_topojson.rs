#![allow(clippy::missing_panics_doc)]
use crate::modele::{Geometria, WarstwaWektorowa};
use anyhow::{Context, Result};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

struct ArcBuilder {
    arcs: Vec<Vec<(i32, i32)>>,
    // Mapa: (Start, Koniec) -> Indeks Łuku
    arc_index: HashMap<((i32, i32), (i32, i32)), usize>,
}

impl ArcBuilder {
    fn new() -> Self {
        Self {
            arcs: Vec::new(),
            arc_index: HashMap::new(),
        }
    }

    fn add_path(&mut self, path: &[(i32, i32)]) -> i32 {
        if path.is_empty() { return 0; }
        if path.len() == 1 {
            let idx = self.arcs.len();
            self.arcs.push(path.to_vec());
            return idx as i32;
        }

        let start = *path.first().unwrap();
        let end = *path.last().unwrap();

        // 1. Sprawdzamy identyczny łuk w tym samym kierunku
        if let Some(&arc_id) = self.arc_index.get(&(start, end)) {
            if self.arcs[arc_id] == path {
                return arc_id as i32;
            }
        }

        // 2. Sprawdzamy lustrzane odbicie (wspólna granica z odwrotnego kierunku)
        if let Some(&arc_id) = self.arc_index.get(&(end, start)) {
            if self.arcs[arc_id].len() == path.len() {
                let is_reverse = self.arcs[arc_id].iter().eq(path.iter().rev());
                if is_reverse {
                    // W TopoJSON indeksy ujemne to odwrócone łuki: ~id to to samo co (!id) w Ruście
                    return !(arc_id as i32);
                }
            }
        }

        // 3. Dodajemy nowy unikalny łuk
        let new_idx = self.arcs.len();
        self.arcs.push(path.to_vec());
        self.arc_index.insert((start, end), new_idx);
        
        new_idx as i32
    }
}

// Funkcja aplikująca kodowanie Delta (tylko różnice między punktami)
fn delta_encode(points: &[(i32, i32)]) -> Vec<[i32; 2]> {
    let mut delta = Vec::with_capacity(points.len());
    let mut px = 0;
    let mut py = 0;
    for &(x, y) in points {
        delta.push([x - px, y - py]);
        px = x;
        py = y;
    }
    delta
}

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    if warstwa.obiekty.is_empty() { return Ok(()); }

    // --- KROK 1: Obliczanie Bounding Box (BBox) ---
    let mut min_x = f32::MAX; let mut min_y = f32::MAX;
    let mut max_x = f32::MIN; let mut max_y = f32::MIN;

    let mut update_bounds = |x: f32, y: f32| {
        if x < min_x { min_x = x; } if y < min_y { min_y = y; }
        if x > max_x { max_x = x; } if y > max_y { max_y = y; }
    };

    for obiekt in &warstwa.obiekty {
        match &obiekt.geometria {
            Geometria::Point(p) => update_bounds(p.0, p.1),
            Geometria::LineString(pts) | Geometria::MultiPoint(pts) => {
                for p in pts { update_bounds(p.0, p.1); }
            },
            Geometria::Polygon(rings) | Geometria::MultiLineString(rings) => {
                for r in rings { for p in r { update_bounds(p.0, p.1); } }
            },
            Geometria::MultiPolygon(polys) => {
                for poly in polys { for r in poly { for p in r { update_bounds(p.0, p.1); } } }
            },
        }
    }

    // --- KROK 2: Parametry Kwantyzacji ---
    let quantize_factor = 999_999.0; // Siatka milionowa (od 0 do 999 999) (TopoJSON)
    let scale_x = if max_x > min_x { (max_x - min_x) / quantize_factor } else { 1.0 };
    let scale_y = if max_y > min_y { (max_y - min_y) / quantize_factor } else { 1.0 };

    let quantize = |x: f32, y: f32| -> (i32, i32) {
        (
            ((x - min_x) / scale_x).round() as i32,
            ((y - min_y) / scale_y).round() as i32
        )
    };

    // Helper do kwantyzacji i usuwania zduplikowanych punktów po kwantyzacji
    let quantize_line = |line: &[(f32, f32)]| -> Vec<(i32, i32)> {
        let mut q_line = Vec::with_capacity(line.len());
        for p in line {
            let qp = quantize(p.0, p.1);
            if q_line.last() != Some(&qp) { q_line.push(qp); }
        }
        q_line
    };

    // --- KROK 3: Budowanie Topologii ---
    let mut builder = ArcBuilder::new();
    let mut geometries = Vec::new();

    for obiekt in &warstwa.obiekty {
        let mut geom_obj = match &obiekt.geometria {
            Geometria::Point(p) => {
                let qp = quantize(p.0, p.1);
                json!({"type": "Point", "coordinates": [qp.0, qp.1]})
            },
            Geometria::MultiPoint(pts) => {
                let q_pts = quantize_line(pts);
                json!({"type": "MultiPoint", "coordinates": delta_encode(&q_pts)})
            },
            Geometria::LineString(pts) => {
                let arc_idx = builder.add_path(&quantize_line(pts));
                json!({"type": "LineString", "arcs": [arc_idx]})
            },
            Geometria::MultiLineString(lines) => {
                let arcs: Vec<Vec<i32>> = lines.iter()
                    .map(|line| vec![builder.add_path(&quantize_line(line))])
                    .collect();
                json!({"type": "MultiLineString", "arcs": arcs})
            },
            Geometria::Polygon(rings) => {
                let arcs: Vec<Vec<i32>> = rings.iter()
                    .map(|ring| vec![builder.add_path(&quantize_line(ring))])
                    .collect();
                json!({"type": "Polygon", "arcs": arcs})
            },
            Geometria::MultiPolygon(polys) => {
                let arcs: Vec<Vec<Vec<i32>>> = polys.iter()
                    .map(|poly| poly.iter().map(|ring| vec![builder.add_path(&quantize_line(ring))]).collect())
                    .collect();
                json!({"type": "MultiPolygon", "arcs": arcs})
            },
        };

        if let Some(obj) = geom_obj.as_object_mut() {
            obj.insert("properties".to_string(), json!(obiekt.atrybuty));
        }
        geometries.push(geom_obj);
    }

    // --- KROK 4: Delta Encoding łuków przed zapisem ---
    let mut encoded_arcs = Vec::with_capacity(builder.arcs.len());
    for arc in &builder.arcs {
        encoded_arcs.push(delta_encode(arc));
    }

    let topojson = json!({
        "type": "Topology",
        "transform": {
            "scale": [scale_x, scale_y],
            "translate": [min_x, min_y]
        },
        "objects": {
            &warstwa.id: {
                "type": "GeometryCollection",
                "geometries": geometries
            }
        },
        "arcs": encoded_arcs
    });

    let file = fs::File::create(sciezka).context("Błąd tworzenia pliku TopoJSON")?;
    serde_json::to_writer(file, &topojson).context("Błąd zapisu TopoJSON")?;

    Ok(())
}