use anyhow::Result;
use rayon::prelude::*;
// rkyv 0.8.15: Musimy importować wszystko bezpośrednio
use rkyv::{Archive, Serialize, Deserialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
// W rkyv 0.8.15 poprawny atrybut to 'check_bytes' (nie bytecheck)
// Musi on być wewnątrz #[rkyv(...)]
// #[rkyv(check_bytes)] 
pub struct WarstwaWektorowa {
    pub id: String,
    pub linie: Vec<Vec<(f32, f32)>>,
}

pub struct GeoProcessor;

impl GeoProcessor {
    pub fn procesuj_paczke(sciezki: &[PathBuf], dir_out: &Path) -> Result<()> {
        sciezki.par_iter().for_each(|sciezka| {
            if let Err(e) = Self::konwertuj_plik(sciezka, dir_out) {
                eprintln!("[!] Błąd w {:?}: {}", sciezka, e);
            }
        });
        Ok(())
    }

    fn konwertuj_plik(path: &Path, dir_out: &Path) -> Result<()> {
        let stem = path.file_stem().unwrap().to_string_lossy();
        let mut reader = shapefile::Reader::from_path(path)?;

        let mut linie_rkyv = Vec::new();
        let mut svg_elements = String::new();

        let (min_lon, max_lat) = (-180.0, 90.0);
        let (lon_range, lat_range) = (360.0, 180.0);

        for result in reader.iter_shapes_and_records() {
            let (shape, _) = result?;
            let rings = Self::extract_rings(&shape);

            for ring in rings {
                let coords: Vec<(f32, f32)> = ring.iter().map(|p| {
                    (
                        ((p.0 - min_lon) / lon_range) as f32,
                        ((max_lat - p.1) / lat_range) as f32
                    )
                }).collect();

                if let Some(first) = coords.first() {
                    let mut d = format!("M {:.4} {:.4}", first.0, first.1);
                    // array_windows() z Rusta 1.94.0 działa tutaj idealnie
                    for [_, p2] in coords.array_windows() {
                        d.push_str(&format!(" L {:.4} {:.4}", p2.0, p2.1));
                    }
                    svg_elements.push_str(&format!("<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.001\"/>\n", d));
                }
                linie_rkyv.push(coords);
            }
        }

        // --- ZAPIS RKYV (API 0.8.15) ---
        let warstwa = WarstwaWektorowa { id: stem.to_string(), linie: linie_rkyv };
        
        // to_bytes w 0.8.x wymaga jawnej obsługi błędu przez rancor
        let bytes = rkyv::to_bytes::<rancor::Error>(&warstwa)
            .map_err(|e| anyhow::anyhow!("RKYV Error: {}", e))?;
            
        fs::write(dir_out.join(format!("{}.rkyv", stem)), bytes)?;

        // --- ZAPIS SVG ---
        let svg_full = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1">
  <rect id="ramka" width="1" height="1" fill="none" stroke="none" />
  {}</svg>"#,
            svg_elements
        );
        fs::write(dir_out.join(format!("{}.svg", stem)), svg_full)?;

        Ok(())
    }

    fn extract_rings(shape: &shapefile::Shape) -> Vec<Vec<(f64, f64)>> {
        use shapefile::Shape;
        match shape {
            // shapefile 0.7.0: PolygonRing nie ma as_slice(), ma points()
            Shape::Polygon(p) => p.rings().iter()
                .map(|r| r.points().iter().map(|p| (p.x, p.y)).collect())
                .collect(),
            Shape::Polyline(p) => p.parts().iter()
                .map(|part| part.iter().map(|p| (p.x, p.y)).collect())
                .collect(),
            _ => vec![],
        }
    }
}