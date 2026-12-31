//! XFL shape edges → Ánima paths.
//!
//! A `DOMShape` stores its outline as `<Edge>` elements. Each carries an `edges` string of
//! drawing commands in twips (1/20 px): `!x y` moves, `|x y` or `/x y` draws a line, `[cx cy x y`
//! or `]cx cy x y` draws a quadratic curve; `Sn` marks selection state and is skipped. Numbers
//! are decimal, or `#` hex fixed point (signed 24.8). An edge names the fill style on its
//! left (`fillStyle0`) and right (`fillStyle1`) and an optional stroke style.
//!
//! Fill regions are rebuilt per fill style: its right-side edges as drawn, its left-side edges
//! reversed, then chained end to start into closed loops. Strokes are the stroked edges in
//! drawing order. Written from the public description of the format; no Animate code involved.

use anima_geom::{Path, Vec2};
use nodalia_xfl::edges::{Command, Point, Segment, StyleIndex};

/// One segment in pixels: a line (`ctrl` = None) or a quadratic curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
    pub from: Vec2,
    pub ctrl: Option<Vec2>,
    pub to: Vec2,
}

impl From<Seg> for Segment {
    fn from(seg: Seg) -> Self {
        let point = |p: Vec2| Point { x: p.x, y: p.y };
        Self { from: point(seg.from), control: seg.ctrl.map(point), to: point(seg.to) }
    }
}

fn pixel(p: Point) -> Vec2 {
    Vec2::new(p.x, p.y)
}

/// An `<Edge>`: its fill styles (left, right), stroke style and segments.
#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub fill_left: u32,
    pub fill_right: u32,
    pub stroke: u32,
    pub segs: Vec<Seg>,
}

/// Decode directly into the app's geometry buffer.
pub fn parse(s: &str) -> Vec<Seg> {
    nodalia_xfl::edges::map_edge_segments(s, |s| Seg { from: pixel(s.from), ctrl: s.control.map(pixel), to: pixel(s.to) })
}

/// All styles share one index while a shape is imported.
pub struct Paths<'a>(StyleIndex<'a, Seg>);

impl<'a> Paths<'a> {
    /// Index runs by their left fill, right fill and stroke.
    pub fn new(edges: &'a [Edge]) -> Self {
        let mut styles = StyleIndex::default();
        for edge in edges {
            styles.add(&edge.segs, edge.fill_left, edge.fill_right, edge.stroke);
        }
        Self(styles)
    }

    /// The closed contours for one fill.
    pub fn fill(&self, style: u32) -> Path {
        let mut path = Path::new();
        self.0.fill(style, |c| append(&mut path, c));
        path
    }

    /// The ordered runs for one stroke.
    pub fn stroke(&self, style: u32) -> Path {
        let mut path = Path::new();
        self.0.stroke(style, |c| append(&mut path, c));
        path
    }
}

fn append(path: &mut Path, command: Command) {
    match command {
        Command::Move(p) => path.move_to(pixel(p)),
        Command::Line(p) => path.line_to(pixel(p)),
        Command::Quad(q, p) => path.quad_to(pixel(q), pixel(p)),
        Command::Close => path.close(),
    };
}

/// The region of fill style `style`, as closed loops.
pub fn fill_path(edges: &[Edge], style: u32) -> Path {
    Paths::new(edges).fill(style)
}

/// The stroked edges of stroke style `style`, in drawing order.
pub fn stroke_path(edges: &[Edge], style: u32) -> Path {
    Paths::new(edges).stroke(style)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_commands_and_numbers() {
        let s = parse("!0 0|200 0[400 0 400 200S2/0 200!#A.8 -20");
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].to, Vec2::new(10.0, 0.0), "twips to pixels");
        assert_eq!(s[1].ctrl, Some(Vec2::new(20.0, 0.0)));
        assert_eq!(s[2], Seg { from: Vec2::new(20.0, 10.0), ctrl: None, to: Vec2::new(0.0, 10.0) });
        // Hex fixed point: #A.8 = 10.5 twips; a negative two's-complement value.
        let hex = parse("!#A.8 -20|#FFFFFF.80 0");
        assert_eq!(hex[0].from, Vec2::new(0.525, -1.0));
        assert_eq!(hex[0].to, Vec2::new(-0.025, 0.0));
        assert!(parse("!1 2|x").is_empty(), "stops at garbage, never panics");
    }

    #[test]
    fn indexed_curves_keep_order_and_control_points_on_both_sides() {
        let edges = [
            Edge { fill_left: 2, fill_right: 1, stroke: 7, segs: parse("!0 0[2e+1 -20 40 0|0 0") },
            Edge { fill_left: 0, fill_right: 1, stroke: 7, segs: parse("!0 0|20 20|0 0") },
        ];
        let paths = Paths::new(&edges);
        assert_eq!(paths.fill(1).to_svg(), "M0 0Q1 -1 2 0L0 0ZM0 0L1 1L0 0Z");
        assert_eq!(paths.fill(2).to_svg(), "M0 0L2 0Q1 -1 0 0Z");
        assert_eq!(paths.stroke(7).to_svg(), "M0 0Q1 -1 2 0L0 0L1 1L0 0");
        assert!(paths.stroke(8).is_empty());
    }

    #[test]
    fn a_square_split_into_edges_with_fills_on_either_side() {
        // Top and right drawn clockwise with the fill on the right; bottom and left drawn the
        // other way with the fill on the left. Both describe the same square.
        let e = |l, r, d: &str| Edge { fill_left: l, fill_right: r, stroke: 1, segs: parse(d) };
        let edges = vec![e(0, 1, "!0 0|200 0|200 200"), e(1, 0, "!0 0|0 200|200 200")];
        let p = fill_path(&edges, 1);
        let lines = p.flatten(&anima_geom::Affine::IDENTITY, 0.1);
        assert_eq!(lines.len(), 1, "one closed loop");
        assert!(lines[0].closed);
        assert!(p.contains(Vec2::new(5.0, 5.0), &anima_geom::Affine::IDENTITY, anima_geom::FillRule::EvenOdd));
        assert!(!p.contains(Vec2::new(15.0, 5.0), &anima_geom::Affine::IDENTITY, anima_geom::FillRule::EvenOdd));
        let st = stroke_path(&edges, 1);
        assert_eq!(st.anchors().len(), 6, "two runs of two segments each, plus their starts");
        assert!(fill_path(&edges, 7).is_empty());
    }
}
