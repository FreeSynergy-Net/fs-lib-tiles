//! Clipping one geometry, already in tile coordinates, to the window of a tile (the tile plus a margin).
//!
//! Pattern: Template Method - one fixed order of steps (intersect with the window, orient, simplify); the geometry kinds fill the steps.

use geo::algorithm::orient::{Direction, Orient};
use geo::{BooleanOps, Coord, Geometry, LineString, MultiLineString, MultiPolygon, Polygon, Rect};

/// What is left of a geometry inside the window.
pub(crate) enum Clipped {
    Points(Vec<Coord<f64>>),
    Lines(MultiLineString<f64>),
    Polygons(MultiPolygon<f64>),
}

fn inside(c: Coord<f64>, w: &Rect<f64>) -> bool {
    c.x >= w.min().x && c.x <= w.max().x && c.y >= w.min().y && c.y <= w.max().y
}

/// The pieces of `geometry` inside `window`; nothing for what lies outside. A closed set of geometry kinds: the one
/// `match` of this crate.
pub(crate) fn clip(geometry: &Geometry<f64>, window: &Rect<f64>, out: &mut Vec<Clipped>) {
    match geometry {
        Geometry::Point(p) => points(vec![p.0], window, out),
        Geometry::MultiPoint(m) => points(m.iter().map(|p| p.0).collect(), window, out),
        Geometry::Line(l) => lines(
            &MultiLineString::new(vec![LineString::from(*l)]),
            window,
            out,
        ),
        Geometry::LineString(l) => lines(&MultiLineString::new(vec![l.clone()]), window, out),
        Geometry::MultiLineString(m) => lines(m, window, out),
        Geometry::Polygon(p) => polygons(&MultiPolygon::new(vec![p.clone()]), window, out),
        Geometry::MultiPolygon(m) => polygons(m, window, out),
        Geometry::GeometryCollection(c) => c.iter().for_each(|g| clip(g, window, out)),
        Geometry::Rect(r) => polygons(&MultiPolygon::new(vec![r.to_polygon()]), window, out),
        Geometry::Triangle(t) => polygons(&MultiPolygon::new(vec![t.to_polygon()]), window, out),
    }
}

fn points(all: Vec<Coord<f64>>, window: &Rect<f64>, out: &mut Vec<Clipped>) {
    let kept: Vec<_> = all.into_iter().filter(|c| inside(*c, window)).collect();
    if !kept.is_empty() {
        out.push(Clipped::Points(kept));
    }
}

fn lines(all: &MultiLineString<f64>, window: &Rect<f64>, out: &mut Vec<Clipped>) {
    let kept = window.to_polygon().clip(all, false);
    if !kept.0.is_empty() {
        out.push(Clipped::Lines(kept));
    }
}

fn polygons(all: &MultiPolygon<f64>, window: &Rect<f64>, out: &mut Vec<Clipped>) {
    let frame = MultiPolygon::new(vec![window.to_polygon()]);
    let kept: Vec<Polygon<f64>> = all
        .intersection(&frame)
        .0
        .into_iter()
        .map(|p| p.orient(Direction::Default))
        .collect();
    if !kept.is_empty() {
        out.push(Clipped::Polygons(MultiPolygon::new(kept)));
    }
}
