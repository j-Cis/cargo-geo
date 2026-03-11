pub mod proj_dymaxion;
pub mod proj_wgs84;

use crate::dekoder::SurowaGeometria;
use crate::modele::{Geometria, Projekcja};

pub struct Transformator;

impl Transformator {
    #[must_use]
    pub fn przelicz_geometrie(surowa: &SurowaGeometria, projekcja: Projekcja) -> Geometria {
        match projekcja {
            Projekcja::WGS84 => proj_wgs84::normalizuj(surowa),
            Projekcja::Dymaxion => proj_dymaxion::normalizuj(surowa),
        }
    }
}
