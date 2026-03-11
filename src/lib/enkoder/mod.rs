pub mod filetype_geojson;
pub mod filetype_rkyv;
pub mod filetype_svg2;
pub mod filetype_topojson;

// Re-eksport, żeby procesor miał wygodny dostęp, krótkimi nazwami
pub use filetype_geojson::zapisz as zapisz_geojson;
pub use filetype_rkyv::zapisz as zapisz_rkyv;
pub use filetype_svg2::zapisz as zapisz_svg;
pub use filetype_topojson::zapisz as zapisz_topojson;
