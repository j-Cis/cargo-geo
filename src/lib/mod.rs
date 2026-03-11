#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::missing_errors_doc)]

pub mod dekoder;
pub mod enkoder;
pub mod modele;
pub mod procesor;
pub mod transformacje;

pub use procesor::GeoProcessor;
