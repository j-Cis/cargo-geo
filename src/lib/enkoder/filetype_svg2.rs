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
