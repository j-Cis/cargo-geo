use rkyv::{Archive, Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub enum Geometria {
    Point((f32, f32)),
    LineString(Vec<(f32, f32)>),
    Polygon(Vec<Vec<(f32, f32)>>),
    MultiPoint(Vec<(f32, f32)>),
    MultiLineString(Vec<Vec<(f32, f32)>>),
    MultiPolygon(Vec<Vec<Vec<(f32, f32)>>>),
    // GeometryCollection(Vec<Geometria>),
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct ObiektGeograficzny {
    pub geometria: Geometria,
    pub atrybuty: HashMap<String, String>,
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct WarstwaWektorowa {
    pub id: String,
    pub obiekty: Vec<ObiektGeograficzny>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projekcja {
    WGS84,
    Dymaxion,
}

// --- NOWOŚĆ: Obiekt transferu konfiguracji ---
#[derive(Debug, Clone)]
pub struct Konfiguracja {
    pub select_shp_shx_dbf: bool,
    pub select_prj: bool,
    pub select_cpg: bool,
    pub select_version_txt: bool,

    pub make_geojson: bool,
    pub make_topojson: bool,
    pub make_svg: bool,
    pub make_rkyv: bool,

    pub out_proj: Projekcja,
    pub in_proj_fallback: Projekcja,
    pub in_encoding_fallback: String,
    pub in_version_fallback: String,
}