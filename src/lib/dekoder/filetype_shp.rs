use crate::dekoder::SurowaGeometria;
use shapefile::Shape;

#[must_use]
pub fn wczytaj(shape: &Shape) -> Option<SurowaGeometria> {
    match shape {
        Shape::Point(p) => Some(SurowaGeometria::Point((p.x, p.y))),
        Shape::Polyline(p) => {
            let parts: Vec<Vec<(f64, f64)>> = p
                .parts()
                .iter()
                .map(|part| part.iter().map(|pt| (pt.x, pt.y)).collect())
                .collect();

            if parts.len() == 1 {
                Some(SurowaGeometria::LineString(parts[0].clone()))
            } else {
                Some(SurowaGeometria::MultiLineString(parts))
            }
        }
        Shape::Polygon(p) => {
            let rings: Vec<Vec<(f64, f64)>> = p
                .rings()
                .iter()
                .map(|r| r.points().iter().map(|pt| (pt.x, pt.y)).collect())
                .collect();
            Some(SurowaGeometria::Polygon(rings))
        }
        Shape::Multipoint(m) => {
            let points: Vec<(f64, f64)> = m.points().iter().map(|pt| (pt.x, pt.y)).collect();
            Some(SurowaGeometria::MultiPoint(points))
        }
        // Ignorujemy wymiary Z i M (3D), zwracamy None
        _ => None,
    }
}
