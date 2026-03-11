use std::fs;
use std::path::Path;

/// Odczytuje wersję paczki danych z pliku .VERSION.txt (np. "5.0.0-pre9").
pub fn odczytaj_wersje(sciezka_shp: &Path) -> Option<String> {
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