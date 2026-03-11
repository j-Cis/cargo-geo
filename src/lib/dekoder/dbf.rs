use shapefile::dbase::Record;
use std::collections::HashMap;

/// Wyciąga atrybuty z rekordu bazy dBase (.dbf) i czyści je ze "śmieci".
pub fn ekstrahuj_atrybuty(record: Record, _kodowanie: &str) -> HashMap<String, String> {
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