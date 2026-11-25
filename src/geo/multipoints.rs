use super::{Point, WkbReader};

#[derive(Debug, PartialEq)]
pub(crate) struct MultiPoint {
    pub(crate) points: Vec<Point>,
}

impl MultiPoint {
    pub(super) fn read(r: &mut WkbReader) -> MultiPoint {
        let mut mp = MultiPoint { points: Vec::new() };

        let num_points = r.read_u32();

        for _ in 0..num_points {
            r.read_byte_order();

            let _ty = r.read_u32();
            mp.points.push(Point::read(r));
        }

        mp
    }
}
