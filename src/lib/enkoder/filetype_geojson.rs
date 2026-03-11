use crate::modele::{Geometria, WarstwaWektorowa};
use anyhow::{Context, Result};
use serde_json::json;
use std::fs;
use std::path::Path;

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    // Transformujemy nasz model Geometrii bezpośrednio na JSON z Serde
    let mut features = Vec::new();

    for obiekt in &warstwa.obiekty {
        let geom_json = match &obiekt.geometria {
            Geometria::Point(p) => json!({"type": "Point", "coordinates": [p.0, p.1]}),
            Geometria::LineString(pts) => json!({"type": "LineString", "coordinates": pts}),
            Geometria::Polygon(rings) => json!({"type": "Polygon", "coordinates": rings}),
            Geometria::MultiPoint(pts) => json!({"type": "MultiPoint", "coordinates": pts}),
            Geometria::MultiLineString(lines) => {
                json!({"type": "MultiLineString", "coordinates": lines})
            }
            Geometria::MultiPolygon(polys) => json!({"type": "MultiPolygon", "coordinates": polys}),
            //Geometria::GeometryCollection(_) => json!({}), // Puste dla uproszczenia w tym bloku
        };

        features.push(json!({
            "type": "Feature",
            "properties": obiekt.atrybuty,
            "geometry": geom_json
        }));
    }

    let geojson = json!({
        "type": "FeatureCollection",
        "features": features
    });

    // Zapis do pliku
    let file = fs::File::create(sciezka).context("Błąd tworzenia pliku GeoJSON")?;
    serde_json::to_writer(file, &geojson).context("Błąd zapisu JSON")?;

    Ok(())
}
