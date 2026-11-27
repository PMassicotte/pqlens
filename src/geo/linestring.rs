use super::{Point, WkbReader};

#[derive(Debug, PartialEq)]
pub(crate) struct LineString {
    pub(crate) points: Vec<Point>,
}

impl LineString {
    pub(super) fn read(r: &mut WkbReader) -> LineString {
        LineString {
            points: Point::read_many(r),
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct MultiLineString {
    pub(crate) linestrings: Vec<LineString>,
}

impl MultiLineString {
    pub(super) fn read(r: &mut WkbReader) -> MultiLineString {
        let n = r.read_u32();

        let linestrings = (0..n)
            .map(|_| {
                r.read_byte_order();
                let _ty = r.read_u32();
                LineString::read(r)
            })
            .collect();
        MultiLineString { linestrings }
    }
}
