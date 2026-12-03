use diagrs_graphics::{Point, Rect, Size};

use super::super::{curve_neighbor, DiamondLabelClearance, MeasuredGraph, PlacedGraph};

const GAP: f64 = 3.0;
pub(super) const DIAMOND_DEPTH: f64 = 14.0;
pub(super) const ARROW_DEPTH: f64 = 8.0;
pub(super) const MARKER_HALF_WIDTH: f64 = 4.0;

impl DiamondLabelClearance {
    /// Space around a measured label next to a lateral link.
    pub fn horizontal_gap(self) -> f64 {
        GAP * 2.0 + self.stroke_width
    }
}

impl MeasuredGraph {
    /// Resolve engine endpoint-label positions against the final route and card bounds.
    pub fn clear_diamond_labels(&self, placement: &mut PlacedGraph) {
        let mut extent = [Point::default(); 2];
        for edge in &self.edges {
            let Some(clearance) = self.diamond_labels.get(&edge.id) else {
                continue;
            };
            let Some(placed) = placement.edges.get(&edge.id) else {
                continue;
            };
            let (Some(from), Some(to)) = (
                placement.nodes.get(&edge.from),
                placement.nodes.get(&edge.to),
            ) else {
                continue;
            };
            let mut route = placed.route.clone();
            route.dedup();
            if route.len() < 2 {
                continue;
            }
            let last = route.len() - 1;
            let curves = placement
                .edge_curves
                .get(&edge.id)
                .map_or(&[][..], Vec::as_slice);
            let neighbors = [
                curve_neighbor(curves, 0).unwrap_or(route[1]),
                curve_neighbor(curves, 1).unwrap_or(route[last - 1]),
            ];
            let labels = &self.endpoint_labels[&edge.id];
            let positions = placement.endpoint_labels.entry(edge.id).or_default();
            let depths = [
                DIAMOND_DEPTH,
                if clearance.target_arrow {
                    ARROW_DEPTH
                } else {
                    0.0
                },
            ];
            let mut previous = None;
            for (end, label) in labels.iter().enumerate() {
                let Some(label) = label else { continue };
                positions[end] = clear_diamond_label(
                    label.size,
                    end,
                    &route,
                    neighbors,
                    [from.bounds, to.bounds],
                    depths,
                    clearance.stroke_width,
                    positions[end],
                    previous,
                );
                previous = positions[end].map(|origin| Rect {
                    origin,
                    size: label.size,
                });
                if let Some(bounds) = previous {
                    extent[0].x = extent[0].x.min(bounds.origin.x);
                    extent[0].y = extent[0].y.min(bounds.origin.y);
                    extent[1].x = extent[1].x.max(bounds.origin.x + bounds.size.width);
                    extent[1].y = extent[1].y.max(bounds.origin.y + bounds.size.height);
                }
            }
        }
        placement.include_bounds(envelope(extent));
    }
}

/// Keep the engine's choice when it has room. Otherwise move the label locally,
/// preferring its side of the shaft and keeping it in its half of the link.
fn clear_diamond_label(
    size: Size,
    end: usize,
    route: &[Point],
    neighbors: [Point; 2],
    cards: [Rect; 2],
    depths: [f64; 2],
    stroke: f64,
    preferred: Option<Point>,
    previous: Option<Rect>,
) -> Option<Point> {
    let tips = [route[0], *route.last()?];
    let marker = |index: usize| {
        let depth = depths[index];
        if depth == 0.0 {
            return None;
        }
        let tip = tips[index];
        let (axis, length) = tangent(tip, neighbors[index])?;
        let flare = if index == 0 { depth / 2.0 } else { depth };
        let middle = shifted(tip, axis, flare.min(length));
        let normal = Point {
            x: -axis.y,
            y: axis.x,
        };
        let along = shifted(tip, axis, depth.min(length));
        let a = shifted(middle, normal, MARKER_HALF_WIDTH);
        let b = shifted(middle, normal, -MARKER_HALF_WIDTH);
        Some(envelope([tip, a, along, b]))
    };
    let obstacles: Vec<_> = cards
        .into_iter()
        .chain(previous)
        .chain([0, 1].into_iter().filter_map(marker))
        .chain(route.windows(2).map(|p| envelope([p[0], p[1]])))
        .collect();
    let tip = tips[end];
    let (axis, _) = tangent(tip, neighbors[end])?;
    let normal = Point {
        x: -axis.y,
        y: axis.x,
    };
    let dot = |a: Point, b: Point| a.x * b.x + a.y * b.y;
    let delta = |a: Point, b: Point| Point {
        x: a.x - b.x,
        y: a.y - b.y,
    };
    let between = delta(tips[1 - end], tip);
    let half = |axis: Point| (axis.x.abs() * size.width + axis.y.abs() * size.height) / 2.0;
    let center_offset = Point {
        x: size.width / 2.0,
        y: size.height / 2.0,
    };
    let clear = |origin: Point| {
        let middle = origin.offset(center_offset);
        let margin = GAP + stroke / 2.0;
        // The perpendicular bisector separates the two label stations even
        // when a short side link curves into or away from its card.
        dot(delta(middle, tip), between) <= dot(between, between) / 2.0
            && obstacles.iter().all(|other| {
                origin.x >= other.origin.x + other.size.width + margin
                    || origin.x + size.width + margin <= other.origin.x
                    || origin.y >= other.origin.y + other.size.height + margin
                    || origin.y + size.height + margin <= other.origin.y
            })
    };
    if let Some(origin) = preferred.filter(|origin| clear(*origin)) {
        return Some(origin);
    }
    let side = preferred.map_or(1.0, |origin| {
        dot(delta(origin.offset(center_offset), tip), normal).signum()
    });
    let depth = depths[end];
    let inset = GAP + stroke / 2.0;
    let lateral = half(normal) + inset + MARKER_HALF_WIDTH;
    for extra in [0.0, 4.0, 8.0, 16.0, 24.0, 36.0, 52.0] {
        let text_inset = inset + half(axis);
        for along in [depth + text_inset, text_inset, depth / 2.0, 0.0] {
            for side in [side, -side] {
                let center = shifted(shifted(tip, axis, along), normal, side * (lateral + extra));
                let origin = delta(center, center_offset);
                if clear(origin) {
                    return Some(origin);
                }
            }
        }
    }
    preferred
}

fn shifted(point: Point, axis: Point, n: f64) -> Point {
    point.offset(Point {
        x: axis.x * n,
        y: axis.y * n,
    })
}

fn tangent(tip: Point, adjacent: Point) -> Option<(Point, f64)> {
    let x = adjacent.x - tip.x;
    let y = adjacent.y - tip.y;
    let length = x.hypot(y);
    (length > 0.0).then(|| {
        (
            Point {
                x: x / length,
                y: y / length,
            },
            length,
        )
    })
}

fn envelope<const N: usize>(points: [Point; N]) -> Rect {
    let [mut left, mut top, mut right, mut bottom] =
        [points[0].x, points[0].y, points[0].x, points[0].y];
    for point in points {
        left = left.min(point.x);
        top = top.min(point.y);
        right = right.max(point.x);
        bottom = bottom.max(point.y);
    }
    Rect {
        origin: Point { x: left, y: top },
        size: Size {
            width: right - left,
            height: bottom - top,
        },
    }
}
