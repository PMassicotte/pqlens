mod collection;
mod linestring;
mod point;
mod polygon;
mod wkb;

use std::fmt::{self, Display};

pub(crate) use collection::GeometryCollection;
pub(crate) use linestring::{LineString, MultiLineString};
pub(crate) use point::{MultiPoint, Point};
pub(crate) use polygon::{MultiPolygon, Polygon};

use wkb::WkbReader;

#[derive(Debug, PartialEq)]
pub(crate) enum Geometry {
    Point(Point),
    LineString(LineString),
    Polygon(Polygon),
    MultiPoint(MultiPoint),
    MultiLineString(MultiLineString),
    MultiPolygon(MultiPolygon),
    GeometryCollection(GeometryCollection),
    UnimplementedType(u32),
}

impl Geometry {
    pub(crate) fn from_wkb(bytes: &[u8]) -> Geometry {
        let mut reader = WkbReader::new(bytes);

        Geometry::read(&mut reader)
    }

    fn read(reader: &mut WkbReader) -> Geometry {
        reader.read_byte_order();

        let ty = reader.read_u32();

        match ty {
            1 => Point::read(reader).into(),
            2 => LineString::read(reader).into(),
            3 => Polygon::read(reader).into(),
            4 => MultiPoint::read(reader).into(),
            5 => MultiLineString::read(reader).into(),
            6 => MultiPolygon::read(reader).into(),
            7 => GeometryCollection::read(reader).into(),
            other => Geometry::UnimplementedType(other),
        }
    }
}

impl Display for Geometry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Geometry::Point(p) => write!(f, "POINT({} {})", p.x, p.y),
            Geometry::LineString(ls) => {
                write!(f, "LINESTRING(")?;
                write_coords(f, &ls.points)?;
                write!(f, ")")
            }
            Geometry::Polygon(poly) => {
                write!(f, "POLYGON(")?;
                write_rings(f, &poly.rings)?;
                write!(f, ")")
            }
            Geometry::MultiPoint(mp) => {
                write!(f, "MULTIPOINT(")?;
                write_coords(f, &mp.points)?;
                write!(f, ")")
            }
            Geometry::MultiLineString(mls) => {
                write!(f, "MULTILINESTRING(")?;

                for (i, ls) in mls.linestrings.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "(")?;
                    write_coords(f, &ls.points)?;
                    write!(f, ")")?;
                }

                write!(f, ")")
            }
            Geometry::MultiPolygon(mp) => {
                write!(f, "MULTIPOLYGON(")?;

                for (i, polygon) in mp.polygons.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }

                    write!(f, "(")?;
                    write_rings(f, &polygon.rings)?;
                    write!(f, ")")?;
                }

                write!(f, ")")
            }
            Geometry::GeometryCollection(gc) => {
                write!(f, "GEOMETRYCOLLECTION(")?;

                for (i, geom) in gc.geometries.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{geom}")?;
                }

                write!(f, ")")
            }
            Geometry::UnimplementedType(ty) => {
                write!(f, "Unsupported geometry type {ty}")
            }
        }
    }
}

fn write_coords(f: &mut fmt::Formatter<'_>, points: &[Point]) -> fmt::Result {
    for (i, p) in points.iter().enumerate() {
        if i > 0 {
            write!(f, ", ")?;
        }
        write!(f, "{} {}", p.x, p.y)?;
    }

    Ok(())
}

fn write_rings(f: &mut fmt::Formatter<'_>, rings: &[Vec<Point>]) -> fmt::Result {
    for (ring_idx, pts) in rings.iter().enumerate() {
        if ring_idx > 0 {
            write!(f, ", ")?;
        }

        write!(f, "(")?;
        write_coords(f, pts)?;
        write!(f, ")")?;
    }

    Ok(())
}

impl From<Point> for Geometry {
    fn from(p: Point) -> Self {
        Geometry::Point(p)
    }
}

impl From<LineString> for Geometry {
    fn from(ls: LineString) -> Self {
        Geometry::LineString(ls)
    }
}

impl From<Polygon> for Geometry {
    fn from(poly: Polygon) -> Self {
        Geometry::Polygon(poly)
    }
}

impl From<MultiPoint> for Geometry {
    fn from(mp: MultiPoint) -> Self {
        Geometry::MultiPoint(mp)
    }
}

impl From<MultiLineString> for Geometry {
    fn from(mp: MultiLineString) -> Self {
        Geometry::MultiLineString(mp)
    }
}

impl From<MultiPolygon> for Geometry {
    fn from(mp: MultiPolygon) -> Self {
        Geometry::MultiPolygon(mp)
    }
}

impl From<GeometryCollection> for Geometry {
    fn from(gc: GeometryCollection) -> Self {
        Geometry::GeometryCollection(gc)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn hex_to_bytes(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn parse_simple_point_binary() {
        let hex = "0101000000000000000000F03F0000000000000040";
        let bytes = hex_to_bytes(hex);
        let geometry = Geometry::from_wkb(&bytes);

        assert_eq!(geometry, Geometry::Point(Point { x: 1.0, y: 2.0 }));
        assert_eq!(geometry.to_string(), "POINT(1 2)");

        let hex = "01010000000000000000c051c00000000000004540";
        let bytes = hex_to_bytes(hex);
        let geometry = Geometry::from_wkb(&bytes);

        assert_eq!(geometry, Geometry::Point(Point { x: -71.0, y: 42.0 }));
        assert_eq!(geometry.to_string(), "POINT(-71 42)");
    }

    #[test]
    fn parse_simple_linestring_binary() {
        let hex =
            "010200000002000000000000000000F03F000000000000004000000000000008400000000000001040";
        let bytes = hex_to_bytes(hex);
        let geometry = Geometry::from_wkb(&bytes);

        assert_eq!(
            geometry,
            Geometry::LineString(LineString {
                points: vec![Point { x: 1.0, y: 2.0 }, Point { x: 3.0, y: 4.0 }]
            })
        );

        assert_eq!(geometry.to_string(), "LINESTRING(1 2, 3 4)");
    }

    #[test]
    fn parse_simple_polygon_binary() {
        let hex = "010300000002000000050000000000000000000000000000000000000000000000000024400000000000000000000000000000244000000000000024400000000000000000000000000000244000000000000000000000000000000000050000000000000000000040000000000000004000000000000010400000000000000040000000000000104000000000000010400000000000000040000000000000104000000000000000400000000000000040";

        let bytes = hex_to_bytes(hex);
        let geometry = Geometry::from_wkb(&bytes);

        let expected = Geometry::Polygon(Polygon {
            rings: vec![
                // exterior
                vec![
                    Point { x: 0.0, y: 0.0 },
                    Point { x: 10.0, y: 0.0 },
                    Point { x: 10.0, y: 10.0 },
                    Point { x: 0.0, y: 10.0 },
                    Point { x: 0.0, y: 0.0 },
                ],
                // hole
                vec![
                    Point { x: 2.0, y: 2.0 },
                    Point { x: 4.0, y: 2.0 },
                    Point { x: 4.0, y: 4.0 },
                    Point { x: 2.0, y: 4.0 },
                    Point { x: 2.0, y: 2.0 },
                ],
            ],
        });

        assert_eq!(geometry, expected);
        assert_eq!(
            geometry.to_string(),
            "POLYGON((0 0, 10 0, 10 10, 0 10, 0 0), (2 2, 4 2, 4 4, 2 4, 2 2))"
        );
    }

    #[test]
    fn parse_simple_multipoint_binary() {
        let hex = "0104000000020000000101000000000000000000F03F0000000000000040010100000000000000000008400000000000001040";
        let bytes = hex_to_bytes(hex);
        let geometry = Geometry::from_wkb(&bytes);

        assert_eq!(
            geometry,
            Geometry::MultiPoint(MultiPoint {
                points: vec![Point { x: 1.0, y: 2.0 }, Point { x: 3.0, y: 4.0 }]
            })
        );
    }

    #[test]
    fn parse_simple_multlinestrings() {
        let hex = "01050000000200000001020000000200000000000000000000000000000000000000000000000000F03F000000000000F03F0102000000020000000000000000001040000000000000104000000000000014400000000000001440";

        let bytes = hex_to_bytes(hex);
        let geometry = Geometry::from_wkb(&bytes);

        assert_eq!(
            geometry,
            Geometry::MultiLineString(MultiLineString {
                linestrings: vec![
                    LineString {
                        points: vec![Point { x: 0.0, y: 0.0 }, Point { x: 1.0, y: 1.0 }]
                    },
                    LineString {
                        points: vec![Point { x: 4.0, y: 4.0 }, Point { x: 5.0, y: 5.0 }]
                    },
                ]
            })
        );

        assert_eq!(
            geometry.to_string(),
            "MULTILINESTRING((0 0, 1 1), (4 4, 5 5))"
        );
    }

    #[test]
    fn parse_simple_multipolygon() {
        let hex = "0106000000010000000103000000010000000400000000000000000000000000000000000000000000000000F03F00000000000000000000000000000000000000000000F03F00000000000000000000000000000000";

        let bytes = hex_to_bytes(hex);
        let geometry = Geometry::from_wkb(&bytes);

        let expected = Geometry::MultiPolygon(MultiPolygon {
            polygons: vec![Polygon {
                rings: vec![vec![
                    Point { x: 0.0, y: 0.0 },
                    Point { x: 1.0, y: 0.0 },
                    Point { x: 0.0, y: 1.0 },
                    Point { x: 0.0, y: 0.0 },
                ]],
            }],
        });

        assert_eq!(geometry, expected);
        assert_eq!(geometry.to_string(), "MULTIPOLYGON(((0 0, 1 0, 0 1, 0 0)))");
    }

    #[test]
    fn parse_simple_geometry_collection() {
        let hex = "0107000000020000000101000000000000000000F03F0000000000000040010200000002000000000000000000F03F000000000000004000000000000008400000000000001040";
        let bytes = hex_to_bytes(hex);

        let geometry = Geometry::from_wkb(&bytes);

        //TODO: add assert on actual GeometryCollection

        assert_eq!(
            geometry.to_string(),
            "GEOMETRYCOLLECTION(POINT(1 2), LINESTRING(1 2, 3 4))"
        );
    }
}
