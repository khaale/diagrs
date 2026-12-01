//! Present authored process views using the shared graphics contracts.

use diagrs_core::{Block, Origin};
use diagrs_graphics::{
    Color, Font, Item, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, MeasuredText,
    OccurrenceId, Paint, PathCommand, Point, Presenter, Rect, Scene, Size,
};

use crate::{
    view::{AuthoredPlanes, Bounds, Occurrence, Plane},
    Model, NodeKind, ProcessFamily,
};

/// Occurrence IDs in the scene are indices into the selected plane's authored order.
#[derive(Default)]
pub struct ProcessView {
    plane: Option<Plane>,
    elements: Vec<Option<Element>>,
}

struct Element {
    kind: Option<NodeKind>,
    name: Option<String>,
    origin: Origin,
}

impl ProcessView {
    pub fn plane(&self) -> Option<&Plane> {
        self.plane.as_ref()
    }

    pub fn occurrence(&self, id: OccurrenceId) -> Option<&Occurrence> {
        self.plane()?.occurrences.get(id.0)
    }

    pub fn semantic_origin(&self, id: OccurrenceId) -> Option<&Origin> {
        Some(&self.elements.get(id.0)?.as_ref()?.origin)
    }
}

pub struct ProcessPresenter {
    font: Font,
}

impl ProcessPresenter {
    pub fn new(font: Font) -> Self {
        Self { font }
    }
}

/// Geometry remains in authored coordinates until the root scene translation.
pub struct MeasuredProcess {
    occurrences: Vec<Option<MeasuredOccurrence>>,
}

struct MeasuredOccurrence {
    geometry: Geometry,
    label: Option<Label>,
}

enum Geometry {
    Shape {
        kind: NodeKind,
        bounds: Rect,
        marker_visible: bool,
    },
    Edge(Vec<Point>),
}

struct Label {
    bounds: Option<Rect>,
    origin: Point,
    text: MeasuredText,
}

impl Presenter for ProcessPresenter {
    type Family = ProcessFamily;
    type View = ProcessView;
    type Measured = MeasuredProcess;
    type Placement = PlacedProcess;

    fn view(&self, _model: &Model) -> ProcessView {
        ProcessView::default()
    }

    fn view_with_source(&self, model: &Model, block: &Block) -> ProcessView {
        self.select_view(model, block, None).unwrap_or_default()
    }

    fn select_view(
        &self,
        model: &Model,
        block: &Block,
        view_id: Option<&str>,
    ) -> Result<ProcessView, String> {
        let planes = AuthoredPlanes::from_block(block)
            .filter(|planes| planes.first().is_some())
            .ok_or(
                "No authored diagram plane. Supply BPMN DI containing a BPMNDiagram and BPMNPlane.",
            )?;
        let plane = match view_id {
            None => planes.first(),
            Some(id) => planes.plane(id).or_else(|| {
                planes
                    .planes
                    .iter()
                    .find(|plane| plane.diagram_id.as_deref() == Some(id))
            }),
        }
        .ok_or_else(|| {
            let ids: Vec<_> = planes
                .planes
                .iter()
                .flat_map(|plane| [plane.id.as_deref(), plane.diagram_id.as_deref()])
                .flatten()
                .collect();
            format!(
                "Unknown authored view {:?}. Available diagram and plane IDs: {}.",
                view_id.unwrap_or_default(),
                ids.join(", ")
            )
        })?;
        let elements = plane
            .occurrences
            .iter()
            .map(|occurrence| match occurrence {
                Occurrence::Shape(shape) => model.node(&shape.node).map(|node| Element {
                    kind: Some(node.kind),
                    name: node.name.clone(),
                    origin: node.origin.clone(),
                }),
                Occurrence::Edge(edge) => model.flow(&edge.flow).map(|flow| Element {
                    kind: None,
                    name: flow.name.clone(),
                    origin: flow.origin.clone(),
                }),
            })
            .collect();
        Ok(ProcessView {
            plane: Some(plane.clone()),
            elements,
        })
    }

    fn measure(&self, view: &ProcessView) -> MeasuredProcess {
        let occurrences = view
            .plane()
            .into_iter()
            .flat_map(|plane| &plane.occurrences)
            .zip(&view.elements)
            .map(|(occurrence, element)| {
                let element = element.as_ref()?;
                let (geometry, authored_label, fallback, wrap_width, font_size) = match occurrence {
                    Occurrence::Shape(shape) => {
                        let bounds = rect(&shape.bounds);
                        let kind = element.kind?;
                        let mut center = center(bounds);
                        let task = kind == NodeKind::Task;
                        if !task {
                            center.y = bounds.origin.y + bounds.size.height + 12.0;
                        }
                        (
                            Geometry::Shape {
                                kind,
                                bounds,
                                marker_visible: shape.marker_visible == Some(true),
                            },
                            shape.label_bounds.as_ref(),
                            center,
                            if task {
                                (bounds.size.width - 12.0).max(1.0)
                            } else {
                                90.0
                            },
                            if task { 12.0 } else { 11.0 },
                        )
                    }
                    Occurrence::Edge(edge) => {
                        let points: Vec<_> = edge
                            .waypoints
                            .iter()
                            .map(|point| Point {
                                x: point.x,
                                y: point.y,
                            })
                            .collect();
                        let fallback = edge_label_center(&points);
                        (
                            Geometry::Edge(points),
                            edge.label_bounds.as_ref(),
                            fallback,
                            90.0,
                            11.0,
                        )
                    }
                };
                let label = element
                    .name
                    .as_deref()
                    .filter(|name| !name.trim().is_empty())
                    .map(|name| {
                        let bounds = authored_label.map(rect);
                        let text = self.font.measure(
                            name,
                            font_size,
                            bounds.map_or(wrap_width, |bounds| bounds.size.width),
                        );
                        let center = bounds.map_or(fallback, center);
                        let origin = center.offset(Point {
                            x: -text.size.width / 2.0,
                            y: -text.size.height / 2.0,
                        });
                        Label {
                            bounds,
                            origin,
                            text,
                        }
                    });
                Some(MeasuredOccurrence { geometry, label })
            })
            .collect();
        MeasuredProcess { occurrences }
    }

    fn paint(&self, view: &ProcessView, placement: &PlacedProcess) -> Scene {
        self.paint_with_measurements(view, &self.measure(view), placement)
    }

    fn paint_with_measurements(
        &self,
        _view: &ProcessView,
        measured: &MeasuredProcess,
        placement: &PlacedProcess,
    ) -> Scene {
        let items = measured
            .occurrences
            .iter()
            .enumerate()
            .filter_map(|(index, occurrence)| {
                let occurrence = occurrence.as_ref()?;
                let id = OccurrenceId(index);
                let mut paints = match &occurrence.geometry {
                    Geometry::Shape {
                        kind,
                        bounds,
                        marker_visible,
                    } => shape(*kind, *bounds, *marker_visible),
                    Geometry::Edge(points) => route(points),
                };
                if let Some(label) = &occurrence.label {
                    paints.push(Paint::Text {
                        origin: label.origin,
                        text: label.text.clone(),
                        fill: Color::BLACK,
                    });
                }
                Some(Item {
                    occurrence: Some(id),
                    paint: Paint::Group {
                        offset: Point::default(),
                        clip: None,
                        items: paints
                            .into_iter()
                            .map(|paint| Item {
                                occurrence: Some(id),
                                paint,
                            })
                            .collect(),
                    },
                })
            })
            .collect();

        Scene {
            size: placement.size,
            items: vec![Item {
                occurrence: None,
                paint: Paint::Group {
                    offset: placement.offset,
                    clip: None,
                    items,
                },
            }],
            ..Scene::default()
        }
    }
}

/// Placement adapter for authored process geometry. The only transform is a
/// common translation to make room for the scene margin.
pub struct AuthoredPlacement;

pub struct PlacedProcess {
    pub offset: Point,
    pub size: Size,
}

impl LayoutEngine<MeasuredProcess, PlacedProcess> for AuthoredPlacement {
    fn place(
        &self,
        measured: &MeasuredProcess,
        _options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedProcess>, LayoutIssue> {
        let mut min = Point {
            x: f64::INFINITY,
            y: f64::INFINITY,
        };
        let mut max = Point {
            x: f64::NEG_INFINITY,
            y: f64::NEG_INFINITY,
        };
        {
            let mut add_point = |point: Point| {
                min.x = min.x.min(point.x);
                min.y = min.y.min(point.y);
                max.x = max.x.max(point.x);
                max.y = max.y.max(point.y);
            };
            for occurrence in measured.occurrences.iter().flatten() {
                match &occurrence.geometry {
                    Geometry::Shape { bounds, .. } => {
                        corners(*bounds).into_iter().for_each(&mut add_point)
                    }
                    Geometry::Edge(points) => points.iter().copied().for_each(&mut add_point),
                }
                if let Some(label) = &occurrence.label {
                    if let Some(bounds) = label.bounds {
                        corners(bounds).into_iter().for_each(&mut add_point);
                    }
                    corners(Rect {
                        origin: label.origin,
                        size: label.text.size,
                    })
                    .into_iter()
                    .for_each(&mut add_point);
                }
            }
        }
        if measured.occurrences.iter().all(Option::is_none) {
            min = Point::default();
            max = Point::default();
        }
        const MARGIN: f64 = 12.0;
        let size = Size {
            width: max.x - min.x + 2.0 * MARGIN,
            height: max.y - min.y + 2.0 * MARGIN,
        };
        if !size.width.is_finite() || !size.height.is_finite() {
            return Err(LayoutIssue::new(
                "Authored process geometry exceeds scene bounds",
            ));
        }
        Ok(LayoutOutput {
            placement: PlacedProcess {
                offset: Point {
                    x: MARGIN - min.x,
                    y: MARGIN - min.y,
                },
                size,
            },
            warnings: Vec::new(),
        })
    }
}

fn rect(bounds: &Bounds) -> Rect {
    Rect {
        origin: Point {
            x: bounds.x,
            y: bounds.y,
        },
        size: Size {
            width: bounds.width,
            height: bounds.height,
        },
    }
}

fn corners(bounds: Rect) -> [Point; 2] {
    [
        bounds.origin,
        bounds.origin.offset(Point {
            x: bounds.size.width,
            y: bounds.size.height,
        }),
    ]
}

fn center(bounds: Rect) -> Point {
    bounds.origin.offset(Point {
        x: bounds.size.width / 2.0,
        y: bounds.size.height / 2.0,
    })
}

fn edge_label_center(points: &[Point]) -> Point {
    let length = |pair: &[Point]| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
    points
        .windows(2)
        .max_by(|a, b| length(a).total_cmp(&length(b)))
        .map_or_else(
            || points.first().copied().unwrap_or_default(),
            |pair| Point {
                x: pair[0].x / 2.0 + pair[1].x / 2.0,
                y: pair[0].y / 2.0 + pair[1].y / 2.0 - 10.0,
            },
        )
}

fn path(commands: Vec<PathCommand>, fill: Option<Color>, stroke: Option<Color>) -> Paint {
    Paint::Path {
        commands,
        fill,
        stroke,
    }
}

fn polygon(points: &[Point], fill: Color, stroke: Option<Color>) -> Paint {
    let mut commands = vec![PathCommand::Move(points[0])];
    commands.extend(points[1..].iter().copied().map(PathCommand::Line));
    commands.push(PathCommand::Close);
    path(commands, Some(fill), stroke)
}

fn shape(kind: NodeKind, bounds: Rect, marker_visible: bool) -> Vec<Paint> {
    let black = Some(Color::BLACK);
    let white = Some(Color::WHITE);
    let Size { width, height } = bounds.size;
    let point = |x, y| bounds.origin.offset(Point { x, y });
    match kind {
        NodeKind::Task => vec![Paint::frame(bounds, 10.0, white, Color::BLACK)],
        NodeKind::StartEvent => vec![path(ellipse(bounds, 0.0), white, black)],
        NodeKind::EndEvent => vec![
            path(ellipse(bounds, 0.0), black, None),
            path(
                ellipse(bounds, 3.0_f64.min(width.min(height) / 4.0)),
                white,
                None,
            ),
        ],
        NodeKind::ExclusiveGateway => {
            let mut paints = vec![polygon(
                &[
                    point(width / 2.0, 0.0),
                    point(width, height / 2.0),
                    point(width / 2.0, height),
                    point(0.0, height / 2.0),
                ],
                Color::WHITE,
                black,
            )];
            if marker_visible {
                let x = width / 2.0;
                let y = height / 2.0;
                let r = width.min(height) * 0.17;
                let t = r * 0.22;
                paints.push(polygon(
                    &[
                        point(x - r, y - r + t),
                        point(x - r + t, y - r),
                        point(x, y - t),
                        point(x + r - t, y - r),
                        point(x + r, y - r + t),
                        point(x + t, y),
                        point(x + r, y + r - t),
                        point(x + r - t, y + r),
                        point(x, y + t),
                        point(x - r + t, y + r),
                        point(x - r, y + r - t),
                        point(x - t, y),
                    ],
                    Color::BLACK,
                    None,
                ));
            }
            paints
        }
    }
}

fn ellipse(bounds: Rect, inset: f64) -> Vec<PathCommand> {
    use PathCommand::{Close, Cubic, Move};

    let center = center(bounds);
    let x = bounds.size.width / 2.0 - inset;
    let y = bounds.size.height / 2.0 - inset;
    let (a, b) = (x * 0.5522847498, y * 0.5522847498);
    let point = |x, y| center.offset(Point { x, y });
    vec![
        Move(point(x, 0.0)),
        Cubic(point(x, b), point(a, y), point(0.0, y)),
        Cubic(point(-a, y), point(-x, b), point(-x, 0.0)),
        Cubic(point(-x, -b), point(-a, -y), point(0.0, -y)),
        Cubic(point(a, -y), point(x, -b), point(x, 0.0)),
        Close,
    ]
}

fn route(points: &[Point]) -> Vec<Paint> {
    let Some((&start, rest)) = points.split_first() else {
        return Vec::new();
    };
    let mut commands = vec![PathCommand::Move(start)];
    commands.extend(rest.iter().copied().map(PathCommand::Line));
    let mut paints = vec![path(commands, None, Some(Color::BLACK))];

    let end = *points.last().unwrap();
    if let Some(previous) = points.iter().rev().find(|point| **point != end) {
        let dx = end.x - previous.x;
        let dy = end.y - previous.y;
        let length = dx.hypot(dy);
        let unit = Point {
            x: dx / length,
            y: dy / length,
        };
        let depth = length.min(9.0);
        let half_width = depth * 0.4;
        let base = end.offset(Point {
            x: -unit.x * depth,
            y: -unit.y * depth,
        });
        paints.push(polygon(
            &[
                end,
                base.offset(Point {
                    x: -unit.y * half_width,
                    y: unit.x * half_width,
                }),
                base.offset(Point {
                    x: unit.y * half_width,
                    y: -unit.x * half_width,
                }),
            ],
            Color::BLACK,
            None,
        ));
    }
    paints
}
