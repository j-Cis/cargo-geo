use crate::dekoder::CzytnikGis;
use crate::enkoder::{zapisz_geojson,zapisz_topojson, zapisz_rkyv, zapisz_svg};
use crate::modele::{ObiektGeograficzny, Projekcja, WarstwaWektorowa};
use crate::transformacje::Transformator;

use anyhow::Result;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

pub struct GeoProcessor;

impl GeoProcessor {
    pub fn procesuj_paczke(sciezki: &[PathBuf], dir_out: &Path) -> Result<()> {
        // Przetwarzamy równolegle za pomocą Rayona
        sciezki.par_iter().for_each(|sciezka| {
            let nazwa = sciezka.file_stem().unwrap().to_string_lossy();
            
            match Self::procesuj_pojedynczy_plik(sciezka, dir_out) {
                Ok(ilosc_obiektow) => {
                    // Wyrównujemy tekst do 35 znaków ({:<35}), żeby statystyki tworzyły ładną kolumnę
                    println!("  [✓] Zakończono: {:<35} (Zapisano obiektów: {})", nazwa, ilosc_obiektow);
                }
                Err(e) => {
                    eprintln!("  [!] Błąd konwersji {}: {e:#}", sciezka.display());
                }
            }
        });
        Ok(())
    }

    // Zmieniliśmy typ zwracany na Result<usize>, aby przekazać wyżej liczbę elementów
    fn procesuj_pojedynczy_plik(path: &Path, dir_out: &Path) -> Result<usize> {
        let stem = path.file_stem().unwrap().to_string_lossy();

        // 1. Odczyt
        let surowe_obiekty = CzytnikGis::wczytaj_warstwe(path)?;
        let ilosc_obiektow = surowe_obiekty.len();

        // 2. Transformacja
        let mut obiekty_gotowe = Vec::with_capacity(ilosc_obiektow);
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
        zapisz_topojson(&warstwa, &dir_out.join(format!("{stem}.topojson")))?;

        Ok(ilosc_obiektow)
    }
}