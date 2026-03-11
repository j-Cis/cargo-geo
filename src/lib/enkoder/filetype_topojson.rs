use crate::modele::{Geometria, WarstwaWektorowa};
use anyhow::{Context, Result};
use serde_json::json;
use std::fs;
use std::path::Path;

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    // Globalna tablica wszystkich unikalnych ścieżek dla całej mapy
    let mut arcs: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut geometries = Vec::new();

    for obiekt in &warstwa.obiekty {
        // Konstruujemy geometrię - zmieniamy współrzędne na indeksy tablicy arcs!
        let mut geom_obj = match &obiekt.geometria {
            Geometria::Point(p) => json!({"type": "Point", "coordinates": [p.0, p.1]}),
            Geometria::MultiPoint(pts) => json!({"type": "MultiPoint", "coordinates": pts}),

            Geometria::LineString(pts) => {
                let arc_idx = arcs.len();
                arcs.push(pts.clone());
                json!({"type": "LineString", "arcs": [arc_idx]})
            }
            Geometria::MultiLineString(lines) => {
                let mut multi_arcs = Vec::new();
                for line in lines {
                    let arc_idx = arcs.len();
                    arcs.push(line.clone());
                    multi_arcs.push(vec![arc_idx]);
                }
                json!({"type": "MultiLineString", "arcs": multi_arcs})
            }
            Geometria::Polygon(rings) => {
                let mut poly_arcs = Vec::new();
                for ring in rings {
                    let arc_idx = arcs.len();
                    arcs.push(ring.clone());
                    poly_arcs.push(vec![arc_idx]); // zewnętrzny/wewnętrzny pierścień = tablica łuków
                }
                json!({"type": "Polygon", "arcs": poly_arcs})
            }
            Geometria::MultiPolygon(polys) => {
                let mut multi_poly_arcs = Vec::new();
                for poly in polys {
                    let mut poly_arcs = Vec::new();
                    for ring in poly {
                        let arc_idx = arcs.len();
                        arcs.push(ring.clone());
                        poly_arcs.push(vec![arc_idx]);
                    }
                    multi_poly_arcs.push(poly_arcs);
                }
                json!({"type": "MultiPolygon", "arcs": multi_poly_arcs})
            }
        };

        // W TopoJSON właściwości "properties" lądują bezpośrednio na równi z "type" i "arcs"
        // W TopoJSON właściwości "properties" lądują bezpośrednio na równi z "type" i "arcs"
        if let Some(obj) = geom_obj.as_object_mut() {
            obj.insert("properties".to_string(), json!(obiekt.atrybuty));
        }

        geometries.push(geom_obj);
    }

    // Składamy finalną strukturę zgodną ze standardem TopoJSON (bez kwantyzacji dla floatów)
    let topojson = json!({
        "type": "Topology",
        "objects": {
            &warstwa.id: {
                "type": "GeometryCollection",
                "geometries": geometries
            }
        },
        "arcs": arcs
    });

    let file = fs::File::create(sciezka).context("Błąd tworzenia pliku TopoJSON")?;
    serde_json::to_writer(file, &topojson).context("Błąd zapisu TopoJSON")?;

    Ok(())
}
