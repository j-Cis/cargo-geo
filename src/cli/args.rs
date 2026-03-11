#![allow(clippy::struct_excessive_bools)]
use clap::{Parser, ValueEnum};
use lib_geo::modele::Projekcja;
use std::path::PathBuf;

#[derive(ValueEnum, Clone, Debug)]
pub enum ArgProjekcja {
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
pub struct Args {
    #[arg(long, default_value = "./test")]
    pub dir_maps: PathBuf,

    #[arg(long)]
    pub output: Option<PathBuf>,

    // --- SELECT FLAGS (Pojedyncze) ---
    #[arg(long)]
    pub select_shp_shx_dbf: bool,
    #[arg(long)]
    pub select_prj: bool,
    #[arg(long)]
    pub select_cpg: bool,
    #[arg(long)]
    pub select_versiontxt: bool, // Zmieniona nazwa

    // --- COMBO SELECT FLAGS (Kombajny) ---
    #[arg(long)]
    pub select_shp_shx_dbf_prj_cpg: bool,
    #[arg(long)]
    pub select_shp_shx_dbf_prj_cpg_versiontxt: bool,

    // --- MAKE FLAGS ---
    #[arg(long)]
    pub make_geojson: bool,
    #[arg(long)]
    pub make_topojson: bool,
    #[arg(long)]
    pub make_svg_2: bool,
    #[arg(long)]
    pub make_rkyv: bool,

    // --- PROJEKCJE ---
    #[arg(long, value_enum, default_value_t = ArgProjekcja::Wgs84)]
    pub out_proj: ArgProjekcja,
    #[arg(long, value_enum, default_value_t = ArgProjekcja::Wgs84)]
    pub in_proj: ArgProjekcja,

    // --- FALLBACKI ---
    #[arg(long, default_value = "UTF-8")]
    pub in_encoding: String,
    #[arg(long, default_value = "unknown")]
    pub in_version: String,
}
