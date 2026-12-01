//! Present structural occurrences and exchange measured and placed graphs with layout engines.

mod inline_sprite;
mod symbols;

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap, HashSet},
};

use diagrs_core::{
    rich_text::{Inline, Inlines, RichBlock, RichDocument, TextAlign, TextAsset, TextStyle},
    Block, Origin, SpritePixels,
};
use diagrs_graphics::{
    annotate_measured, link_object, AnnotationLabel, Color, Font, Item, LightTheme, MeasuredText,
    NoteTarget, OccurrenceId, Paint, PathCommand, Point, Presenter, Rect, Scene, Size, Strength,
};

use crate::{
    Direction, Element, ElementId, ElementKind, LabelAlignment, LabelBand, Model, PortKind,
    Presentation, RelationId, RelationKind, Structural, Symbol,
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
    pub fill_end: Option<Color>,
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
    /// Formatting metadata associated with the original label values and positions.
    pub label_bands: Option<Vec<LabelBand>>,
    pub rich_label: Option<RichDocument>,
    pub stereotype: Option<(String, f64, Color)>,
    pub label_alignment: LabelAlignment,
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
    pub rich_label: Option<RichDocument>,
    pub stroke: Color,
    pub stroke_width: f64,
    pub text: Color,
    pub font_size: f64,
    pub bold: bool,
    pub label_background: Option<Color>,
}

#[derive(Clone, Debug)]
pub struct View {
    pub nodes: Vec<ViewNode>,
    pub edges: Vec<ViewEdge>,
    associations: HashMap<OccurrenceId, Association>,
    pub canvas: Color,
    pub default_direction: Option<Direction>,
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
    pub labels: Vec<MeasuredLabel>,
    pub label_alignment: LabelAlignment,
    /// Size of the UML symbol reserved in a gutter to the right of the label bands.
    pub component_symbol: Option<Size>,
    /// Square glyph diameter for external labels. Its measured size includes the
    /// label bands in their default position below the glyph.
    pub interface_diameter: Option<f64>,
}

impl MeasuredNode {
    pub fn label_right_inset(&self) -> f64 {
        LABEL_INSET
            + self
                .component_symbol
                .map_or(0.0, |symbol| symbol.width + SYMBOL_GAP)
    }

    pub fn label_size(&self) -> Size {
        Size {
            width: self
                .labels
                .iter()
                .map(|label| label.size.width)
                .fold(0.0, f64::max),
            height: self.labels.iter().map(|label| label.size.height).sum(),
        }
    }

    pub fn header_height(&self) -> f64 {
        let labels = self.label_size().height;
        let content = self
            .component_symbol
            .map_or(labels, |symbol| labels.max(symbol.height));
        if self.interface_diameter.is_some() {
            content
        } else {
            // Decorated containers reserve the same interior header as leaves.
            content.max(self.size.height - 2.0 * LABEL_INSET)
        }
    }
}

#[derive(Clone, Debug)]
pub struct MeasuredLabel {
    pub size: Size,
    pub content: LabelContent,
}

#[derive(Clone, Debug)]
pub enum LabelContent {
    Text(MeasuredText, Option<Color>),
    Sprite(SpritePixels),
    Inline(Vec<PositionedLabel>),
}

#[derive(Clone, Debug)]
pub struct PositionedLabel {
    pub offset: Point,
    pub content: LabelContent,
}

impl From<MeasuredText> for MeasuredLabel {
    fn from(text: MeasuredText) -> Self {
        Self {
            size: text.size,
            content: LabelContent::Text(text, None),
        }
    }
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
    pub annotations: Vec<AnnotationLabel>,
    pub default_direction: Option<Direction>,
}

#[derive(Clone, Debug)]
pub struct PlacedNode {
    /// Shape bounds. Interface labels are placed separately outside these bounds.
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
pub const INTERFACE_LABEL_GAP: f64 = 5.0;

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
                    fill_end: None,
                    stroke: LightTheme::LINE,
                    text: LightTheme::INK,
                    font_size: if element.kind == ElementKind::Package {
                        LightTheme::GROUP_SIZE
                    } else {
                        LightTheme::LABEL_SIZE
                    },
                    wrap_width: 220.0,
                };
                let properties = presentation.and_then(|data| data.elements.get(&element.id));
                if let Some(properties) = properties {
                    if let Some(value) = &properties.fill {
                        let [r, g, b] = value.value;
                        style.fill = Color(r, g, b);
                        style.fill_end = properties.fill_end.map(Into::into);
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
                let stereotype_size = properties.and_then(|style| style.stereotype_size.as_ref());
                let stereotype_text = properties.and_then(|style| style.stereotype_text.as_ref());
                let show_stereotype = presentation
                    .and_then(|data| data.show_stereotypes)
                    .unwrap_or(true);
                let stereotype = (show_stereotype
                    && !element.roles.is_empty()
                    && matches!(
                        element.kind,
                        ElementKind::Rectangle
                            | ElementKind::Component
                            | ElementKind::Package
                            | ElementKind::Interface
                            | ElementKind::Symbol(_)
                    ))
                .then(|| {
                    (
                        element
                            .roles
                            .iter()
                            .map(|role| format!("«{role}»"))
                            .collect::<Vec<_>>()
                            .join(" "),
                        stereotype_size.map_or(12.0, |size| size.value),
                        stereotype_text.map_or(style.text, |color| color.value.into()),
                    )
                });
                let label_bands = presentation.and_then(|data| data.label_bands.get(&element.id));
                let labels = label_bands.map_or_else(
                    || {
                        vec![presentation
                            .and_then(|data| data.element_labels.get(&element.id))
                            .cloned()
                            .unwrap_or_else(|| element.name.replace(r"\n", "\n"))]
                    },
                    |bands| bands.iter().map(|band| band.label().to_owned()).collect(),
                );
                let label_alignment = presentation
                    .and_then(|data| data.label_alignments.get(&element.id).copied())
                    .unwrap_or(if element.kind == ElementKind::Interface {
                        LabelAlignment::Center
                    } else {
                        LabelAlignment::Left
                    });
                ViewNode {
                    id,
                    parent,
                    kind: element.kind,
                    side,
                    style,
                    stereotype,
                    label_alignment,
                    label_bands: label_bands.cloned(),
                    rich_label: presentation
                        .and_then(|data| data.rich_elements.get(&element.id))
                        .cloned(),
                    labels,
                }
            })
            .collect();

        let relation_style = presentation.map(|data| &data.relation_style);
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
                    label_background: relation_style
                        .and_then(|style| style.fill.as_ref())
                        .map(|fill| fill.value.into()),
                    stroke: relation_style
                        .and_then(|style| style.stroke.as_ref())
                        .map_or(LightTheme::LINE, |value| value.value.into()),
                    stroke_width: relation_style
                        .and_then(|style| style.stroke_width.as_ref())
                        .map_or(1.0, |value| value.value),
                    text: relation_style
                        .and_then(|style| style.text.as_ref())
                        .map_or(LightTheme::INK, |value| value.value.into()),
                    font_size: relation_style
                        .and_then(|style| style.font_size.as_ref())
                        .map_or(LightTheme::EDGE_SIZE, |value| value.value),
                    bold: presentation
                        .is_some_and(|data| data.bold_relations.contains(&RelationId(index))),
                    direction: relation.direction.map(|value| Constraint {
                        value,
                        strength: Strength::Preference,
                        scope: scope.map(|element| ids[&element.id]),
                        origin: relation.origin.clone(),
                    }),
                    rich_label: presentation
                        .and_then(|data| data.rich_relations.get(&RelationId(index)))
                        .cloned(),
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
            default_direction: presentation.and_then(|data| data.default_direction),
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
        let measured_nodes: HashMap<_, _> =
            measured.nodes.iter().map(|node| (node.id, node)).collect();
        let fills: HashMap<_, _> = view
            .nodes
            .iter()
            .map(|node| (node.id, node.style.fill))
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
        let mut symbol_outlines = HashMap::new();
        let symbols: HashMap<_, _> = view
            .nodes
            .iter()
            .filter_map(|node| match node.kind {
                ElementKind::Symbol(symbol) => Some((node.id, symbol)),
                _ => None,
            })
            .collect();
        for node in paint_order(&view.nodes) {
            if let Some(geometry) = placed.nodes.get(&node.id) {
                let start = scene.items.len();
                let measured_node = measured_nodes.get(&node.id);
                if let Some(&symbol) = symbols.get(&node.id) {
                    symbol_outlines.insert(
                        node.id,
                        symbols::paint(&mut scene, node, symbol, geometry.bounds),
                    );
                } else if measured_node.is_some_and(|node| node.interface_diameter.is_some()) {
                    draw_interface(&mut scene, node, geometry.bounds);
                } else {
                    draw_box(&mut scene, node, geometry.bounds);
                }
                let link = view.association(node.id).and_then(|item| match item.model {
                    ModelObject::Element(id) => view.document.object_link(id),
                    _ => None,
                });
                if let Some(measured) = measured_node {
                    let label_surface = if measured.interface_diameter.is_some() {
                        node.parent
                            .and_then(|id| fills.get(&id).copied())
                            .unwrap_or(view.canvas)
                    } else {
                        node.style.fill
                    };
                    if let Some(size) = measured.component_symbol {
                        draw_component_symbol(&mut scene, node, geometry.bounds, size);
                    }
                    for (&origin, label) in geometry.labels.iter().zip(&measured.labels) {
                        let origin = symbols.get(&node.id).map_or(origin, |&symbol| {
                            origin.offset(symbols::label_offset(symbol, measured.size))
                        });
                        draw_label(&mut scene, node, origin, &label.content, label_surface);
                    }
                }
                if let Some(link) = link {
                    link_object(&mut scene, start, node.id, link);
                }
            }
        }
        for edge in view.edges.iter().filter(|edge| !edge.hidden) {
            if let Some(geometry) = placed.edges.get(&edge.id) {
                let mut route = Cow::Borrowed(geometry.route.as_slice());
                let last = route.len().saturating_sub(1);
                for (id, index, neighbor) in
                    [(edge.from, 0, 1), (edge.to, last, last.saturating_sub(1))]
                {
                    if let (Some(&symbol), Some(node), Some(&tip), Some(&adjacent)) = (
                        symbols.get(&id),
                        placed.nodes.get(&id),
                        geometry.route.get(index),
                        geometry.route.get(neighbor),
                    ) {
                        route.to_mut()[index] = symbols::attachment(
                            symbol,
                            node.bounds,
                            &symbol_outlines[&id],
                            tip,
                            adjacent,
                        );
                    }
                }
                draw_edge(&mut scene, edge, &route);
                if let (Some(origin), Some(text)) = (geometry.label, edge_labels.get(&edge.id)) {
                    if let Some(fill) = edge.label_background {
                        LightTheme::label_backing(&mut scene, edge.id, origin, text, fill);
                    }
                    draw_text(&mut scene, edge.id, origin, text, edge.text);
                }
            }
        }
        draw_port_junctions(&mut scene, view, placed);
        for node in &view.nodes {
            if let Some(geometry) = placed.ports.get(&node.id) {
                draw_box(&mut scene, node, geometry.bounds);
                if let Some(label) = port_labels.get(&node.id) {
                    draw_text(&mut scene, node.id, geometry.label, label, node.style.text);
                }
            }
        }
        if !view.document.annotations.is_empty() {
            let occupied_bounds = |id| {
                placed
                    .nodes
                    .get(&id)
                    .map(|geometry| {
                        let bounds = geometry.bounds;
                        let Some(node) = measured_nodes
                            .get(&id)
                            .filter(|node| node.interface_diameter.is_some())
                        else {
                            return bounds;
                        };
                        geometry.labels.iter().zip(&node.labels).fold(
                            bounds,
                            |occupied, (origin, label)| {
                                let top_left = Point {
                                    x: occupied.origin.x.min(origin.x),
                                    y: occupied.origin.y.min(origin.y),
                                };
                                let right = (occupied.origin.x + occupied.size.width)
                                    .max(origin.x + label.size.width);
                                let bottom = (occupied.origin.y + occupied.size.height)
                                    .max(origin.y + label.size.height);
                                Rect {
                                    origin: top_left,
                                    size: Size {
                                        width: right - top_left.x,
                                        height: bottom - top_left.y,
                                    },
                                }
                            },
                        )
                    })
                    .or_else(|| placed.ports.get(&id).map(|geometry| geometry.bounds))
            };
            let obstacles: Vec<_> = view
                .nodes
                .iter()
                .filter_map(|node| occupied_bounds(node.id))
                .chain(view.edges.iter().filter_map(|edge| {
                    let origin = placed.edges.get(&edge.id)?.label?;
                    let text = edge_labels.get(&edge.id)?;
                    Some(Rect {
                        origin,
                        size: text.size,
                    })
                }))
                .collect();
            annotate_measured(
                &mut scene,
                &view.document.annotations,
                &measured.annotations,
                &obstacles,
                |_, annotation, id| {
                    let occurrence = view.occurrences().find_map(|(occurrence, association)| {
                        (association.model == ModelObject::Element(id)).then_some(occurrence)
                    })?;
                    let mut bounds = occupied_bounds(occurrence)?;
                    if let (Some(&symbol), Some(outline), Some(node)) = (
                        symbols.get(&occurrence),
                        symbol_outlines.get(&occurrence),
                        placed.nodes.get(&occurrence),
                    ) {
                        if bounds == node.bounds {
                            bounds = symbols::note_anchor(
                                symbol,
                                bounds,
                                outline,
                                &annotation.placement,
                            );
                        }
                    }
                    Some(NoteTarget { occurrence, bounds })
                },
            );
        }
        LightTheme::canvas(&mut scene, view.canvas);
        scene
    }
}

// Declaration order normally puts a container first. A forward reference can
// give its child an earlier semantic ID, so order only the affected paintings.
fn paint_order(nodes: &[ViewNode]) -> Vec<&ViewNode> {
    let by_id: HashMap<_, _> = nodes.iter().map(|node| (node.id, node)).collect();
    let mut seen = HashSet::new();
    let mut order = Vec::with_capacity(nodes.len());
    let mut pending = Vec::new();
    for node in nodes {
        let mut current = Some(node);
        while let Some(node) = current.filter(|node| seen.insert(node.id)) {
            pending.push(node);
            current = node.parent.and_then(|id| by_id.get(&id).copied());
        }
        order.extend(pending.drain(..).rev());
    }
    order
}

// These are the C4 bands and simple inline sprites already positioned by this presenter.
fn legacy_bands(document: &RichDocument) -> bool {
    fn compatible(content: &Inlines) -> bool {
        content.iter().all(|node| match &node.value {
            Inline::Text(_) => true,
            Inline::Asset(TextAsset::Sprite { scale, color, .. }) => {
                *scale == 1.0 && color.is_none()
            }
            _ => false,
        })
    }

    document.blocks.iter().all(|block| match &block.value {
        RichBlock::Heading { level: 2, content } => compatible(content),
        RichBlock::Paragraph(content) => {
            if let [node] = content.as_slice() {
                if let Inline::Styled { style, content } = &node.value {
                    let legacy = TextStyle {
                        size: style.size,
                        italic: style.italic,
                        ..TextStyle::default()
                    };
                    return &legacy == style && compatible(content);
                }
            }
            compatible(content)
        }
        _ => false,
    })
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
        self.measure_with_widths(view, &BTreeMap::new())
    }

    fn measure_with_widths(
        &self,
        view: &View,
        widths: &BTreeMap<OccurrenceId, f64>,
    ) -> MeasuredGraph {
        let mut result = MeasuredGraph {
            orientation: view.orientation.clone(),
            default_direction: view.default_direction,
            annotations: view
                .document
                .annotations
                .iter()
                .enumerate()
                .map(|(index, annotation)| {
                    AnnotationLabel::measure(
                        annotation,
                        &self.font,
                        &view.document.sprites,
                        widths
                            .get(&OccurrenceId(view.group_base + view.groups.len() + index))
                            .copied(),
                    )
                })
                .collect(),
            ..MeasuredGraph::default()
        };
        for node in &view.nodes {
            let width = widths
                .get(&node.id)
                .copied()
                .unwrap_or(node.style.wrap_width);
            let measure_text = |text: &str, size, bold, italic| {
                let mut measured = self.font.measure_styled(text, size, width, bold, italic);
                align_text_lines(&mut measured, node.label_alignment);
                measured
            };
            let rich = node.rich_label.as_ref().filter(|document| {
                let plain = matches!(node.labels.as_slice(), [label] if document.blocks.iter().all(|block|
                    matches!(&block.value, RichBlock::Paragraph(content)
                        if content.iter().all(|node| matches!(node.value, Inline::Text(_) | Inline::Break))))
                    && document.plain_text() == *label);
                let is_artwork = |name| view.document.sprites.iter().rev()
                    .find(|sprite| sprite.name == name)
                    .is_some_and(|sprite| sprite.image.is_some());
                let artwork = node.label_bands.iter().flatten().any(|band| match band {
                    LabelBand::Text { sprites, .. } => sprites.iter().any(|sprite| is_artwork(sprite.name.as_str())),
                    LabelBand::Sprite(name) => is_artwork(name.as_str()),
                });
                !plain && (artwork || node.label_bands.is_none() || !legacy_bands(document))
            });
            let mut labels: Vec<MeasuredLabel> = if let Some(document) = rich {
                vec![self
                    .font
                    .measure_rich_aligned(
                        document,
                        node.style.font_size,
                        width,
                        &TextStyle::default(),
                        &view.document.sprites,
                        match node.label_alignment {
                            LabelAlignment::Left => TextAlign::Left,
                            LabelAlignment::Center => TextAlign::Center,
                            LabelAlignment::Right => TextAlign::Right,
                        },
                    )
                    .into()]
            } else {
                node.labels
                    .iter()
                    .enumerate()
                    .map(|(index, text)| {
                        let band = node
                            .label_bands
                            .as_ref()
                            .and_then(|bands| bands.get(index))
                            .filter(|band| band.label() == text);
                        match band {
                            Some(LabelBand::Text {
                                size,
                                bold,
                                italic,
                                sprites,
                                ..
                            }) => {
                                let size = size.unwrap_or(node.style.font_size);
                                if sprites.is_empty() {
                                    measure_text(text, size, *bold, *italic).into()
                                } else {
                                    inline_sprite::measure(
                                        text,
                                        sprites,
                                        &view.document.sprites,
                                        width,
                                        node.label_alignment,
                                        |run, width| {
                                            self.font
                                                .measure_styled(run, size, width, *bold, *italic)
                                        },
                                    )
                                }
                            }
                            Some(LabelBand::Sprite(name)) => view
                                .document
                                .sprites
                                .iter()
                                .rev()
                                .find(|sprite| sprite.name == *name)
                                .and_then(|sprite| sprite.pixels())
                                .map_or_else(
                                    || {
                                        measure_text(text, node.style.font_size, false, false)
                                            .into()
                                    },
                                    |pixels| {
                                        let (width, height) = pixels.dimensions();
                                        MeasuredLabel {
                                            size: Size {
                                                width: width as f64,
                                                height: height as f64,
                                            },
                                            content: LabelContent::Sprite(pixels),
                                        }
                                    },
                                ),
                            None => measure_text(text, node.style.font_size, false, false).into(),
                        }
                    })
                    .collect()
            };
            if let Some((text, size, color)) = &node.stereotype {
                let text = measure_text(text, *size, false, true);
                labels.insert(
                    0,
                    MeasuredLabel {
                        size: text.size,
                        content: LabelContent::Text(text, Some(*color)),
                    },
                );
            }
            if let (Some(side), Some(owner), Some(LabelContent::Text(label, _))) = (
                &node.side,
                node.parent,
                labels.first().map(|label| &label.content),
            ) {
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
                let component_symbol =
                    (node.kind == ElementKind::Component).then_some(COMPONENT_SYMBOL);
                let interface_diameter = match node.kind {
                    ElementKind::Interface | ElementKind::Symbol(Symbol::Circle) => {
                        Some(INTERFACE_DIAMETER)
                    }
                    ElementKind::Symbol(Symbol::Actor | Symbol::ActorBusiness) => Some(40.0),
                    ElementKind::Symbol(Symbol::Boundary | Symbol::Control | Symbol::Entity) => {
                        Some(24.0)
                    }
                    _ => None,
                };
                let mut measured = MeasuredNode {
                    id: node.id,
                    parent: node.parent,
                    size: Size::default(),
                    labels,
                    label_alignment: node.label_alignment,
                    component_symbol,
                    interface_diameter,
                };
                let label = measured.label_size();
                measured.size = if let Some(diameter) = interface_diameter {
                    Size {
                        width: label.width.max(diameter),
                        height: diameter + INTERFACE_LABEL_GAP + label.height,
                    }
                } else {
                    Size {
                        width: label.width + LABEL_INSET + measured.label_right_inset(),
                        height: measured.header_height() + 2.0 * LABEL_INSET,
                    }
                };
                if let ElementKind::Symbol(symbol) = node.kind {
                    symbols::padding(symbol, &mut measured.size);
                }
                result.nodes.push(measured);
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
                label_alignment: LabelAlignment::Left,
                component_symbol: None,
                interface_diameter: None,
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
                label: (!edge.hidden)
                    .then(|| {
                        let width = widths.get(&edge.id).copied().unwrap_or(150.0);
                        if let Some(document) = &edge.rich_label {
                            Some(self.font.measure_rich(
                                document,
                                edge.font_size,
                                width,
                                &TextStyle {
                                    bold: Some(edge.bold),
                                    ..TextStyle::default()
                                },
                                &view.document.sprites,
                            ))
                        } else {
                            edge.label.as_ref().map(|label| {
                                self.font.measure_styled(
                                    label,
                                    edge.font_size,
                                    width,
                                    edge.bold,
                                    false,
                                )
                            })
                        }
                    })
                    .flatten(),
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

const COMPONENT_SYMBOL: Size = Size {
    width: 17.0,
    height: 12.0,
};
const SYMBOL_GAP: f64 = 8.0;

fn draw_component_symbol(scene: &mut Scene, node: &ViewNode, bounds: Rect, size: Size) {
    let origin = bounds.origin.offset(Point {
        x: bounds.size.width - LABEL_INSET - size.width,
        y: LABEL_INSET,
    });
    let tab_width = 5.0;
    let tab_height = 2.5;
    let left = tab_width / 2.0;
    for (offset, size) in [
        (
            Point { x: left, y: 0.0 },
            Size {
                width: size.width - left,
                height: size.height,
            },
        ),
        (
            Point { x: 0.0, y: 2.5 },
            Size {
                width: tab_width,
                height: tab_height,
            },
        ),
        (
            Point {
                x: 0.0,
                y: size.height - tab_height - 2.5,
            },
            Size {
                width: tab_width,
                height: tab_height,
            },
        ),
    ] {
        draw_box(
            scene,
            node,
            Rect {
                origin: origin.offset(offset),
                size,
            },
        );
    }
}

const INTERFACE_DIAMETER: f64 = 14.0;

fn draw_interface(scene: &mut Scene, node: &ViewNode, bounds: Rect) {
    let radius = bounds.size.width / 2.0;
    let center = bounds.origin.offset(Point {
        x: radius,
        y: radius,
    });
    let point = |x, y| {
        center.offset(Point {
            x: x * radius,
            y: y * radius,
        })
    };
    let k = 0.5522847498307936; // Unit-circle Bézier control point.
    scene.items.push(Item {
        occurrence: Some(node.id),
        paint: Paint::Path {
            commands: vec![
                PathCommand::Move(point(1.0, 0.0)),
                PathCommand::Cubic(point(1.0, k), point(k, 1.0), point(0.0, 1.0)),
                PathCommand::Cubic(point(-k, 1.0), point(-1.0, k), point(-1.0, 0.0)),
                PathCommand::Cubic(point(-1.0, -k), point(-k, -1.0), point(0.0, -1.0)),
                PathCommand::Cubic(point(k, -1.0), point(1.0, -k), point(1.0, 0.0)),
                PathCommand::Close,
            ],
            fill: Some(node.style.fill),
            stroke: Some(node.style.stroke),
        },
    });
}

fn draw_box(scene: &mut Scene, node: &ViewNode, bounds: Rect) {
    scene.items.push(Item {
        occurrence: Some(node.id),
        paint: if let Some(end) = node.style.fill_end {
            Paint::gradient_box(bounds, node.style.fill, end, node.style.stroke)
        } else {
            Paint::Box {
                bounds,
                fill: node.style.fill,
                stroke: node.style.stroke,
            }
        },
    });
}

fn align_text_lines(text: &mut MeasuredText, alignment: LabelAlignment) {
    for line in &mut text.lines {
        let offset = alignment.offset(text.size.width, line.width);
        if offset == 0.0 {
            continue;
        }
        for command in &mut line.outline {
            match command {
                PathCommand::Move(p) | PathCommand::Line(p) => p.x += offset,
                PathCommand::Quad(p, q) => {
                    p.x += offset;
                    q.x += offset;
                }
                PathCommand::Cubic(p, q, r) => {
                    p.x += offset;
                    q.x += offset;
                    r.x += offset;
                }
                PathCommand::Close => {}
            }
        }
    }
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

fn draw_label(
    scene: &mut Scene,
    node: &ViewNode,
    origin: Point,
    label: &LabelContent,
    label_surface: Color,
) {
    match label {
        LabelContent::Text(text, color) => {
            draw_text(
                scene,
                node.id,
                origin,
                text,
                color.unwrap_or(node.style.text),
            );
        }
        LabelContent::Sprite(pixels) => draw_sprite(scene, node, origin, pixels, label_surface),
        LabelContent::Inline(runs) => {
            for run in runs {
                draw_label(
                    scene,
                    node,
                    origin.offset(run.offset),
                    &run.content,
                    label_surface,
                );
            }
        }
    }
}

fn draw_sprite(
    scene: &mut Scene,
    node: &ViewNode,
    origin: Point,
    sprite: &SpritePixels,
    label_surface: Color,
) {
    // Combine runs at each intensity and composite against the label surface.
    let mut paths = vec![Vec::new(); usize::from(sprite.levels())];
    for (row, pixels) in sprite.rows().enumerate() {
        let mut x = 0;
        for run in pixels.chunk_by(|a, b| a == b) {
            let value = run[0];
            if value != 0 {
                let left = x as f64;
                let top = row as f64;
                let right = left + run.len() as f64;
                paths[usize::from(value)].extend([
                    PathCommand::Move(Point { x: left, y: top }),
                    PathCommand::Line(Point { x: right, y: top }),
                    PathCommand::Line(Point {
                        x: right,
                        y: top + 1.0,
                    }),
                    PathCommand::Line(Point {
                        x: left,
                        y: top + 1.0,
                    }),
                    PathCommand::Close,
                ]);
            }
            x += run.len();
        }
    }
    let Color(r, g, b) = node.style.text;
    let Color(bg_r, bg_g, bg_b) = label_surface;
    let max = u16::from(sprite.levels() - 1);
    let items = paths
        .into_iter()
        .enumerate()
        .filter(|(_, path)| !path.is_empty())
        .map(|(value, commands)| {
            let value = value as u16;
            let mix = |fg, bg| {
                ((u16::from(fg) * value + u16::from(bg) * (max - value) + max / 2) / max) as u8
            };
            Item {
                occurrence: Some(node.id),
                paint: Paint::Path {
                    commands,
                    fill: Some(Color(mix(r, bg_r), mix(g, bg_g), mix(b, bg_b))),
                    stroke: None,
                },
            }
        })
        .collect();
    scene.items.push(Item {
        occurrence: Some(node.id),
        paint: Paint::Group {
            offset: origin,
            clip: None,
            items,
        },
    });
}

fn draw_edge(scene: &mut Scene, edge: &ViewEdge, route: &[Point]) {
    let Some((&start, rest)) = route.split_first() else {
        return;
    };
    let mut commands = vec![PathCommand::Move(start)];
    commands.extend(rest.iter().copied().map(PathCommand::Line));
    if matches!(
        edge.kind,
        RelationKind::Dependency | RelationKind::Bidirectional
    ) {
        arrow(&mut commands, route.iter().rev().copied());
    }
    if edge.kind == RelationKind::Bidirectional {
        arrow(&mut commands, route.iter().copied());
    }
    scene.items.push(Item {
        occurrence: Some(edge.id),
        paint: Paint::styled_path(commands, None, None, Some(edge.stroke), edge.stroke_width),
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

fn draw_port_junctions(scene: &mut Scene, view: &View, placed: &PlacedGraph) {
    let mut stems: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for edge in view.edges.iter().filter(|edge| !edge.hidden) {
        let Some(geometry) = placed.edges.get(&edge.id) else {
            continue;
        };
        if placed.ports.contains_key(&edge.from) {
            stems
                .entry(edge.from)
                .or_default()
                .push((geometry.route.clone(), edge.stroke));
        }
        if placed.ports.contains_key(&edge.to) {
            stems
                .entry(edge.to)
                .or_default()
                .push((geometry.route.iter().rev().copied().collect(), edge.stroke));
        }
    }
    for (id, routes) in stems {
        let port = &placed.ports[&id];
        let clearance = port.bounds.size.width.max(port.bounds.size.height) / 2.0 + JUNCTION_RADIUS;
        let mut drawn = Vec::new();
        for (index, (left, color)) in routes.iter().enumerate() {
            for (right, _) in &routes[..index] {
                if let Some(point) = shared_stem_end(left, right, port.anchor) {
                    if distance(point, port.anchor) > clearance
                        && !drawn
                            .iter()
                            .any(|&old| distance(point, old) <= JUNCTION_EPSILON)
                    {
                        drawn.push(point);
                        let offset = |x, y| point.offset(Point { x, y });
                        let r = JUNCTION_RADIUS;
                        scene.items.push(Item {
                            occurrence: Some(id),
                            paint: Paint::Path {
                                commands: vec![
                                    PathCommand::Move(offset(-r, 0.0)),
                                    PathCommand::Line(offset(0.0, -r)),
                                    PathCommand::Line(offset(r, 0.0)),
                                    PathCommand::Line(offset(0.0, r)),
                                    PathCommand::Close,
                                ],
                                fill: Some(*color),
                                stroke: None,
                            },
                        });
                    }
                }
            }
        }
    }
}

const JUNCTION_RADIUS: f64 = 3.0;
const JUNCTION_EPSILON: f64 = 1e-5;

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Walk the two polylines outward from their shared port. Ignore extra
/// subdivisions of the same straight segment when looking for a split.
fn shared_stem_end(left: &[Point], right: &[Point], anchor: Point) -> Option<Point> {
    let mut left = left.iter().copied().peekable();
    let mut right = right.iter().copied().peekable();
    let mut cursor = anchor;
    loop {
        while left
            .next_if(|&point| distance(point, cursor) <= JUNCTION_EPSILON)
            .is_some()
        {}
        while right
            .next_if(|&point| distance(point, cursor) <= JUNCTION_EPSILON)
            .is_some()
        {}
        let a = *left.peek()?;
        let b = *right.peek()?;
        let a_distance = distance(a, cursor);
        let b_distance = distance(b, cursor);
        let (ax, ay) = ((a.x - cursor.x) / a_distance, (a.y - cursor.y) / a_distance);
        let (bx, by) = ((b.x - cursor.x) / b_distance, (b.y - cursor.y) / b_distance);
        if (ax - bx).hypot(ay - by) > JUNCTION_EPSILON {
            return (distance(cursor, anchor) > JUNCTION_EPSILON).then_some(cursor);
        }
        cursor = if a_distance < b_distance {
            left.next()?
        } else {
            right.next()?
        };
    }
}
