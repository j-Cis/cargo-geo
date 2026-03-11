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