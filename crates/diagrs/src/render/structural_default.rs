use diagrs_graphics::{Point, Presenter, Rect, Size};
use diagrs_structural::{
    presentation::{MeasuredGraph, PlacedGraph},
    Direction,
};

use super::{AutomaticEngine, Block, Completeness};

// Leave room for standard 2x RGBA exports within the 128 MiB raster budget.
const MAX_VIEWPORT_PIXELS: f64 = 8.0 * 1024.0 * 1024.0;

pub(super) fn engine<P>() -> AutomaticEngine<P>
where
    P: Presenter<Measured = MeasuredGraph, Placement = PlacedGraph>,
{
    AutomaticEngine {
        name: "graphviz-rust",
        fallback: "elk",
        eligible,
        accepts,
    }
}

fn eligible(block: &Block, graph: &MeasuredGraph) -> bool {
    block.notation() == Some(diagrs_plantuml::NOTATION)
        && block.completeness() == Completeness::Complete
        && (2..=12).contains(&graph.nodes.len())
        && (1..=16).contains(&graph.edges.len())
        && graph.ports.is_empty()
        && graph.annotations.is_empty()
        && graph.notes.is_empty()
        && graph.endpoint_labels.is_empty()
        && graph
            .nodes
            .iter()
            .all(|node| node.parent.is_none() && node.glyph_size().is_none() && bounded(node.size))
        && graph.edges.iter().all(|edge| {
            !edge.hidden
                && !edge.no_rank
                && edge.from != edge.to
                && edge.direction.is_none()
                && edge.label.as_ref().is_none_or(|label| bounded(label.size))
        })
}

fn bounded(size: Size) -> bool {
    (0.0..=2048.0).contains(&size.width) && (0.0..=2048.0).contains(&size.height)
}

fn accepts(graph: &MeasuredGraph, placed: &PlacedGraph) -> bool {
    let viewport = Rect {
        origin: Point::default(),
        size: placed.size,
    };
    if !valid(viewport)
        || placed.size.width.ceil() * placed.size.height.ceil() > MAX_VIEWPORT_PIXELS
        || placed.nodes.len() != graph.nodes.len()
        || placed.edges.len() != graph.edges.len()
        || placed.edge_curves.len() != graph.edges.len()
    {
        return false;
    }
    let direction = graph
        .orientation
        .as_ref()
        .map(|hint| hint.value)
        .or(graph.default_direction)
        .unwrap_or(Direction::Right);
    graph.nodes.iter().all(|measured| {
        placed.nodes.get(&measured.id).is_some_and(|node| {
            valid(node.bounds)
                && contains(viewport, node.bounds.origin)
                && contains(viewport, end(node.bounds))
                && node.labels.len() == measured.labels.len()
                && node.labels.iter().all(|&origin| contains(viewport, origin))
        })
    }) && graph.edges.iter().all(|edge| {
        let Some(curves) = placed.edge_curves.get(&edge.id) else {
            return false;
        };
        let (Some(first), Some(last)) = (curves.first(), curves.last()) else {
            return false;
        };
        let (Some(from), Some(to)) = (placed.nodes.get(&edge.from), placed.nodes.get(&edge.to))
        else {
            return false;
        };
        let (from, to) = (from.bounds, to.bounds);
        // Keeping every relation forward on the measured rank axis excludes
        // cyclic placements from this profile without changing their explicit layout.
        let forward = match direction {
            Direction::Right => end(from).x <= to.origin.x,
            Direction::Left => end(to).x <= from.origin.x,
            Direction::Down => end(from).y <= to.origin.y,
            Direction::Up => end(to).y <= from.origin.y,
        };
        forward
            && touches(from, first.start)
            && touches(to, last.end())
            && curves.iter().all(|path| {
                contains(viewport, path.start)
                    && !path.segments.is_empty()
                    && path.segments.iter().all(|segment| {
                        [segment.control1, segment.control2, segment.end]
                            .into_iter()
                            .all(|point| point.x.is_finite() && point.y.is_finite())
                    })
            })
            && placed.edges.get(&edge.id).is_some_and(|output| {
                output.route.len() >= 2
                    && output.route.first() == Some(&first.start)
                    && output.route.last() == Some(&last.end())
                    && output.route.iter().all(|&point| contains(viewport, point))
                    && match (&edge.label, output.label) {
                        (None, None) => true,
                        (Some(label), Some(origin)) => {
                            contains(viewport, origin)
                                && contains(
                                    viewport,
                                    end(Rect {
                                        origin,
                                        size: label.size,
                                    }),
                                )
                        }
                        _ => false,
                    }
            })
    })
}

fn valid(bounds: Rect) -> bool {
    [bounds.size.width, bounds.size.height]
        .into_iter()
        .all(|value| value.is_finite() && value > 0.0)
}

fn end(bounds: Rect) -> Point {
    bounds.origin.offset(Point {
        x: bounds.size.width,
        y: bounds.size.height,
    })
}

// Dot rounds node sizes and spline endpoints at different precisions.
const TOLERANCE: f64 = 0.8;

fn contains(bounds: Rect, point: Point) -> bool {
    (bounds.origin.x - TOLERANCE..=end(bounds).x + TOLERANCE).contains(&point.x)
        && (bounds.origin.y - TOLERANCE..=end(bounds).y + TOLERANCE).contains(&point.y)
}

fn touches(bounds: Rect, point: Point) -> bool {
    contains(bounds, point)
        && [
            (point.x - bounds.origin.x),
            (point.x - end(bounds).x),
            (point.y - bounds.origin.y),
            (point.y - end(bounds).y),
        ]
        .into_iter()
        .any(|offset| offset.abs() <= TOLERANCE)
}
