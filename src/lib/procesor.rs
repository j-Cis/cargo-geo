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
