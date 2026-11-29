use super::{Point, WkbReader};

#[derive(Debug, PartialEq)]
pub(crate) struct Polygon {
    pub(crate) rings: Vec<Vec<Point>>,
}

impl Polygon {
    pub(super) fn read(r: &mut WkbReader) -> Polygon {
        let n_rings = r.read_u32();

        let rings = (0..n_rings).map(|_| Point::read_many(r)).collect();

        Polygon { rings }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct MultiPolygon {
    pub(crate) polygons: Vec<Polygon>,
}

impl MultiPolygon {
    pub(super) fn read(r: &mut WkbReader) -> MultiPolygon {
        MultiPolygon {
            polygons: r.read_multi(Polygon::read),
        }
    }
}
