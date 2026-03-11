# RAPORT 2026Q1D070W11_Wed11Mar_145145635

**Wywołana komenda:**
```bash
C:\Users\GEPIDEN\.cargo\bin\cargo-plot.exe plot doc --out-dir other --out d --print-command --watermark none -w binary --weight-precision 5 --no-dir-weight -T files-first -e ./other/ -e *.lock -e *.gitignore -e *.gitkeep -e ./test/
```

```text
[KiB 1.444] ├──• ⚙️ Cargo.toml
            └──┬ 📂 src
[  B 818.0]    ├──• 🦀 main.rs
               ├──┬ 📂 cli
[KiB 1.698]    │  ├──• 🦀 args.rs
[KiB 5.346]    │  └──• 🦀 mod.rs
               └──┬ 📂 lib
[  B 207.0]       ├──• 🦀 mod.rs
[KiB 1.255]       ├──• 🦀 modele.rs
[KiB 2.639]       ├──• 🦀 procesor.rs
                  ├──┬ 📂 dekoder
[  B 440.0]       │  ├──• 🦀 filetype_cpg.rs
[  B 656.0]       │  ├──• 🦀 filetype_dbf_shp.rs
[  B 727.0]       │  ├──• 🦀 filetype_prj.rs
[KiB 1.198]       │  ├──• 🦀 filetype_shp.rs
[  B 655.0]       │  ├──• 🦀 filetype_shx_shp.rs
[  B 521.0]       │  ├──• 🦀 filetype_versiontxt.rs
[KiB 3.078]       │  └──• 🦀 mod.rs
                  ├──┬ 📂 enkoder
[KiB 1.540]       │  ├──• 🦀 filetype_geojson.rs
[  B 457.0]       │  ├──• 🦀 filetype_rkyv.rs
[KiB 2.094]       │  ├──• 🦀 filetype_svg2.rs
[KiB 7.408]       │  ├──• 🦀 filetype_topojson.rs
[  B 368.0]       │  └──• 🦀 mod.rs
                  └──┬ 📂 transformacje
[  B 460.0]          ├──• 🦀 mod.rs
[  B 319.0]          ├──• 🦀 proj_dymaxion.rs
[KiB 1.486]          └──• 🦀 proj_wgs84.rs
```

## Plik-RustLibPub_03: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/dekoder/filetype_prj.rs`

```rust
use anyhow::{Result, bail};
use std::fs;
use std::path::Path;

/// Sprawdza, czy projekcja pliku to na pewno WGS84,
/// by uniknąć matematycznych anomalii.
pub fn wczytaj(sciezka_shp: &Path) -> Result<()> {
    let sciezka_prj = sciezka_shp.with_extension("prj");

    // Jeśli PRJ nie istnieje, pozwalamy przepuścić (często to po prostu WGS84 z góry)
    if let Ok(zawartosc) = fs::read_to_string(&sciezka_prj) {
        // Bardzo prosta heurystyka dla WGS84
        if !zawartosc.contains("WGS_1984") && !zawartosc.contains("WGS 84") {
            bail!(
                "Nieobsługiwana projekcja w pliku PRJ: {}. Oczekiwano WGS84.",
                sciezka_prj.display()
            );
        }
    }

    Ok(())
}

```

## Plik-RustLibPub_06: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/dekoder/filetype_versiontxt.rs`

```rust
use std::fs;
use std::path::Path;

/// Odczytuje wersję paczki danych z pliku .VERSION.txt (np. "5.0.0-pre9").
#[must_use]
pub fn wczytaj(sciezka_shp: &Path) -> Option<String> {
    // Uwaga: with_extension zamieni "plik.shp" na "plik.VERSION.txt"
    let sciezka_ver = sciezka_shp.with_extension("VERSION.txt");

    if let Ok(zawartosc) = fs::read_to_string(&sciezka_ver) {
        let wersja = zawartosc.trim().to_string();
        if !wersja.is_empty() {
            return Some(wersja);
        }
    }

    None
}

```

## Plik-RustLibPub_08: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/enkoder/filetype_rkyv.rs`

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

## Plik-RustLibPub_09: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/enkoder/filetype_svg2.rs`

```rust
use crate::modele::{Geometria, WarstwaWektorowa};
use anyhow::{Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    let mut svg_elements = String::with_capacity(1024 * 64);

    let buduj_sciezke = |punkty: &[(f32, f32)], d: &mut String| {
        if let Some(first) = punkty.first() {
            // X: dodajemy 180, żeby przesunąć (-180..180) na (0..360)
            // Y: 90 - lat, żeby odwrócić oś Y (biegun N jest na Y=0) i zrzucić w dół
            let _ = write!(d, "M {:.4} {:.4}", first.0 + 180.0, 90.0 - first.1);
            for [_, p2] in punkty.array_windows() {
                let _ = write!(d, " L {:.4} {:.4}", p2.0 + 180.0, 90.0 - p2.1);
            }
        }
    };

    for obiekt in &warstwa.obiekty {
        let mut d = String::new();

        match &obiekt.geometria {
            Geometria::LineString(pts) => buduj_sciezke(pts, &mut d),
            Geometria::MultiLineString(lines) | Geometria::Polygon(lines) => {
                for line in lines {
                    buduj_sciezke(line, &mut d);
                }
            }
            Geometria::MultiPolygon(polys) => {
                for poly in polys {
                    for ring in poly {
                        buduj_sciezke(ring, &mut d);
                    }
                }
            }
            _ => {}
        }

        if !d.is_empty() {
            // Zmieniliśmy grubość linii na 0.1, bo nasze płótno jest teraz 360x większe!
            let _ = writeln!(
                svg_elements,
                "<path d=\"{d}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.1\"/>"
            );
        }
    }

    // Nowy viewBox: 360 jednostek szerokości, 180 jednostek wysokości
    let svg_full = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 180">
  <rect id="ramka" width="360" height="180" fill="none" stroke="none" />
{svg_elements}</svg>"#
    );

    fs::write(sciezka, svg_full)
        .with_context(|| format!("Błąd zapisu SVG: {}", sciezka.display()))?;
    Ok(())
}

```

## Plik-RustLibPub_07: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/enkoder/filetype_geojson.rs`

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

```

## Plik-RustLibPub_10: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/enkoder/filetype_topojson.rs`

```rust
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
```

## Plik-RustLibMod_00: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/enkoder/mod.rs`

```rust
pub mod filetype_geojson;
pub mod filetype_rkyv;
pub mod filetype_svg2;
pub mod filetype_topojson;

// Re-eksport, żeby procesor miał wygodny dostęp, krótkimi nazwami
pub use filetype_geojson::zapisz as zapisz_geojson;
pub use filetype_rkyv::zapisz as zapisz_rkyv;
pub use filetype_svg2::zapisz as zapisz_svg;
pub use filetype_topojson::zapisz as zapisz_topojson;

```

## Plik-RustLibMod_00: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/mod.rs`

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

## Plik-RustLibPub_01: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/dekoder/filetype_cpg.rs`

```rust
use std::fs;
use std::path::Path;

/// Odczytuje kodowanie znaków z pliku .cpg. Zwraca nazwę kodowania.
#[must_use]
pub fn wczytaj(sciezka_shp: &Path) -> String {
    let sciezka_cpg = sciezka_shp.with_extension("cpg");

    // Jeśli plik istnieje, czytamy go. Jak nie - zakładamy "UTF-8"
    if let Ok(zawartosc) = fs::read_to_string(sciezka_cpg) {
        zawartosc.trim().to_string()
    } else {
        "UTF-8".to_string()
    }
}

```

## Plik-RustLibPub_12: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/procesor.rs`

```rust
use crate::dekoder::CzytnikGis;
use crate::enkoder::{zapisz_geojson, zapisz_rkyv, zapisz_svg, zapisz_topojson};
use crate::modele::{Konfiguracja, ObiektGeograficzny, WarstwaWektorowa};
use crate::transformacje::Transformator;

use anyhow::Result;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

pub struct GeoProcessor;

impl GeoProcessor {
    pub fn procesuj_paczke(sciezki: &[PathBuf], dir_out: &Path, konf: &Konfiguracja) -> Result<()> {
        sciezki.par_iter().for_each(|sciezka| {
            // Zmiana: Bezpieczne wyciągnięcie nazwy pliku bez unwrap()
            let nazwa = sciezka.file_stem().map_or_else(
                || "nieznany_plik".to_string(),
                |s| s.to_string_lossy().to_string(),
            );

            match Self::procesuj_pojedynczy_plik(sciezka, dir_out, konf) {
                // Zmiana: Nowoczesne zmienne wewnątrz stringa (zgodnie z zaleceniami Clippy)
                Ok(ilosc) => println!("  [✓] Zakończono: {nazwa:<35} (Zapisano obiektów: {ilosc})"),
                Err(e) => eprintln!("  [!] Błąd konwersji {}: {e:#}", sciezka.display()),
            }
        });
        Ok(())
    }

    fn procesuj_pojedynczy_plik(path: &Path, dir_out: &Path, konf: &Konfiguracja) -> Result<usize> {
        let stem = path.file_stem().unwrap().to_string_lossy();

        // Odczyt z wykorzystaniem konfiguracji
        let surowe_obiekty = CzytnikGis::wczytaj_warstwe(path, konf)?;
        let ilosc_obiektow = surowe_obiekty.len();

        if ilosc_obiektow == 0 {
            return Ok(0);
        } // Zabezpieczenie na wyłączony rdzeń

        // Transformacja matematyczna używa docelowej projekcji z CLI
        let mut obiekty_gotowe = Vec::with_capacity(ilosc_obiektow);
        for surowy in surowe_obiekty {
            obiekty_gotowe.push(ObiektGeograficzny {
                geometria: Transformator::przelicz_geometrie(&surowy.geometria, konf.out_proj),
                atrybuty: surowy.atrybuty,
            });
        }

        let warstwa = WarstwaWektorowa {
            id: stem.to_string(),
            obiekty: obiekty_gotowe,
        };

        // Enkodery generują pliki TYLKO gdy flaga na to zezwala
        if konf.make_rkyv {
            zapisz_rkyv(&warstwa, &dir_out.join(format!("{stem}.rkyv")))?;
        }
        if konf.make_svg {
            zapisz_svg(&warstwa, &dir_out.join(format!("{stem}.svg")))?;
        }
        if konf.make_geojson {
            zapisz_geojson(&warstwa, &dir_out.join(format!("{stem}.geojson")))?;
        }
        if konf.make_topojson {
            zapisz_topojson(&warstwa, &dir_out.join(format!("{stem}.topojson")))?;
        }

        Ok(ilosc_obiektow)
    }
}

```

## Plik-FileRs_01: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/cli/args.rs`

```rust
#![allow(clippy::struct_excessive_bools)]
use clap::{Parser, ValueEnum};
use lib_geo::modele::Projekcja;
use std::path::PathBuf;

#[derive(ValueEnum, Clone, Debug)]
pub enum ArgProjekcja {
    Wgs84,
    Dymaxion,
}

impl From<ArgProjekcja> for Projekcja {
    fn from(arg: ArgProjekcja) -> Self {
        match arg {
            ArgProjekcja::Wgs84 => Projekcja::WGS84,
            ArgProjekcja::Dymaxion => Projekcja::Dymaxion,
        }
    }
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Kombajn GIS: SHP -> TopoJSON/GeoJSON/RKYV/SVG", long_about = None)]
pub struct Args {
    #[arg(long, default_value = "./test")]
    pub dir_maps: PathBuf,

    #[arg(long)]
    pub output: Option<PathBuf>,

    // --- SELECT FLAGS (Pojedyncze) ---
    #[arg(long)]
    pub select_shp_shx_dbf: bool,
    #[arg(long)]
    pub select_prj: bool,
    #[arg(long)]
    pub select_cpg: bool,
    #[arg(long)]
    pub select_versiontxt: bool, // Zmieniona nazwa

    // --- COMBO SELECT FLAGS (Kombajny) ---
    #[arg(long)]
    pub select_shp_shx_dbf_prj_cpg: bool,
    #[arg(long)]
    pub select_shp_shx_dbf_prj_cpg_versiontxt: bool,

    // --- MAKE FLAGS ---
    #[arg(long)]
    pub make_geojson: bool,
    #[arg(long)]
    pub make_topojson: bool,
    #[arg(long)]
    pub make_svg_2: bool,
    #[arg(long)]
    pub make_rkyv: bool,

    // --- PROJEKCJE ---
    #[arg(long, value_enum, default_value_t = ArgProjekcja::Wgs84)]
    pub out_proj: ArgProjekcja,
    #[arg(long, value_enum, default_value_t = ArgProjekcja::Wgs84)]
    pub in_proj: ArgProjekcja,

    // --- FALLBACKI ---
    #[arg(long, default_value = "UTF-8")]
    pub in_encoding: String,
    #[arg(long, default_value = "unknown")]
    pub in_version: String,
}

```

## Plik-RustLibPub_02: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/dekoder/filetype_dbf_shp.rs`

```rust
use shapefile::dbase::Record;
use std::collections::HashMap;

/// Wyciąga atrybuty z rekordu bazy dBase (.dbf) i czyści je ze "śmieci".
#[must_use]
pub fn wczytaj(record: Record, _kodowanie: &str) -> HashMap<String, String> {
    let mut mapa = HashMap::new();

    for (klucz, wartosc) in record {
        // Zamieniamy na stringa i obcinamy białe znaki, które DBF dodaje na siłę
        let czysta_wartosc = wartosc.to_string().trim().to_string();

        // Nie wrzucamy do GeoJSONa pustych wartości, żeby oszczędzić miejsce
        if !czysta_wartosc.is_empty() {
            mapa.insert(klucz, czysta_wartosc);
        }
    }

    mapa
}

```

## Plik-RustLibMod_00: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/transformacje/mod.rs`

```rust
pub mod proj_dymaxion;
pub mod proj_wgs84;

use crate::dekoder::SurowaGeometria;
use crate::modele::{Geometria, Projekcja};

pub struct Transformator;

impl Transformator {
    #[must_use]
    pub fn przelicz_geometrie(surowa: &SurowaGeometria, projekcja: Projekcja) -> Geometria {
        match projekcja {
            Projekcja::WGS84 => proj_wgs84::normalizuj(surowa),
            Projekcja::Dymaxion => proj_dymaxion::normalizuj(surowa),
        }
    }
}

```

## Plik-RustLibMod_00: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/dekoder/mod.rs`

```rust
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

```

## Plik-RustLibPub_13: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/transformacje/proj_dymaxion.rs`

```rust
use crate::dekoder::SurowaGeometria;
use crate::modele::Geometria;

/// Zaawansowany rzut Dymaxion (Fuller).
/// Rozkłada kulę ziemską na dwudziestościan foremny.
#[must_use]
pub fn normalizuj(_surowa: &SurowaGeometria) -> Geometria {
    unimplemented!("Matematyka rzutu Fullera jest w trakcie implementacji!");
}

```

## Plik-RustLibPub_14: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/transformacje/proj_wgs84.rs`

```rust
use crate::dekoder::SurowaGeometria;
use crate::modele::Geometria;

#[must_use]
pub fn normalizuj(surowa: &SurowaGeometria) -> Geometria {
    // Brak sztucznego skalowania! Po prostu konwertujemy f64 na f32
    let trans = |x: f64, y: f64| -> (f32, f32) {
        #[allow(clippy::cast_possible_truncation)]
        (x as f32, y as f32)
    };

    match surowa {
        SurowaGeometria::Point((x, y)) => Geometria::Point(trans(*x, *y)),
        SurowaGeometria::LineString(pts) => {
            Geometria::LineString(pts.iter().map(|(x, y)| trans(*x, *y)).collect())
        }
        SurowaGeometria::Polygon(rings) => Geometria::Polygon(
            rings
                .iter()
                .map(|r| r.iter().map(|(x, y)| trans(*x, *y)).collect())
                .collect(),
        ),
        SurowaGeometria::MultiPoint(pts) => {
            Geometria::MultiPoint(pts.iter().map(|(x, y)| trans(*x, *y)).collect())
        }
        SurowaGeometria::MultiLineString(lines) => Geometria::MultiLineString(
            lines
                .iter()
                .map(|l| l.iter().map(|(x, y)| trans(*x, *y)).collect())
                .collect(),
        ),
        SurowaGeometria::MultiPolygon(polys) => Geometria::MultiPolygon(
            polys
                .iter()
                .map(|p| {
                    p.iter()
                        .map(|r| r.iter().map(|(x, y)| trans(*x, *y)).collect())
                        .collect()
                })
                .collect(),
        ),
    }
}

```

## Plik-TomlCargo: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/Cargo.toml`

```toml
[package]
name = "cargo-geo"
version = "0.1.0-alpha.2"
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
rkyv = { version = "0.8.15", features = ["bytecheck", "std"] }
rancor = "0.1.1"

# Przetwarzanie danych (LIB)
shapefile = { git = "https://github.com/tmontaigu/shapefile-rs.git" }
geojson = "0.24.2"
rayon = "1.11.0"                                                      # Do równoległego przetwarzania setek plików
anyhow = "1.0.102"                                                    # Do wygodnej obsługi błędów

# Zależności tylko dla CLI (opcjonalne)
clap = { version = "4.5", features = ["derive", "cargo"], optional = true }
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

# Nowość 1.94 & TOML1.1: linty bezpośrednio w Cargo.toml
[lints.rust]
unsafe_code = "forbid"
unused_imports = "warn"

[lints.clippy]
pedantic = "warn"

```

## Plik-RustBin_01: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/main.rs`

```rust
// use std::env;

mod cli;
// mod tui; // <- odkomentujesz, jak będziesz dodawał terminalowy interfejs graficzny!

fn main() -> anyhow::Result<()> {
    // [QoL Fix]: Jeśli uruchomiono binarkę bez żadnych argumentów (czyli tablica args ma tylko 1 element: ścieżkę do pliku .exe)
    // pomijamy walidację Clapa i (docelowo) odpalamy TUI.
    // let args: Vec<String> = env::args().collect();

    // if args.len() <= 1 {
    //     println!("[*] Tryb interaktywny (TUI) nie jest jeszcze zaimplementowany.");
    //     println!("[*] Użyj 'cargo-geo --help' aby zobaczyć listę flag, lub uruchom program normalnie z argumentami.");
    //     // tui::run_tui()?;
    //     return Ok(());
    // }

    // Jeśli są argumenty, pozwalamy modułowi CLI i bibliotece clap przejąć stery
    cli::run_cli()
}

```

## Plik-RustLibPub_11: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/modele.rs`

```rust
use rkyv::{Archive, Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub enum Geometria {
    Point((f32, f32)),
    LineString(Vec<(f32, f32)>),
    Polygon(Vec<Vec<(f32, f32)>>),
    MultiPoint(Vec<(f32, f32)>),
    MultiLineString(Vec<Vec<(f32, f32)>>),
    MultiPolygon(Vec<Vec<Vec<(f32, f32)>>>),
    // GeometryCollection(Vec<Geometria>),
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct ObiektGeograficzny {
    pub geometria: Geometria,
    pub atrybuty: HashMap<String, String>,
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct WarstwaWektorowa {
    pub id: String,
    pub obiekty: Vec<ObiektGeograficzny>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projekcja {
    WGS84,
    Dymaxion,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone)]
pub struct Konfiguracja {
    pub select_shp_shx_dbf: bool,
    pub select_prj: bool,
    pub select_cpg: bool,
    pub select_versiontxt: bool,

    pub make_geojson: bool,
    pub make_topojson: bool,
    pub make_svg: bool,
    pub make_rkyv: bool,

    pub out_proj: Projekcja,
    pub in_proj_fallback: Projekcja,
    pub in_encoding_fallback: String,
    pub in_version_fallback: String,
}

```

## Plik-FileRs_02: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/cli/mod.rs`

```rust
pub mod args;

use args::Args;
use clap::Parser;
use lib_geo::GeoProcessor;
use lib_geo::modele::Konfiguracja;
use std::fs;

#[allow(clippy::too_many_lines)]
pub fn run_cli() -> anyhow::Result<()> {
    let args = Args::parse();
    let folder_wyjsciowy = args.output.unwrap_or_else(|| args.dir_maps.clone());

    // 1. Rozpakowujemy flagi kombajny
    let mut sel_shp = args.select_shp_shx_dbf;
    let mut sel_prj = args.select_prj;
    let mut sel_cpg = args.select_cpg;
    let mut sel_ver = args.select_versiontxt;

    if args.select_shp_shx_dbf_prj_cpg {
        sel_shp = true;
        sel_prj = true;
        sel_cpg = true;
    }
    if args.select_shp_shx_dbf_prj_cpg_versiontxt {
        sel_shp = true;
        sel_prj = true;
        sel_cpg = true;
        sel_ver = true;
    }

    // 2. Weryfikujemy, czy cokolwiek wybrano
    let any_select = sel_shp || sel_prj || sel_cpg || sel_ver;
    let any_make = args.make_geojson || args.make_topojson || args.make_svg_2 || args.make_rkyv;

    println!("[*] Uruchamiam nowoczesny konwerter GIS...\n");

    // --- NOWA LOGIKA: Puste Select (Wyświetlamy pomoc i kończymy) ---
    if !any_select {
        println!("[!] Nie podano żadnych flag wejściowych (--select-*).");
        println!("    Określ, które pliki źródłowe mają zostać załadowane.");
        println!("    Dostępne opcje (pojedyncze):");
        println!("      --select-shp-shx-dbf");
        println!("      --select-prj");
        println!("      --select-cpg");
        println!("      --select-versiontxt");
        println!("    Lub wygodne kombajny:");
        println!("      --select-shp-shx-dbf-prj-cpg");
        println!("      --select-shp-shx-dbf-prj-cpg-versiontxt");
        println!("    (W przyszłości również --select-geojson)\n");
        println!("    Aby wygenerować pliki użyj również flag --make-* (np. --make-geojson).");
        return Ok(());
    }

    // --- NOWA LOGIKA: Puste Make (Dry-Run) ---
    if !any_make {
        println!("  [!] TRYB DRY-RUN: Nie podano flag wyjściowych (--make-*).");
        println!(
            "  [!] Dane zostaną wczytane i przetworzone, ale NIE ZOSTANĄ zapisane na dysku.\n"
        );
    }

    // Skoro wymuszamy explicit, rezygnujemy z `|| !any_select` i `|| !any_make`
    let konf = Konfiguracja {
        select_shp_shx_dbf: sel_shp,
        select_prj: sel_prj,
        select_cpg: sel_cpg,
        select_versiontxt: sel_ver,

        make_geojson: args.make_geojson,
        make_topojson: args.make_topojson,
        make_svg: args.make_svg_2,
        make_rkyv: args.make_rkyv,

        out_proj: args.out_proj.into(),
        in_proj_fallback: args.in_proj.into(),
        in_encoding_fallback: args.in_encoding,
        in_version_fallback: args.in_version,
    };

    let pelny_folder_we =
        fs::canonicalize(&args.dir_maps).unwrap_or_else(|_| args.dir_maps.clone());
    println!("[*] Folder wejściowy: {}", pelny_folder_we.display());
    println!("[*] Folder wyjściowy: {}\n", folder_wyjsciowy.display());

    if !folder_wyjsciowy.exists() {
        fs::create_dir_all(&folder_wyjsciowy)?;
    }

    let entries = fs::read_dir(&args.dir_maps)?;
    let mut pliki_shp = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("shp") {
            let p = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            let pad = "                          ";

            println!("  [+] Wciągam do kolejki: {} (rdzeń ESRI)", p.display());

            if konf.select_shp_shx_dbf {
                let shx = p.with_extension("shx");
                let dbf = p.with_extension("dbf");
                if shx.exists() {
                    println!("{}{}", pad, shx.display());
                }
                if dbf.exists() {
                    println!("{}{}", pad, dbf.display());
                }
            }

            if konf.select_prj || konf.select_cpg || konf.select_versiontxt {
                println!("{pad}  + ekstra metadane (zależne od flag):");
                let prj = p.with_extension("prj");
                let cpg = p.with_extension("cpg");
                let ver = p.with_extension("VERSION.txt");

                if konf.select_prj && prj.exists() {
                    println!("{}    - {}", pad, prj.display());
                }
                if konf.select_cpg && cpg.exists() {
                    println!("{}    - {}", pad, cpg.display());
                }
                if konf.select_versiontxt && ver.exists() {
                    println!("{}    - {}", pad, ver.display());
                }
            }
            println!();
            pliki_shp.push(path);
        }
    }

    if pliki_shp.is_empty() {
        return Ok(());
    }
    GeoProcessor::procesuj_paczke(&pliki_shp, &folder_wyjsciowy, &konf)?;

    if any_make {
        println!("\n========================================");
        println!("SUKCES! Przygotowano {} warstw.", pliki_shp.len());
        println!("Zapisano do: {}", folder_wyjsciowy.display());
        println!("========================================");
    } else {
        println!("\n========================================");
        println!(
            "SUKCES (DRY-RUN)! Przeanalizowano {} warstw bez zapisu.",
            pliki_shp.len()
        );
        println!("========================================");
    }

    Ok(())
}

```

## Plik-RustLibPub_05: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/dekoder/filetype_shx_shp.rs`

```rust
use anyhow::Result;
use std::path::Path;

pub fn wczytaj(sciezka_bazowa: &Path) -> Result<()> {
    // Zmieniona nazwa argumentu na sciezka_bazowa, by uniknąć konfliktu nazw
    let sciezka_shx = sciezka_bazowa.with_extension("shx");
    let sciezka_dbf = sciezka_bazowa.with_extension("dbf");

    if !sciezka_shx.exists() {
        return Err(anyhow::anyhow!(
            "Brak krytycznego pliku .shx dla {}",
            sciezka_bazowa.display()
        ));
    }
    if !sciezka_dbf.exists() {
        return Err(anyhow::anyhow!(
            "Brak krytycznego pliku .dbf dla {}",
            sciezka_bazowa.display()
        ));
    }

    Ok(())
}

```

## Plik-RustLibPub_04: `A:/A-JAN/git-rust/j-Cis/libs-util/cargo-geo/src/lib/dekoder/filetype_shp.rs`

```rust
use crate::dekoder::SurowaGeometria;
use shapefile::Shape;

#[must_use]
pub fn wczytaj(shape: &Shape) -> Option<SurowaGeometria> {
    match shape {
        Shape::Point(p) => Some(SurowaGeometria::Point((p.x, p.y))),
        Shape::Polyline(p) => {
            let parts: Vec<Vec<(f64, f64)>> = p
                .parts()
                .iter()
                .map(|part| part.iter().map(|pt| (pt.x, pt.y)).collect())
                .collect();

            if parts.len() == 1 {
                Some(SurowaGeometria::LineString(parts[0].clone()))
            } else {
                Some(SurowaGeometria::MultiLineString(parts))
            }
        }
        Shape::Polygon(p) => {
            let rings: Vec<Vec<(f64, f64)>> = p
                .rings()
                .iter()
                .map(|r| r.points().iter().map(|pt| (pt.x, pt.y)).collect())
                .collect();
            Some(SurowaGeometria::Polygon(rings))
        }
        Shape::Multipoint(m) => {
            let points: Vec<(f64, f64)> = m.points().iter().map(|pt| (pt.x, pt.y)).collect();
            Some(SurowaGeometria::MultiPoint(points))
        }
        // Ignorujemy wymiary Z i M (3D), zwracamy None
        _ => None,
    }
}

```

