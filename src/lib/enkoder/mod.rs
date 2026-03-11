pub mod geojson;
pub mod rkyv;
pub mod svg2;
pub mod topojson; // <--- NOWE

pub use geojson::zapisz as zapisz_geojson;
pub use rkyv::zapisz as zapisz_rkyv;
pub use svg2::zapisz as zapisz_svg;
pub use topojson::zapisz as zapisz_topojson; // <--- NOWE