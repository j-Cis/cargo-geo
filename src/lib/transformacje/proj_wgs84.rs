use crate::dekoder::SurowaGeometria;
use crate::modele::Geometria;

#[must_use]
pub fn normalizuj(surowa: &SurowaGeometria) -> Geometria {
    // Brak sztucznego skalowania! Po prostu konwertujemy f64 na f32
    let trans = |x: f64, y: f64| -> (f32, f32) {
        #[allow(clippy::cast_possible_truncation)]
        (x as f32, y as f32)
    };

    match surowa {
        SurowaGeometria::Point((x, y)) => Geometria::Point(trans(*x, *y)),
        SurowaGeometria::LineString(pts) => {
            Geometria::LineString(pts.iter().map(|(x, y)| trans(*x, *y)).collect())
        }
        SurowaGeometria::Polygon(rings) => Geometria::Polygon(
            rings
                .iter()
                .map(|r| r.iter().map(|(x, y)| trans(*x, *y)).collect())
                .collect(),
        ),
        SurowaGeometria::MultiPoint(pts) => {
            Geometria::MultiPoint(pts.iter().map(|(x, y)| trans(*x, *y)).collect())
        }
        SurowaGeometria::MultiLineString(lines) => Geometria::MultiLineString(
            lines
                .iter()
                .map(|l| l.iter().map(|(x, y)| trans(*x, *y)).collect())
                .collect(),
        ),
        SurowaGeometria::MultiPolygon(polys) => Geometria::MultiPolygon(
            polys
                .iter()
                .map(|p| {
                    p.iter()
                        .map(|r| r.iter().map(|(x, y)| trans(*x, *y)).collect())
                        .collect()
                })
                .collect(),
        ),
    }
}
