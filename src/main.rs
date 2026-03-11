use clap::Parser;
use std::fs;
use std::path::PathBuf;
use lib_geo::GeoProcessor;

#[derive(Parser, Debug)]
#[command(author, version, about = "Błyskawiczny konwerter map SHP -> RKYV/SVG", long_about = None)]
struct Args {
    /// Folder z plikami wejściowymi (.shp)
    #[arg(short, long, default_value = "./test")]
    input: PathBuf,

    /// Folder wyjściowy (jeśli nie podasz, wypluje w tym samym folderze co wejściowy)
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let folder_wyjsciowy = args.output.unwrap_or_else(|| args.input.clone());

    println!("[*] Uruchamiam nowoczesny konwerter RKYV 0.8.x...");
    
    let pelny_folder_we = fs::canonicalize(&args.input).unwrap_or_else(|_| args.input.clone());
    println!("[*] Skanowanie folderu wejściowego: {}", pelny_folder_we.display());
    println!("[*] Folder wyjściowy: {}\n", folder_wyjsciowy.display());

    if !folder_wyjsciowy.exists() {
        fs::create_dir_all(&folder_wyjsciowy)?;
    }

    let entries = fs::read_dir(&args.input)?;
    let mut pliki_shp = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("shp") {
            let pelna_sciezka = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            
            // Definiujemy wcięcie do wyrównania (szerokość stringa "  [+] Wciągam do kolejki: ")
            let padding = "                          "; 
            
            println!("  [+] Wciągam do kolejki: {} (rdzeń ESRI)", pelna_sciezka.display());
            
            // 1. Rdzeń zaciągany automatycznie przez bibliotekę shapefile
            let shx = pelna_sciezka.with_extension("shx");
            let dbf = pelna_sciezka.with_extension("dbf");
            
            if shx.exists() { println!("{}{}", padding, shx.display()); }
            if dbf.exists() { println!("{}{}", padding, dbf.display()); }
            
            // 2. Nasze ekstra pliki analizowane przez dekodery cargo-geo
            let prj = pelna_sciezka.with_extension("prj");
            let cpg = pelna_sciezka.with_extension("cpg");
            let ver = pelna_sciezka.with_extension("VERSION.txt");
            
            if prj.exists() || cpg.exists() || ver.exists() {
                println!("{}  + ekstra metadane (cargo-geo):", padding);
                if prj.exists() { println!("{}    - {}", padding, prj.display()); }
                if cpg.exists() { println!("{}    - {}", padding, cpg.display()); }
                if ver.exists() { println!("{}    - {}", padding, ver.display()); }
            }
            println!(); // Pusta linia odstępu dla czytelności
            
            pliki_shp.push(path);
        }
    }

    let ilosc = pliki_shp.len();

    if ilosc == 0 {
        println!("[!] Nie znaleziono żadnych plików .shp w folderze wejściowym.");
        return Ok(());
    }

    println!("[*] Łącznie {} warstw dodanych do kolejki.", ilosc);
    println!("[*] Rozpoczynam wielowątkową kompilację (Rayon)...\n");

    GeoProcessor::procesuj_paczke(&pliki_shp, &folder_wyjsciowy)?;

    println!("\n========================================");
    println!("SUKCES! Przygotowano {} warstw.", ilosc);
    println!("Zapisano do: {}", folder_wyjsciowy.display());
    println!("========================================");

    Ok(())
}