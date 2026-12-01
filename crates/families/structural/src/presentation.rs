//! Present structural occurrences and exchange measured and placed graphs with layout engines.

use std::collections::{BTreeMap, HashMap, HashSet};

use diagrs_core::{Block, Origin};
use diagrs_graphics::{
    annotate, Color, Font, Item, LightTheme, MeasuredText, OccurrenceId, Paint, PathCommand, Point,
    Presenter, Rect, Scene, Size, Strength,
};

use crate::{
    Direction, Element, ElementId, ElementKind, Model, PortKind, Presentation, RelationId,
    RelationKind, Structural,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelObject {
    Element(ElementId),
    Relation(RelationId),
}

#[derive(Clone, Debug)]
pub struct Association {
    pub model: ModelObject,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Constraint<T> {
    pub value: T,
    pub strength: Strength,
    /// The containing occurrence, or the root when absent.
    pub scope: Option<OccurrenceId>,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    North,
    East,
    South,
    West,
}

#[derive(Clone, Debug)]
pub struct Style {
    pub fill: Color,
    pub stroke: Color,
    pub text: Color,
    pub font_size: f64,
    pub wrap_width: f64,
}

#[derive(Clone, Debug)]
pub struct ViewNode {
    pub id: OccurrenceId,
    pub parent: Option<OccurrenceId>,
    pub kind: ElementKind,
    pub side: Option<Constraint<Side>>,
    pub labels: Vec<String>,
    pub style: Style,
}

#[derive(Clone, Debug)]
pub struct ViewEdge {
    pub id: OccurrenceId,
    pub from: OccurrenceId,
    pub to: OccurrenceId,
    pub kind: RelationKind,
    pub hidden: bool,
    pub direction: Option<Constraint<Direction>>,
    pub label: Option<String>,
}

#[derive(Clone, Debug)]
pub struct View {
    pub nodes: Vec<ViewNode>,
    pub edges: Vec<ViewEdge>,
    associations: HashMap<OccurrenceId, Association>,
    pub canvas: Color,
    pub orientation: Option<Constraint<Direction>>,
    pub document: diagrs_core::DocumentPresentation<ElementId>,
    groups: Vec<Vec<OccurrenceId>>,
    group_base: usize,
}

impl View {
    pub fn association(&self, id: OccurrenceId) -> Option<&Association> {
        self.associations.get(&id)
    }

    pub fn occurrences(&self) -> impl Iterator<Item = (OccurrenceId, &Association)> {
        self.nodes
            .iter()
            .map(|node| node.id)
            .chain(self.edges.iter().map(|edge| edge.id))
            .filter_map(|id| self.association(id).map(|association| (id, association)))
    }

    /// Retains selected elements, their ancestors and relations with two retained endpoints.
    pub fn retain(&mut self, mut visible: impl FnMut(ElementId) -> bool) {
        let parents: HashMap<_, _> = self
            .nodes
            .iter()
            .map(|node| (node.id, node.parent))
            .collect();
        let mut kept = HashSet::new();
        for node in &self.nodes {
            if let Some(Association {
                model: ModelObject::Element(id),
                ..
            }) = self.association(node.id)
            {
                if visible(*id) {
                    let ancestors = std::iter::successors(Some(node.id), |id| parents[id]);
                    kept.extend(ancestors);
                }
            }
        }
        self.nodes.retain(|node| kept.contains(&node.id));
        self.edges
            .retain(|edge| kept.contains(&edge.from) && kept.contains(&edge.to));
        kept.extend(self.edges.iter().map(|edge| edge.id));
        self.associations.retain(|id, _| kept.contains(id));
    }
}

#[derive(Clone, Debug)]
pub struct MeasuredNode {
    pub id: OccurrenceId,
    pub parent: Option<OccurrenceId>,
    pub size: Size,
    pub labels: Vec<MeasuredText>,
}

#[derive(Clone, Debug)]
pub struct MeasuredPort {
    pub id: OccurrenceId,
    pub owner: OccurrenceId,
    pub size: Size,
    pub side: Constraint<Side>,
    pub label: MeasuredText,
}

#[derive(Clone, Debug)]
pub struct MeasuredEdge {
    pub id: OccurrenceId,
    pub from: OccurrenceId,
    pub to: OccurrenceId,
    pub hidden: bool,
    pub direction: Option<Constraint<Direction>>,
    pub label: Option<MeasuredText>,
}

#[derive(Clone, Debug, Default)]
pub struct MeasuredGraph {
    pub nodes: Vec<MeasuredNode>,
    pub ports: Vec<MeasuredPort>,
    pub edges: Vec<MeasuredEdge>,
    pub orientation: Option<Constraint<Direction>>,
}

#[derive(Clone, Debug)]
pub struct PlacedNode {
    pub bounds: Rect,
    /// Top-left origin of each measured label band, in order.
    pub labels: Vec<Point>,
}

#[derive(Clone, Debug)]
pub struct PlacedPort {
    pub bounds: Rect,
    pub anchor: Point,
    pub label: Point,
}

#[derive(Clone, Debug)]
pub struct PlacedEdge {
    /// Ordered from semantic source to target.
    pub route: Vec<Point>,
    pub label: Option<Point>,
}

#[derive(Clone, Debug, Default)]
pub struct PlacedGraph {
    pub size: Size,
    pub nodes: BTreeMap<OccurrenceId, PlacedNode>,
    pub ports: BTreeMap<OccurrenceId, PlacedPort>,
    pub edges: BTreeMap<OccurrenceId, PlacedEdge>,
}

pub const LABEL_INSET: f64 = 10.0;

pub struct StructuralPresenter {
    font: Font,
}

impl StructuralPresenter {
    pub fn new(font: Font) -> Self {
        Self { font }
    }

    pub fn build_view(&self, model: &Model, presentation: Option<&Presentation>) -> View {
        let ids: HashMap<_, _> = model
            .elements()
            .iter()
            .enumerate()
            .map(|(index, element)| (element.id, OccurrenceId(index)))
            .collect();
        let mut associations = HashMap::new();
        let nodes = model
            .elements()
            .iter()
            .map(|element| {
                let id = ids[&element.id];
                let parent = element.parent.map(|parent| ids[&parent]);
                associations.insert(
                    id,
                    Association {
                        model: ModelObject::Element(element.id),
                        origin: element.origin.clone(),
                    },
                );
                let side = match element.kind {
                    ElementKind::Port(kind) => Some(Constraint {
                        value: port_side(kind, element, model),
                        strength: Strength::Required,
                        scope: parent,
                        origin: element.origin.clone(),
                    }),
                    _ => None,
                };
                let mut style = Style {
                    fill: match element.kind {
                        ElementKind::Package => LightTheme::GROUP,
                        ElementKind::Port(_) => LightTheme::ACCENT,
                        _ => LightTheme::ELEMENT,
                    },
                    stroke: LightTheme::LINE,
                    text: LightTheme::INK,
                    font_size: if element.kind == ElementKind::Package {
                        LightTheme::GROUP_SIZE
                    } else {
                        LightTheme::LABEL_SIZE
                    },
                    wrap_width: 220.0,
                };
                if let Some(properties) =
                    presentation.and_then(|data| data.elements.get(&element.id))
                {
                    if let Some(value) = &properties.fill {
                        let [r, g, b] = value.value;
                        style.fill = Color(r, g, b);
                    }
                    if let Some(value) = &properties.stroke {
                        let [r, g, b] = value.value;
                        style.stroke = Color(r, g, b);
                    }
                    if let Some(value) = &properties.text {
                        let [r, g, b] = value.value;
                        style.text = Color(r, g, b);
                    }
                    if let Some(value) = &properties.font_size {
                        style.font_size = value.value;
                    }
                }
                ViewNode {
                    id,
                    parent,
                    kind: element.kind,
                    side,
                    style,
                    labels: vec![presentation
                        .and_then(|data| data.element_labels.get(&element.id))
                        .cloned()
                        .unwrap_or_else(|| element.name.replace(r"\n", "\n"))],
                }
            })
            .collect();

        let edges = model
            .relations()
            .iter()
            .enumerate()
            .map(|(index, relation)| {
                let id = OccurrenceId(ids.len() + index);
                associations.insert(
                    id,
                    Association {
                        model: ModelObject::Relation(RelationId(index)),
                        origin: relation.origin.clone(),
                    },
                );
                let scope = model.ancestors(relation.from).find(|ancestor| {
                    model
                        .ancestors(relation.to)
                        .any(|other| other.id == ancestor.id)
                });
                ViewEdge {
                    id,
                    from: ids[&relation.from],
                    to: ids[&relation.to],
                    hidden: relation.hidden,
                    kind: relation.kind,
                    direction: relation.direction.map(|value| Constraint {
                        value,
                        strength: Strength::Preference,
                        scope: scope.map(|element| ids[&element.id]),
                        origin: relation.origin.clone(),
                    }),
                    label: presentation
                        .and_then(|data| data.relation_labels.get(&RelationId(index)))
                        .cloned()
                        .or_else(|| {
                            relation
                                .label
                                .as_ref()
                                .map(|label| label.replace(r"\n", "\n"))
                        }),
                }
            })
            .collect();
        let document = presentation
            .map(|presentation| presentation.document.clone())
            .unwrap_or_default();
        let orientation = presentation
            .and_then(|presentation| presentation.sideways.as_ref())
            .map(|style| Constraint {
                value: if style.value {
                    Direction::Right
                } else {
                    Direction::Down
                },
                strength: Strength::Preference,
                scope: None,
                origin: style.origin.clone(),
            });
        let groups = document
            .groups
            .iter()
            .map(|group| {
                group
                    .members
                    .iter()
                    .filter_map(|id| ids.get(id).copied())
                    .collect()
            })
            .collect();
        let mut view = View {
            nodes,
            edges,
            associations,
            canvas: document
                .canvas
                .as_ref()
                .map_or(LightTheme::CANVAS, |fill| fill.value.into()),
            orientation,
            document,
            groups,
            group_base: model.elements().len() + model.relations().len(),
        };
        if let Some(presentation) = presentation {
            view.retain(|id| {
                model.element(id).is_some_and(|element| {
                    !presentation.hidden.contains(&element.id)
                        && model
                            .ancestors(id)
                            .all(|ancestor| !presentation.hidden.contains(&ancestor.id))
                })
            });
        }
        view
    }

    /// Paint using the measurements supplied to layout. Styles that affect only
    /// painting can be changed on the view between measuring and painting.
    pub fn paint_measured(
        &self,
        view: &View,
        measured: &MeasuredGraph,
        placed: &PlacedGraph,
    ) -> Scene {
        let mut scene = Scene {
            size: placed.size,
            ..Scene::default()
        };
        let labels: HashMap<_, _> = measured
            .nodes
            .iter()
            .map(|node| (node.id, &node.labels))
            .collect();
        let edge_labels: HashMap<_, _> = measured
            .edges
            .iter()
            .filter_map(|edge| edge.label.as_ref().map(|label| (edge.id, label)))
            .collect();
        let port_labels: HashMap<_, _> = measured
            .ports
            .iter()
            .map(|port| (port.id, &port.label))
            .collect();
        for node in &view.nodes {
            if let Some(geometry) = placed.nodes.get(&node.id) {
                draw_box(&mut scene, node, geometry.bounds);
                if let Some(texts) = labels.get(&node.id) {
                    for (&origin, text) in geometry.labels.iter().zip(*texts) {
                        draw_text(&mut scene, node.id, origin, text, node.style.text);
                    }
                }
            }
        }
        for edge in view.edges.iter().filter(|edge| !edge.hidden) {
            if let Some(geometry) = placed.edges.get(&edge.id) {
                draw_edge(&mut scene, edge, geometry);
                if let (Some(origin), Some(text)) = (geometry.label, edge_labels.get(&edge.id)) {
                    LightTheme::label_backing(&mut scene, edge.id, origin, text, view.canvas);
                    draw_text(&mut scene, edge.id, origin, text, LightTheme::INK);
                }
            }
        }
        for node in &view.nodes {
            if let Some(geometry) = placed.ports.get(&node.id) {
                draw_box(&mut scene, node, geometry.bounds);
                if let Some(label) = port_labels.get(&node.id) {
                    draw_text(&mut scene, node.id, geometry.label, label, node.style.text);
                }
            }
        }
        annotate(&mut scene, &view.document.annotations, &self.font, |id| {
            view.occurrences().find_map(|(occurrence, association)| {
                (association.model == ModelObject::Element(id)).then_some(occurrence)
            })
        });
        LightTheme::canvas(&mut scene, view.canvas);
        scene
    }
}

fn port_side(kind: PortKind, element: &Element, model: &Model) -> Side {
    match kind {
        PortKind::Input => Side::West,
        PortKind::Output => Side::East,
        PortKind::Bidirectional => {
            if model
                .relations()
                .iter()
                .any(|edge| edge.to == element.id && edge.from != element.id)
            {
                Side::West
            } else {
                Side::East
            }
        }
    }
}

impl Presenter for StructuralPresenter {
    type Family = Structural;
    type View = View;
    type Measured = MeasuredGraph;
    type Placement = PlacedGraph;

    fn view(&self, model: &Model) -> View {
        self.build_view(model, None)
    }

    fn view_with_source(&self, model: &Model, block: &Block) -> View {
        self.build_view(model, block.presentation::<Presentation>())
    }

    fn measure(&self, view: &View) -> MeasuredGraph {
        let mut result = MeasuredGraph {
            orientation: view.orientation.clone(),
            ..MeasuredGraph::default()
        };
        for node in &view.nodes {
            let labels: Vec<_> = node
                .labels
                .iter()
                .map(|text| {
                    self.font
                        .measure(text, node.style.font_size, node.style.wrap_width)
                })
                .collect();
            if let (Some(side), Some(owner), Some(label)) =
                (&node.side, node.parent, labels.first())
            {
                result.ports.push(MeasuredPort {
                    id: node.id,
                    owner,
                    size: Size {
                        width: 7.0,
                        height: 7.0,
                    },
                    side: side.clone(),
                    label: label.clone(),
                });
            } else {
                let size = Size {
                    width: labels
                        .iter()
                        .map(|label| label.size.width)
                        .fold(0.0, f64::max)
                        + 2.0 * LABEL_INSET,
                    height: labels.iter().map(|label| label.size.height).sum::<f64>()
                        + 2.0 * LABEL_INSET,
                };
                result.nodes.push(MeasuredNode {
                    id: node.id,
                    parent: node.parent,
                    size,
                    labels,
                });
            }
        }
        for (index, group) in view.groups.iter().enumerate() {
            let id = OccurrenceId(view.group_base + index);
            let mut members = result
                .nodes
                .iter_mut()
                .filter(|node| group.contains(&node.id));
            let Some(first) = members.next() else {
                continue;
            };
            let parent = first.parent;
            let mut grouped = vec![first];
            grouped.extend(members.filter(|node| node.parent == parent));
            if grouped.len() < 2 {
                continue;
            }
            for node in grouped {
                node.parent = Some(id);
            }
            result.nodes.push(MeasuredNode {
                id,
                parent,
                size: Size::default(),
                labels: Vec::new(),
            });
        }
        result.edges = view
            .edges
            .iter()
            .map(|edge| MeasuredEdge {
                id: edge.id,
                from: edge.from,
                to: edge.to,
                hidden: edge.hidden,
                direction: edge.direction.clone(),
                label: edge
                    .label
                    .as_ref()
                    .filter(|_| !edge.hidden)
                    .map(|label| self.font.measure(label, LightTheme::EDGE_SIZE, 150.0)),
            })
            .collect();
        result
    }

    fn paint(&self, view: &View, placed: &PlacedGraph) -> Scene {
        self.paint_measured(view, &self.measure(view), placed)
    }

    fn paint_with_measurements(
        &self,
        view: &View,
        measured: &MeasuredGraph,
        placed: &PlacedGraph,
    ) -> Scene {
        self.paint_measured(view, measured, placed)
    }
}

fn draw_box(scene: &mut Scene, node: &ViewNode, bounds: Rect) {
    scene.items.push(Item {
        occurrence: Some(node.id),
        paint: Paint::Box {
            bounds,
            fill: node.style.fill,
            stroke: node.style.stroke,
        },
    });
}

fn draw_text(scene: &mut Scene, id: OccurrenceId, origin: Point, text: &MeasuredText, fill: Color) {
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::Text {
            origin,
            text: text.clone(),
            fill,
        },
    });
}

fn draw_edge(scene: &mut Scene, edge: &ViewEdge, geometry: &PlacedEdge) {
    let Some((&start, rest)) = geometry.route.split_first() else {
        return;
    };
    let mut commands = vec![PathCommand::Move(start)];
    commands.extend(rest.iter().copied().map(PathCommand::Line));
    if matches!(
        edge.kind,
        RelationKind::Dependency | RelationKind::Bidirectional
    ) {
        arrow(&mut commands, geometry.route.iter().rev().copied());
    }
    if edge.kind == RelationKind::Bidirectional {
        arrow(&mut commands, geometry.route.iter().copied());
    }
    scene.items.push(Item {
        occurrence: Some(edge.id),
        paint: Paint::Path {
            commands,
            fill: None,
            stroke: Some(LightTheme::LINE),
        },
    });
}

fn arrow(commands: &mut Vec<PathCommand>, mut points: impl Iterator<Item = Point>) {
    let Some(tip) = points.next() else { return };
    let Some(prev) = points.find(|point| *point != tip) else {
        return;
    };
    let dx = prev.x - tip.x;
    let dy = prev.y - tip.y;
    let length = dx.hypot(dy);
    let u = dx / length;
    let v = dy / length;
    let first = Point {
        x: tip.x + 7.0 * u + 3.0 * v,
        y: tip.y + 7.0 * v - 3.0 * u,
    };
    let second = Point {
        x: tip.x + 7.0 * u - 3.0 * v,
        y: tip.y + 7.0 * v + 3.0 * u,
    };
    commands.extend([
        PathCommand::Move(first),
        PathCommand::Line(tip),
        PathCommand::Line(second),
    ]);
}
