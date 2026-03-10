#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::missing_errors_doc)]

use anyhow::Result;
use rayon::prelude::*;
use rkyv::{Archive, Deserialize, Serialize};
use std::fmt::Write as _; // Dodane dla makra write!
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct WarstwaWektorowa {
    pub id: String,
    pub linie: Vec<Vec<(f32, f32)>>,
}

pub struct GeoProcessor;

impl GeoProcessor {
    pub fn procesuj_paczke(sciezki: &[PathBuf], dir_out: &Path) -> Result<()> {
        sciezki.par_iter().for_each(|sciezka| {
            if let Err(e) = Self::konwertuj_plik(sciezka, dir_out) {
                // Clippy fix: Używamy .display() dla ładnego formatowania ścieżek
                eprintln!("[!] Błąd w {}: {e}", sciezka.display());
            }
        });
        Ok(())
    }

    fn konwertuj_plik(path: &Path, dir_out: &Path) -> Result<()> {
        let stem = path.file_stem().unwrap().to_string_lossy();
        let mut reader = shapefile::Reader::from_path(path)?;

        let mut linie_rkyv = Vec::new();
        // Pre-alokacja szacunkowej ilości pamięci (przyspieszy budowanie SVG)
        let mut svg_elements = String::with_capacity(1024 * 64);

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
                    for [_, p2] in coords.array_windows() {
                        // Clippy fix: Bezpośrednie pisanie do bufora = zero alokacji
                        let _ = write!(d, " L {:.4} {:.4}", p2.0, p2.1);
                    }
                    // Clippy fix
                    let _ = writeln!(svg_elements, "<path d=\"{d}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.001\"/>");
                }
                linie_rkyv.push(coords);
            }
        }

        let warstwa = WarstwaWektorowa { id: stem.to_string(), linie: linie_rkyv };
        
        let bytes = rkyv::to_bytes::<rancor::Error>(&warstwa)
            .map_err(|e| anyhow::anyhow!("RKYV Error: {e}"))?;
            
        fs::write(dir_out.join(format!("{stem}.rkyv")), bytes)?;

        let svg_full = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1">
  <rect id="ramka" width="1" height="1" fill="none" stroke="none" />
  {svg_elements}</svg>"#
        );
        fs::write(dir_out.join(format!("{stem}.svg")), svg_full)?;

        Ok(())
    }

    fn extract_rings(shape: &shapefile::Shape) -> Vec<Vec<(f64, f64)>> {
        use shapefile::Shape;
        match shape {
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