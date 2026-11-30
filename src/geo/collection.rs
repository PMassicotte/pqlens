use super::{Geometry, WkbReader};

#[derive(Debug, PartialEq)]
pub(crate) struct GeometryCollection {
    pub(crate) geometries: Vec<Geometry>,
}

impl GeometryCollection {
    pub(super) fn read(r: &mut WkbReader) -> GeometryCollection {
        let count = r.read_u32();

        GeometryCollection {
            geometries: (0..count).map(|_| Geometry::read(r)).collect(),
        }
    }
}
