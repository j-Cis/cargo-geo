pub mod cpg;
pub mod dbf;
pub mod prj;
pub mod shp;
pub mod shx;
pub mod version_txt;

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
        prj::waliduj_projekcje(sciezka_bazowa)?;
        shx::waliduj_indeks(sciezka_bazowa)?;
        
        if let Some(_wersja) = version_txt::odczytaj_wersje(sciezka_bazowa) {
            // Miejsce na logowanie wersji
        }

        let kodowanie = cpg::odczytaj_kodowanie(sciezka_bazowa);
        
        let mut reader = shapefile::Reader::from_path(sciezka_bazowa)
            .with_context(|| format!("Nie udało się otworzyć plików SHP/DBF: {}", sciezka_bazowa.display()))?;

        let mut obiekty = Vec::new();
        let mut uszkodzone = 0;

        for result in reader.iter_shapes_and_records() {
            // Zamiast ? używamy match, żeby nie ubijać całego pliku jednym błędem
            match result {
                Ok((shape, record)) => {
                    if let Some(surowa_geometria) = shp::ekstrahuj_geometrie(&shape) {
                        obiekty.push(SurowyObiekt {
                            geometria: surowa_geometria,
                            atrybuty: dbf::ekstrahuj_atrybuty(record, &kodowanie),
                        });
                    }
                }
                Err(_) => {
                    // Ignorujemy zepsuty obiekt, ale liczymy go do statystyk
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