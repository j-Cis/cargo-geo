use anyhow::{bail, Result};
use std::path::Path;

/// Weryfikuje obecność pliku indeksu (.shx).
/// Plik ten jest niezbędny dla parsera do szybkiego przeskakiwania po rekordach.
pub fn waliduj_indeks(sciezka_shp: &Path) -> Result<()> {
    let sciezka_shx = sciezka_shp.with_extension("shx");
    
    if !sciezka_shx.exists() {
        bail!(
            "Brak krytycznego pliku indeksu (.shx) dla warstwy: {}. Plik .shp nie może być poprawnie odczytany bez indeksu.", 
            sciezka_shp.display()
        );
    }
    
    Ok(())
}