use clap::Parser;
use lib_geo::GeoProcessor; // Używamy nazwy lib zdefiniowanej w Cargo.toml
use std::path::PathBuf;
use std::fs;

#[derive(Parser, Debug)]
#[command(author, version, about = "Geo-converter dla RKYV i SVG")]
struct Args {
    /// Folder wejściowy z plikami .shp
    #[arg(short, long, default_value = "./input")]
    input: PathBuf,

    /// Folder wyjściowy
    #[arg(short, long, default_value = "./output")]
    output: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if !args.output.exists() {
        fs::create_dir_all(&args.output)?;
    }

    let pliki: Vec<PathBuf> = fs::read_dir(&args.input)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("shp"))
        .collect();

    println!("[*] Znaleziono {} plików .shp. Startuję...", pliki.len());

    GeoProcessor::procesuj_paczke(&pliki, &args.output)?;

    println!("[*] Proces zakończony sukcesem.");
    Ok(())
}