pub mod filetype_cpg;
pub mod filetype_dbf_shp;
pub mod filetype_prj;
pub mod filetype_shp;
pub mod filetype_shx_shp;
pub mod filetype_versiontxt;

pub use filetype_cpg::wczytaj as wczytaj_cpg;
pub use filetype_dbf_shp::wczytaj as wczytaj_shpdbf;
pub use filetype_prj::wczytaj as wczytaj_prj;
pub use filetype_shp::wczytaj as wczytaj_shp;
pub use filetype_shx_shp::wczytaj as wczytaj_shpshx;
pub use filetype_versiontxt::wczytaj as wczytaj_versiontxt;

use crate::modele::Konfiguracja;
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;

pub enum SurowaGeometria {
    Point((f64, f64)),
    LineString(Vec<(f64, f64)>),
    Polygon(Vec<Vec<(f64, f64)>>),
    MultiPoint(Vec<(f64, f64)>),
    MultiLineString(Vec<Vec<(f64, f64)>>),
    MultiPolygon(Vec<Vec<Vec<(f64, f64)>>>),
}

pub struct SurowyObiekt {
    pub geometria: SurowaGeometria,
    pub atrybuty: HashMap<String, String>,
}

pub struct CzytnikGis;

impl CzytnikGis {
    pub fn wczytaj_warstwe(
        sciezka_bazowa: &Path,
        konf: &Konfiguracja,
    ) -> Result<Vec<SurowyObiekt>> {
        // Zabezpieczenie: jeśli pominiesz główny rdzeń, aplikacja przejdzie pomyślnie, ale zwróci 0 elementów
        if !konf.select_shp_shx_dbf {
            return Ok(Vec::new());
        }

        // Odczyt opcjonalnych plików metadanych
        if konf.select_prj {
            let _ = wczytaj_prj(sciezka_bazowa); // Zostawiamy ew. błąd walidacji
        }

        wczytaj_shpshx(sciezka_bazowa)?; // Obowiązkowy jeśli rdzeń włączony

        let _wersja = if konf.select_versiontxt {
            // <-- TUTAJ ZMIANA NAZWY
            wczytaj_versiontxt(sciezka_bazowa).unwrap_or(konf.in_version_fallback.clone())
        } else {
            konf.in_version_fallback.clone()
        };

        // Fallback Kodowania - kluczowa mechanika!
        let kodowanie = if konf.select_cpg && sciezka_bazowa.with_extension("cpg").exists() {
            wczytaj_cpg(sciezka_bazowa) // Odczyt z pliku
        } else {
            konf.in_encoding_fallback.clone() // UTF-8 (lub inna z CLI)
        };

        // Czytanie rdzenia
        let mut reader = shapefile::Reader::from_path(sciezka_bazowa)
            .with_context(|| format!("Nie udało się otworzyć SHP: {}", sciezka_bazowa.display()))?;

        let mut obiekty = Vec::new();
        let mut uszkodzone = 0;

        for result in reader.iter_shapes_and_records() {
            match result {
                Ok((shape, record)) => {
                    if let Some(geom) = wczytaj_shp(&shape) {
                        obiekty.push(SurowyObiekt {
                            geometria: geom,
                            atrybuty: wczytaj_shpdbf(record, &kodowanie),
                        });
                    }
                }
                Err(_) => {
                    uszkodzone += 1;
                }
            }
        }

        if uszkodzone > 0 {
            eprintln!(
                "  [!] {}: Pominięto {} uszkodzonych rekordów.",
                sciezka_bazowa.display(),
                uszkodzone
            );
        }

        Ok(obiekty)
    }
}
