use crate::OccurrenceId;

/// Logical pixel coordinates, with x increasing rightwards and y downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub start: Point,
    pub end: Point,
    pub occurrence: Option<OccurrenceId>,
}

#[derive(Default)]
pub struct Scene {
    pub lines: Vec<Line>,
}
