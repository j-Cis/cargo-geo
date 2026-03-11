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
