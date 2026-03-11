use clap::{Parser, ValueEnum};
use lib_geo::GeoProcessor;
use lib_geo::modele::{Konfiguracja, Projekcja};
use std::fs;
use std::path::PathBuf;

// Tłumaczymy typy CLI na typy naszej domeny (Separation of Concerns)
#[derive(ValueEnum, Clone, Debug)]
enum ArgProjekcja {
    Wgs84,
    Dymaxion,
}

impl From<ArgProjekcja> for Projekcja {
    fn from(arg: ArgProjekcja) -> Self {
        match arg {
            ArgProjekcja::Wgs84 => Projekcja::WGS84,
            ArgProjekcja::Dymaxion => Projekcja::Dymaxion,
        }
    }
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Kombajn GIS: SHP -> TopoJSON/GeoJSON/RKYV/SVG", long_about = None)]
struct Args {
    #[arg(long, default_value = "./test")]
    dir_maps: PathBuf,

    #[arg(long)]
    output: Option<PathBuf>,

    // --- SELECT FLAGS ---
    #[arg(long)]
    select_shp_shx_dbf: bool,
    #[arg(long)]
    select_prj: bool,
    #[arg(long)]
    select_cpg: bool,
    #[arg(long)]
    select_version_txt: bool,

    // --- MAKE FLAGS ---
    #[arg(long)]
    make_geojson: bool,
    #[arg(long)]
    make_topojson: bool,
    #[arg(long)]
    make_svg_2: bool,
    #[arg(long)]
    make_rkyv: bool,

    // --- PROJEKCJE ---
    #[arg(long, value_enum, default_value_t = ArgProjekcja::Wgs84)]
    out_proj: ArgProjekcja,
    #[arg(long, value_enum, default_value_t = ArgProjekcja::Wgs84)]
    in_proj: ArgProjekcja,

    // --- FALLBACKI ---
    #[arg(long, default_value = "UTF-8")]
    in_encoding: String,
    #[arg(long, default_value = "unknown")]
    in_version: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let folder_wyjsciowy = args.output.unwrap_or_else(|| args.dir_maps.clone());

    // --- SMART DEFAULTS (Jeśli nie podano flag, aktywuj wszystkie) ---
    let any_select = args.select_shp_shx_dbf || args.select_prj || args.select_cpg || args.select_version_txt;
    let any_make = args.make_geojson || args.make_topojson || args.make_svg_2 || args.make_rkyv;

    let konf = Konfiguracja {
        select_shp_shx_dbf: args.select_shp_shx_dbf || !any_select,
        select_prj: args.select_prj || !any_select,
        select_cpg: args.select_cpg || !any_select,
        select_version_txt: args.select_version_txt || !any_select,
        
        make_geojson: args.make_geojson || !any_make,
        make_topojson: args.make_topojson || !any_make,
        make_svg: args.make_svg_2 || !any_make,
        make_rkyv: args.make_rkyv || !any_make,
        
        out_proj: args.out_proj.into(),
        in_proj_fallback: args.in_proj.into(),
        in_encoding_fallback: args.in_encoding,
        in_version_fallback: args.in_version,
    };

    println!("[*] Uruchamiam nowoczesny konwerter GIS...");
    let pelny_folder_we = fs::canonicalize(&args.dir_maps).unwrap_or_else(|_| args.dir_maps.clone());
    println!("[*] Folder wejściowy: {}", pelny_folder_we.display());
    println!("[*] Folder wyjściowy: {}\n", folder_wyjsciowy.display());

    if !folder_wyjsciowy.exists() { fs::create_dir_all(&folder_wyjsciowy)?; }

    let entries = fs::read_dir(&args.dir_maps)?;
    let mut pliki_shp = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("shp") {
            let p = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            let pad = "                          "; 
            
            println!("  [+] Wciągam do kolejki: {} (rdzeń ESRI)", p.display());
            
            if konf.select_shp_shx_dbf {
                let shx = p.with_extension("shx");
                let dbf = p.with_extension("dbf");
                if shx.exists() { println!("{}{}", pad, shx.display()); }
                if dbf.exists() { println!("{}{}", pad, dbf.display()); }
            }

            if konf.select_prj || konf.select_cpg || konf.select_version_txt {
                println!("{}  + ekstra metadane (zależne od flag):", pad);
                let prj = p.with_extension("prj");
                let cpg = p.with_extension("cpg");
                let ver = p.with_extension("VERSION.txt");

                if konf.select_prj && prj.exists() { println!("{}    - {}", pad, prj.display()); }
                if konf.select_cpg && cpg.exists() { println!("{}    - {}", pad, cpg.display()); }
                if konf.select_version_txt && ver.exists() { println!("{}    - {}", pad, ver.display()); }
            }
            println!();
            pliki_shp.push(path);
        }
    }

    if pliki_shp.is_empty() { return Ok(()); }
    GeoProcessor::procesuj_paczke(&pliki_shp, &folder_wyjsciowy, &konf)?;
    Ok(())
}