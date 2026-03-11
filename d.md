# Dokumentacja Projektu 2026Q1D070W11_Wed11Mar_013209484

**Wywołana komenda:**
```bash
C:\Users\GEPIDEN\.cargo\bin\cargo-plot.exe plot doc --out-dir . --out d -I num -T files-first --no-default-excludes -e ./doc/ -e ./test/ -e ./f.md -e ./d.md -e ./target/ -e ./.git/ -e ./test/ -e ./.gitignore -e ./DEV.txt -e ./Cargo.lock -e ./LICENSE-APACHE -e ./LICENSE-MIT -e ./.github/ -e ./.cargo/ -e ./doc/ -e ./README.md -w binary --weight-precision 5 --no-dir-weight --watermark last --print-command --title-file Dokumentacja Projektu
```

```text
[KiB 1.345] ├──• ⚙️ Cargo.toml
            └──┬ 📂 src
[KiB 2.270]    ├──• 🦀 main.rs
               ├─── 📂 asset
               └──┬ 📂 lib
[  B 206.0]       ├──• 🦀 mod.rs
[  B 962.0]       ├──• 🦀 modele.rs
[KiB 1.732]       ├──• 🦀 procesor.rs
                  ├──┬ 📂 dekoder
[  B 455.0]       │  ├──• 🦀 cpg.rs
[  B 480.0]       │  ├──• 🦀 dbf.rs
[KiB 1.606]       │  ├──• 🦀 mod.rs
[  B 717.0]       │  ├──• 🦀 prj.rs
[KiB 1.175]       │  ├──• 🦀 shp.rs
[  B     0]       │  ├──• 🦀 shx.rs
[  B     0]       │  └──• 🦀 version_txt.rs
                  ├──┬ 📂 enkoder
[KiB 1.544]       │  ├──• 🦀 geojson.rs
[  B 220.0]       │  ├──• 🦀 mod.rs
[  B 473.0]       │  ├──• 🦀 rkyv.rs
[KiB 1.811]       │  └──• 🦀 svg2.rs
                  └──┬ 📂 transformacje
[  B 458.0]          ├──• 🦀 mod.rs
[  B 269.0]          ├──• 🦀 proj_dymaxion.rs
[KiB 1.454]          └──• 🦀 proj_wgs84.rs
```

## Plik-001: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/mod.rs`

```rust
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::missing_errors_doc)]

pub mod dekoder;
pub mod enkoder;
pub mod modele;
pub mod procesor;
pub mod transformacje;

pub use procesor::GeoProcessor;
```

## Plik-002: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/dekoder/shx.rs`

```rust

```

## Plik-003: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/transformacje/mod.rs`

```rust
pub mod proj_dymaxion;
pub mod proj_wgs84;

use crate::dekoder::SurowaGeometria;
use crate::modele::{Geometria, Projekcja};

pub struct Transformator;

impl Transformator {
    pub fn przelicz_geometrie(surowa: &SurowaGeometria, projekcja: Projekcja) -> Geometria {
        match projekcja {
            Projekcja::WGS84 => proj_wgs84::normalizuj(surowa),
            Projekcja::Dymaxion => proj_dymaxion::normalizuj(surowa),
        }
    }
}
```

## Plik-004: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/dekoder/version_txt.rs`

```rust

```

## Plik-005: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/Cargo.toml`

```toml
[package]
name = "cargo-geo"
version = "0.1.0"
edition = "2024"
rust-version = "1.94.0"
description = "High-performance geographic data converter and RKYV compiler"
license = "MIT OR Apache-2.0"
readme = "README.md"
repository = "https://github.com/j-Cis/cargo-geo"
keywords = ["cargo", "geo", "gis", "rkyv", "mapshaper"]
# Rozszerzone kategorie dla LIB i CLI
categories = [
    "science::geo",
    "development-tools::cargo-plugins",
    "command-line-utilities",
    "encoding",
]
resolver = "3"

[package.metadata.cargo]
edition = "2024"

[dependencies]
# Rdzeń rkyv w nowym stylu TOML 1.1
rkyv = {
    version = "0.8.15",
    features = ["bytecheck", "std"],
}
rancor = "0.1.1"

# Przetwarzanie danych (LIB)
shapefile = "0.7.0"
geojson = "0.24.2"
rayon = "1.11.0"      # Do równoległego przetwarzania setek plików
anyhow = "1.0.102"    # Do wygodnej obsługi błędów

# Zależności tylko dla CLI (opcjonalne)
clap = { 
    version = "4.5", 
    features = ["derive", "cargo"], 
    optional = true 
}
encoding_rs = "0.8.35"
serde_json = "1.0.149"

[features]
default = ["cli"]
cli = ["dep:clap"]

[lib]
name = "lib_geo"
path = "src/lib/mod.rs"

[[bin]]
name = "cargo-geo"
path = "src/main.rs"
required-features = ["cli"]

# Nowość 1.94: linty bezpośrednio w Cargo.toml
[lints.rust]
unsafe_code = "forbid"
unused_imports = "warn"

[lints.clippy]
pedantic = "warn"

```

## Plik-006: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/enkoder/geojson.rs`

```rust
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
            Geometria::MultiLineString(lines) => json!({"type": "MultiLineString", "coordinates": lines}),
            Geometria::MultiPolygon(polys) => json!({"type": "MultiPolygon", "coordinates": polys}),
            Geometria::GeometryCollection(_) => json!({}), // Puste dla uproszczenia w tym bloku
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
```

## Plik-007: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/enkoder/mod.rs`

```rust
pub mod geojson;
pub mod rkyv;
pub mod svg2;

// Re-eksport, żeby procesor miał wygodny dostęp
pub use geojson::zapisz as zapisz_geojson;
pub use rkyv::zapisz as zapisz_rkyv;
pub use svg2::zapisz as zapisz_svg;
```

## Plik-008: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/dekoder/mod.rs`

```rust
pub mod cpg;
pub mod dbf;
pub mod prj;
pub mod shp;
pub mod shx;
pub mod version_txt;

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;

/// Surowa geometria w formacie f64 (odzwierciedla dane z dysku)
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
        let kodowanie = cpg::odczytaj_kodowanie(sciezka_bazowa);
        
        let mut reader = shapefile::Reader::from_path(sciezka_bazowa)
            .with_context(|| format!("Nie udało się otworzyć plików SHP/DBF: {}", sciezka_bazowa.display()))?;

        let mut obiekty = Vec::new();

        for result in reader.iter_shapes_and_records() {
            let (shape, record) = result.context("Błąd parsowania rekordu")?;
            
            // Mapujemy ESRI Shape na nasz wspaniały Enum GeoJSON
            if let Some(surowa_geometria) = shp::ekstrahuj_geometrie(&shape) {
                obiekty.push(SurowyObiekt {
                    geometria: surowa_geometria,
                    atrybuty: dbf::ekstrahuj_atrybuty(record, &kodowanie),
                });
            }
        }

        Ok(obiekty)
    }
}
```

## Plik-009: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/dekoder/prj.rs`

```rust
use anyhow::{bail, Result};
use std::fs;
use std::path::Path;

/// Sprawdza, czy projekcja pliku to na pewno WGS84, 
/// by uniknąć matematycznych anomalii.
pub fn waliduj_projekcje(sciezka_shp: &Path) -> Result<()> {
    let sciezka_prj = sciezka_shp.with_extension("prj");
    
    // Jeśli PRJ nie istnieje, pozwalamy przepuścić (często to po prostu WGS84 z góry)
    if let Ok(zawartosc) = fs::read_to_string(&sciezka_prj) {
        // Bardzo prosta heurystyka dla WGS84
        if !zawartosc.contains("WGS_1984") && !zawartosc.contains("WGS 84") {
            bail!("Nieobsługiwana projekcja w pliku PRJ: {}. Oczekiwano WGS84.", sciezka_prj.display());
        }
    }
    
    Ok(())
}
```

## Plik-010: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/transformacje/proj_wgs84.rs`

```rust
use crate::dekoder::SurowaGeometria;
use crate::modele::Geometria;

pub fn normalizuj(surowa: &SurowaGeometria) -> Geometria {
    let (min_lon, max_lat) = (-180.0, 90.0);
    let (lon_range, lat_range) = (360.0, 180.0);

    // Krótki closure (funkcja wbudowana) do spłaszczania matematyki
    let trans = |x: f64, y: f64| -> (f32, f32) {
        #[allow(clippy::cast_possible_truncation)]
        let nx = ((x - min_lon) / lon_range) as f32;
        #[allow(clippy::cast_possible_truncation)]
        let ny = ((max_lat - y) / lat_range) as f32;
        (nx, ny)
    };

    match surowa {
        SurowaGeometria::Point((x, y)) => Geometria::Point(trans(*x, *y)),
        SurowaGeometria::LineString(pts) => Geometria::LineString(pts.iter().map(|(x, y)| trans(*x, *y)).collect()),
        SurowaGeometria::Polygon(rings) => Geometria::Polygon(
            rings.iter().map(|r| r.iter().map(|(x, y)| trans(*x, *y)).collect()).collect()
        ),
        SurowaGeometria::MultiPoint(pts) => Geometria::MultiPoint(pts.iter().map(|(x, y)| trans(*x, *y)).collect()),
        SurowaGeometria::MultiLineString(lines) => Geometria::MultiLineString(
            lines.iter().map(|l| l.iter().map(|(x, y)| trans(*x, *y)).collect()).collect()
        ),
        SurowaGeometria::MultiPolygon(polys) => Geometria::MultiPolygon(
            polys.iter().map(|p| p.iter().map(|r| r.iter().map(|(x, y)| trans(*x, *y)).collect()).collect()).collect()
        ),
    }
}
```

## Plik-011: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/procesor.rs`

```rust
use crate::dekoder::CzytnikGis;
use crate::enkoder::{zapisz_geojson, zapisz_rkyv, zapisz_svg};
use crate::modele::{ObiektGeograficzny, Projekcja, WarstwaWektorowa};
use crate::transformacje::Transformator;

use anyhow::Result;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

pub struct GeoProcessor;

impl GeoProcessor {
    pub fn procesuj_paczke(sciezki: &[PathBuf], dir_out: &Path) -> Result<()> {
        sciezki.par_iter().for_each(|sciezka| {
            if let Err(e) = Self::procesuj_pojedynczy_plik(sciezka, dir_out) {
                eprintln!("[!] Błąd konwersji {}: {e:#}", sciezka.display());
            }
        });
        Ok(())
    }

    fn procesuj_pojedynczy_plik(path: &Path, dir_out: &Path) -> Result<()> {
        let stem = path.file_stem().unwrap().to_string_lossy();

        // 1. Odczyt (Dekoder trzyma już pakiety Geometria + Atrybuty)
        let surowe_obiekty = CzytnikGis::wczytaj_warstwe(path)?;

        // 2. Transformacja (Matematyka)
        let mut obiekty_gotowe = Vec::with_capacity(surowe_obiekty.len());
        for surowy in surowe_obiekty {
            obiekty_gotowe.push(ObiektGeograficzny {
                geometria: Transformator::przelicz_geometrie(&surowy.geometria, Projekcja::WGS84),
                atrybuty: surowy.atrybuty,
            });
        }

        // 3. Model
        let warstwa = WarstwaWektorowa {
            id: stem.to_string(),
            obiekty: obiekty_gotowe,
        };

        // 4. Zapis
        zapisz_rkyv(&warstwa, &dir_out.join(format!("{stem}.rkyv")))?;
        zapisz_svg(&warstwa, &dir_out.join(format!("{stem}.svg")))?;
        zapisz_geojson(&warstwa, &dir_out.join(format!("{stem}.geojson")))?;

        Ok(())
    }
}
```

## Plik-012: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/main.rs`

```rust
use clap::Parser;
use std::fs;
use std::path::PathBuf;
use lib_geo::GeoProcessor; // Upewnij się, że ta nazwa zgadza się z `name` w [lib] w Cargo.toml

#[derive(Parser, Debug)]
#[command(author, version, about = "Błyskawiczny konwerter map SHP -> RKYV/SVG", long_about = None)]
struct Args {
    /// Folder z plikami wejściowymi (.shp)
    #[arg(short, long, default_value = "./data-naturalearth/Vector-Physical")]
    input: PathBuf,

    /// Folder wyjściowy dla .rkyv i .svg
    #[arg(short, long, default_value = "./src/asset")]
    output: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    println!("[*] Uruchamiam nowoczesny konwerter RKYV 0.8.x...");
    
    // Sprawdzamy pełną ścieżkę do folderu wejściowego
    let pelny_folder_we = fs::canonicalize(&args.input).unwrap_or_else(|_| args.input.clone());
    println!("[*] Skanowanie folderu: {}\n", pelny_folder_we.display());

    if !args.output.exists() {
        fs::create_dir_all(&args.output)?;
    }

    let entries = fs::read_dir(&args.input)?;
    let mut pliki_shp = Vec::new();

    // Wypisujemy każdy znaleziony plik
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("shp") {
            // fs::canonicalize rozwija ścieżkę do bezwzględnej (absolutnej) np. A:\...
            let pelna_sciezka = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            
            println!("  [+] Wciągam do kolejki: {}", pelna_sciezka.display());
            pliki_shp.push(path);
        }
    }

    let ilosc = pliki_shp.len();
    println!(); // Pusta linia dla czytelności

    if ilosc == 0 {
        println!("[!] Nie znaleziono żadnych plików .shp w folderze wejściowym.");
        return Ok(());
    }

    println!("[*] Łącznie {} plików dodanych do kolejki.", ilosc);
    println!("[*] Rozpoczynam wielowątkową kompilację (Rayon)...\n");

    // Przekazujemy listę do naszego silnika
    GeoProcessor::procesuj_paczke(&pliki_shp, &args.output)?;

    println!("\n========================================");
    println!("SUKCES! Przygotowano {} warstw.", ilosc);
    println!("========================================");

    Ok(())
}
```

## Plik-013: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/modele.rs`

```rust
use rkyv::{Archive, Deserialize, Serialize};
use std::collections::HashMap;

/// Reprezentuje zdekodowane i ujednolicone dane geograficzne 
/// gotowe do zapisu lub dalszych transformacji.
#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct WarstwaWektorowa {
    /// Nazwa pliku bazowego (identyfikator)
    pub id: String,
    
    /// Geometria wyciągnięta z SHP (znormalizowana)
    pub linie: Vec<Vec<(f32, f32)>>,
    
    /// Atrybuty wyciągnięte z DBF (klucz-wartość), np. "NAME": "Poland"
    /// Używamy ujednoliconego Stringa po zdekodowaniu za pomocą CPG.
    pub atrybuty: Vec<HashMap<String, String>>,
}

/// Typ wyliczeniowy określający obsługiwane układy współrzędnych.
/// Przygotowane pod rozbudowę o rzut Fullera (Dymaxion).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projekcja {
    WGS84,
    Dymaxion, // <--- Tutaj zrobiliśmy miejsce na Twoją przyszłą implementację
}
```

## Plik-014: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/enkoder/rkyv.rs`

```rust
use crate::modele::WarstwaWektorowa;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    // API rkyv 0.8.x
    let bytes = rkyv::to_bytes::<rancor::Error>(warstwa)
        .map_err(|e| anyhow::anyhow!("Błąd kompresji RKYV: {e}"))?;
    
    fs::write(sciezka, bytes)
        .with_context(|| format!("Błąd zapisu pliku RKYV: {}", sciezka.display()))?;
    Ok(())
}
```

## Plik-015: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/dekoder/shp.rs`

```rust
use crate::dekoder::SurowaGeometria;
use shapefile::Shape;

pub fn ekstrahuj_geometrie(shape: &Shape) -> Option<SurowaGeometria> {
    match shape {
        Shape::Point(p) => Some(SurowaGeometria::Point((p.x, p.y))),
        Shape::Polyline(p) => {
            let parts: Vec<Vec<(f64, f64)>> = p.parts().iter()
                .map(|part| part.iter().map(|pt| (pt.x, pt.y)).collect())
                .collect();
            
            if parts.len() == 1 {
                Some(SurowaGeometria::LineString(parts[0].clone()))
            } else {
                Some(SurowaGeometria::MultiLineString(parts))
            }
        },
        Shape::Polygon(p) => {
            let rings: Vec<Vec<(f64, f64)>> = p.rings().iter()
                .map(|r| r.points().iter().map(|pt| (pt.x, pt.y)).collect())
                .collect();
            Some(SurowaGeometria::Polygon(rings))
        },
        Shape::Multipoint(m) => {
            let points: Vec<(f64, f64)> = m.points().iter().map(|pt| (pt.x, pt.y)).collect();
            Some(SurowaGeometria::MultiPoint(points))
        },
        // Ignorujemy wymiary Z i M (3D), zwracamy None
        _ => None,
    }
}
```

## Plik-016: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/dekoder/cpg.rs`

```rust
use std::fs;
use std::path::Path;

/// Odczytuje kodowanie znaków z pliku .cpg. Zwraca nazwę kodowania.
pub fn odczytaj_kodowanie(sciezka_shp: &Path) -> String {
    let sciezka_cpg = sciezka_shp.with_extension("cpg");
    
    // Jeśli plik istnieje, czytamy go. Jak nie - zakładamy "UTF-8"
    if let Ok(zawartosc) = fs::read_to_string(sciezka_cpg) {
        zawartosc.trim().to_string()
    } else {
        "UTF-8".to_string()
    }
}
```

## Plik-017: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/transformacje/proj_dymaxion.rs`

```rust
/// Zaawansowany rzut Dymaxion (Fuller).
/// Rozkłada kulę ziemską na dwudziestościan foremny.
pub fn normalizuj(_surowe_ksztalty: &[Vec<Vec<(f64, f64)>>]) -> Vec<Vec<(f32, f32)>> {
    unimplemented!("Matematyka rzutu Fullera jest w trakcie implementacji!");
}
```

## Plik-018: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/enkoder/svg2.rs`

```rust
use crate::modele::{Geometria, WarstwaWektorowa};
use anyhow::{Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    let mut svg_elements = String::with_capacity(1024 * 64);

    // Pomocnicza funkcja do dopisywania punktów do stringa
    let buduj_sciezke = |punkty: &[(f32, f32)], d: &mut String| {
        if let Some(first) = punkty.first() {
            let _ = write!(d, "M {:.4} {:.4}", first.0, first.1);
            for [_, p2] in punkty.array_windows() {
                let _ = write!(d, " L {:.4} {:.4}", p2.0, p2.1);
            }
        }
    };

    for obiekt in &warstwa.obiekty {
        let mut d = String::new();
        
        // Zgodnie z typem geometrii, rysujemy ścieżki
        match &obiekt.geometria {
            Geometria::LineString(pts) => buduj_sciezke(pts, &mut d),
            Geometria::MultiLineString(lines) | Geometria::Polygon(lines) => {
                for line in lines { buduj_sciezke(line, &mut d); }
            },
            Geometria::MultiPolygon(polys) => {
                for poly in polys {
                    for ring in poly { buduj_sciezke(ring, &mut d); }
                }
            },
            _ => {} // Punkty pomijamy w SVG linii brzegowej
        }

        if !d.is_empty() {
            let _ = writeln!(svg_elements, "<path d=\"{d}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.001\"/>");
        }
    }

    let svg_full = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1">
  <rect id="ramka" width="1" height="1" fill="none" stroke="none" />
{svg_elements}</svg>"#
    );

    fs::write(sciezka, svg_full).with_context(|| format!("Błąd zapisu SVG: {}", sciezka.display()))?;
    Ok(())
}
```

## Plik-019: `A:/A-JAN/git-rust/j-Cis/libs-utl/cargo-geo/src/lib/dekoder/dbf.rs`

```rust
use shapefile::dbase::Record; // <-- ZMIANA: używamy wbudowanego modułu dbase
use std::collections::HashMap;

/// Wyciąga atrybuty z rekordu bazy dBase (.dbf)
pub fn ekstrahuj_atrybuty(record: Record, _kodowanie: &str) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    
    for (klucz, wartosc) in record {
        // wartosc to dbase::FieldValue, które implementuje Display
        mapa.insert(klucz, wartosc.to_string());
    }
    
    mapa
}
```

---
> 🚀 Raport wygenerowany przy użyciu [cargo-plot](https://crates.io/crates/cargo-plot) | Źródło: [GitHub](https://github.com/j-Cis/cargo-plot)

