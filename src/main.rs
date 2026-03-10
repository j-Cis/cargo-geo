use clap::Parser;
use std::fs;
use std::path::PathBuf;
use lib_geo::GeoProcessor; // Upewnij się, że ta nazwa zgadza się z `name` w [lib] w Cargo.toml

#[derive(Parser, Debug)]
#[command(author, version, about = "Błyskawiczny konwerter map SHP -> RKYV/SVG", long_about = None)]
struct Args {
    /// Folder z plikami wejściowymi (.shp)
    #[arg(short, long, default_value = "./data-naturalearth/Vector-Physical")]
    input: PathBuf,

    /// Folder wyjściowy dla .rkyv i .svg
    #[arg(short, long, default_value = "./src/asset")]
    output: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    println!("[*] Uruchamiam nowoczesny konwerter RKYV 0.8.x...");
    
    // Sprawdzamy pełną ścieżkę do folderu wejściowego
    let pelny_folder_we = fs::canonicalize(&args.input).unwrap_or_else(|_| args.input.clone());
    println!("[*] Skanowanie folderu: {}\n", pelny_folder_we.display());

    if !args.output.exists() {
        fs::create_dir_all(&args.output)?;
    }

    let entries = fs::read_dir(&args.input)?;
    let mut pliki_shp = Vec::new();

    // Wypisujemy każdy znaleziony plik
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("shp") {
            // fs::canonicalize rozwija ścieżkę do bezwzględnej (absolutnej) np. A:\...
            let pelna_sciezka = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            
            println!("  [+] Wciągam do kolejki: {}", pelna_sciezka.display());
            pliki_shp.push(path);
        }
    }

    let ilosc = pliki_shp.len();
    println!(); // Pusta linia dla czytelności

    if ilosc == 0 {
        println!("[!] Nie znaleziono żadnych plików .shp w folderze wejściowym.");
        return Ok(());
    }

    println!("[*] Łącznie {} plików dodanych do kolejki.", ilosc);
    println!("[*] Rozpoczynam wielowątkową kompilację (Rayon)...\n");

    // Przekazujemy listę do naszego silnika
    GeoProcessor::procesuj_paczke(&pliki_shp, &args.output)?;

    println!("\n========================================");
    println!("SUKCES! Przygotowano {} warstw.", ilosc);
    println!("========================================");

    Ok(())
}