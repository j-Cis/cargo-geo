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
