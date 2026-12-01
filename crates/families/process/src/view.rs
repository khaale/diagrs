//! Source-linked geometry accompanying a process model on an analyzed block.

use diagrs_core::{Block, SourceSpan};

#[derive(Clone, Debug, Default)]
pub struct AuthoredPlanes {
    pub planes: Vec<Plane>,
}

impl AuthoredPlanes {
    pub fn from_block(block: &Block) -> Option<&Self> {
        block.presentation()
    }

    /// The first available authored plane in document order.
    pub fn first(&self) -> Option<&Plane> {
        self.planes.first()
    }

    /// Lookup by authored plane ID.
    pub fn plane(&self, id: &str) -> Option<&Plane> {
        self.planes
            .iter()
            .find(|plane| plane.id.as_deref() == Some(id))
    }
}

#[derive(Clone, Debug)]
pub struct Plane {
    pub id: Option<String>,
    pub diagram_id: Option<String>,
    pub diagram_name: Option<String>,
    pub process: String,
    pub source: SourceSpan,
    pub diagram_source: SourceSpan,
    pub occurrences: Vec<Occurrence>,
}

#[derive(Clone, Debug)]
pub enum Occurrence {
    Shape(Shape),
    Edge(Edge),
}

#[derive(Clone, Debug)]
pub struct Shape {
    pub id: Option<String>,
    pub node: String,
    pub source: SourceSpan,
    pub bounds: Bounds,
    pub label_bounds: Option<Bounds>,
    pub marker_visible: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub id: Option<String>,
    pub flow: String,
    pub source: SourceSpan,
    pub waypoints: Vec<Waypoint>,
    pub label_bounds: Option<Bounds>,
}

#[derive(Clone, Debug)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub source: SourceSpan,
}

#[derive(Clone, Debug)]
pub struct Waypoint {
    pub x: f64,
    pub y: f64,
    pub source: SourceSpan,
}
