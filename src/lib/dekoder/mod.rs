pub mod filetype_cpg;
pub mod filetype_dbf_shp;
pub mod filetype_prj;
pub mod filetype_shp;
pub mod filetype_shx_shp;
pub mod filetype_versiontxt;

// Re-eksport, żeby procesor miał wygodny dostęp pod krótkimi nazwami
pub use filetype_cpg::wczytaj as wczytaj_cpg;
pub use filetype_dbf_shp::wczytaj as wczytaj_shpdbf;
pub use filetype_prj::wczytaj as wczytaj_prj;
pub use filetype_shp::wczytaj as wczytaj_shp;
pub use filetype_shx_shp::wczytaj as wczytaj_shpshx;
pub use filetype_versiontxt::wczytaj as wczytaj_versiontxt;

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
    pub fn wczytaj_warstwe(sciezka_bazowa: &Path) -> Result<Vec<SurowyObiekt>> {
        // 1. Walidacja z użyciem nowych aliasów
        wczytaj_prj(sciezka_bazowa)?;
        wczytaj_shpshx(sciezka_bazowa)?;
        
        if let Some(_wersja) = wczytaj_versiontxt(sciezka_bazowa) {
            // logowanie wersji
        }

        let kodowanie = wczytaj_cpg(sciezka_bazowa);
        
        // 2. Czytanie rdzenia (SHP/DBF)
        let mut reader = shapefile::Reader::from_path(sciezka_bazowa)
            .with_context(|| format!("Nie udało się otworzyć plików SHP/DBF: {}", sciezka_bazowa.display()))?;

        let mut obiekty = Vec::new();
        let mut uszkodzone = 0;

        for result in reader.iter_shapes_and_records() {
            match result {
                Ok((shape, record)) => {
                    // 3. Ekstrakcja z użyciem nowych aliasów
                    if let Some(surowa_geometria) = wczytaj_shp(&shape) {
                        obiekty.push(SurowyObiekt {
                            geometria: surowa_geometria,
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
            eprintln!("  [!] {}: Uratowano warstwę, ale pominięto {} uszkodzonych rekordów.", 
                sciezka_bazowa.file_name().unwrap_or_default().to_string_lossy(), 
                uszkodzone
            );
        }

        Ok(obiekty)
    }
}