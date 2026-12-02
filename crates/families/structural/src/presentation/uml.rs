//! Compound-graph presentation for the typed UML inventories.

mod families;

use std::collections::{BTreeMap, HashMap, HashSet};

use diagrs_core::{
    rich_text::{Inline, Located, RichBlock, TextStyle},
    Block, ElementStyle, Family, Origin, Styled, UmlNodeKey, UmlPresentation,
};
use diagrs_graphics::{
    Color, Font, Item, LightTheme as Theme, MeasuredText, OccurrenceId as Id, Paint,
    PathCommand as Path, Point, Presenter, Rect, Scene, Size, Strength,
};

use super::{
    group_nodes, symbols, Constraint, MeasuredEdge, MeasuredGraph, MeasuredNode, PlacedGraph,
    Style, ViewNode, LABEL_INSET,
};
use crate::{Direction, ElementKind, LabelAlignment, Symbol};

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Classifier,
    Instance,
    Package,
    Boundary,
    Actor,
    UseCase,
    Deployment,
    Artifact,
    State,
    CompositeState,
    Initial,
    Final,
}

impl Glyph {
    fn symbol(self) -> Option<Symbol> {
        match self {
            Self::Actor => Some(Symbol::Actor),
            Self::UseCase => Some(Symbol::UseCase),
            Self::Deployment => Some(Symbol::Node),
            Self::Artifact => Some(Symbol::Artifact),
            _ => None,
        }
    }

    fn is_terminal(self) -> bool {
        matches!(self, Self::Initial | Self::Final)
    }
}

#[derive(Clone, Copy)]
pub enum Ending {
    None,
    Arrow,
    Triangle,
}

pub struct Label {
    pub text: String,
    pub origin: Origin,
    pub bold: bool,
    pub italic: bool,
    pub divider: bool,
    pub centered: bool,
}

impl Label {
    pub fn new(text: impl Into<String>, origin: &Origin) -> Self {
        Self {
            text: text.into(),
            origin: origin.clone(),
            bold: false,
            italic: false,
            divider: false,
            centered: false,
        }
    }
}

pub struct Node {
    pub parent: Option<Id>,
    pub glyph: Glyph,
    pub bands: Vec<(Id, Label)>,
}

pub struct Edge {
    pub from: Id,
    pub to: Id,
    pub label: String,
    pub ending: Ending,
    pub dashed: bool,
    pub stereotype: Option<&'static str>,
}

pub use families::{ClassObject, GraphObject};

pub struct Diagram<O> {
    nodes: Vec<(Id, Node)>,
    edges: Vec<(Id, Edge)>,
    origins: Vec<Origin>,
    objects: Vec<O>,
    source: UmlPresentation,
    node_fills: HashMap<Id, Styled<[u8; 3]>>,
    node_styles: HashMap<Id, ElementStyle>,
    pub direction: Option<Direction>,
    groups: Vec<Vec<Id>>,
    node_keys: HashMap<Id, UmlNodeKey>,
    relation_keys: HashMap<Id, usize>,
}

impl<O> Default for Diagram<O> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            origins: Vec::new(),
            objects: Vec::new(),
            source: UmlPresentation::default(),
            node_fills: HashMap::new(),
            node_styles: HashMap::new(),
            direction: None,
            groups: Vec::new(),
            node_keys: HashMap::new(),
            relation_keys: HashMap::new(),
        }
    }
}

impl<O> Diagram<O> {
    pub fn origin(&self, id: Id) -> Option<&Origin> {
        self.origins.get(id.0)
    }

    /// The typed model object associated with a view-local scene occurrence.
    pub fn object(&self, id: Id) -> Option<&O> {
        self.objects.get(id.0)
    }

    fn occurrence(&mut self, origin: &Origin, object: O) -> Id {
        let id = Id(self.origins.len());
        self.origins.push(origin.clone());
        self.objects.push(object);
        id
    }

    pub fn node(
        &mut self,
        parent: Option<Id>,
        glyph: Glyph,
        origin: &Origin,
        object: O,
        labels: Vec<(Label, O)>,
    ) -> Id {
        let id = self.occurrence(origin, object);
        let bands = labels
            .into_iter()
            .map(|(label, object)| (self.occurrence(&label.origin, object), label))
            .collect();
        self.nodes.push((
            id,
            Node {
                parent,
                glyph,
                bands,
            },
        ));
        id
    }

    pub fn edge(&mut self, edge: Edge, origin: &Origin, object: O) {
        let id = self.occurrence(origin, object);
        self.edges.push((id, edge));
    }
}

/// A family maps its typed model to compound occurrences before measurement.
pub trait CompoundFamily: Family {
    type Object: 'static;

    fn compound(model: &Self::Model) -> Diagram<Self::Object>;

    fn authored_presentation(block: &Block) -> Option<&UmlPresentation> {
        block.presentation()
    }

    fn node_hidden(_block: &Block, _object: &Self::Object) -> bool {
        false
    }

    fn node_style<'a>(_block: &'a Block, _object: &Self::Object) -> Option<&'a ElementStyle> {
        None
    }

    fn node_fill<'a>(_block: &'a Block, _object: &Self::Object) -> Option<&'a Styled<[u8; 3]>> {
        None
    }
}

pub struct CompoundPresenter<F> {
    font: Font,
    family: std::marker::PhantomData<fn() -> F>,
}

impl<F: CompoundFamily> CompoundPresenter<F> {
    pub fn new(font: Font) -> Self {
        Self {
            font,
            family: std::marker::PhantomData,
        }
    }

    fn text(
        &self,
        view: &Diagram<F::Object>,
        label: &Label,
        size: f64,
        width: f64,
        style: Option<&ElementStyle>,
    ) -> MeasuredText {
        let emphasis = style.and_then(|s| s.font_emphasis.as_ref());
        let font_name = style
            .and_then(|s| s.font_name.as_ref())
            .map(|name| name.value.as_str());
        let bold = label.bold || emphasis.is_some_and(|v| v.value.0);
        let italic = label.italic || emphasis.is_some_and(|v| v.value.1);
        let alignment = style
            .and_then(ElementStyle::line_alignment)
            .unwrap_or_default();
        view.source
            .label(&label.origin, &label.text)
            .map_or_else(
                || {
                    let mut measured = self.font.for_run(font_name, &label.text).measure_styled(
                        &label.text,
                        size,
                        width,
                        bold,
                        italic,
                    );
                    measured.align_lines(alignment);
                    measured
                },
                |rich| {
                    self.font.measure_rich_aligned(
                        rich,
                        size,
                        width,
                        &diagrs_core::rich_text::TextStyle {
                            font: font_name.map(str::to_owned),
                            hyperlink: style.and_then(ElementStyle::hyperlink_paint),
                            bold: Some(bold),
                            italic: Some(italic),
                            ..Default::default()
                        },
                        &[],
                        alignment,
                    )
                },
            )
            .with_foreground_opacity(style.and_then(ElementStyle::text_alpha))
    }

    fn paint_graph(
        &self,
        view: &Diagram<F::Object>,
        measured: &MeasuredGraph,
        placement: &PlacedGraph,
    ) -> Scene {
        let mut scene = Scene {
            size: placement.size,
            ..Scene::default()
        };
        let canvas = view
            .source
            .canvas
            .as_ref()
            .map_or(Theme::CANVAS, |color| color.value.into());
        let mut outlines = HashMap::new();
        for ((id, node), measured) in view.nodes.iter().zip(&measured.nodes) {
            let Some(placed) = placement.nodes.get(id) else {
                continue;
            };
            let bounds = placed.bounds;
            let mut style = view
                .node_styles
                .get(id)
                .or_else(|| view.source.styles.get(&view.origins[id.0]))
                .cloned()
                .unwrap_or_default();
            if let Some(fill) = view.node_fills.get(id) {
                style.fill = Some(fill.clone());
                style.fill_end = None;
                style.fill_opacity = None;
                style.transparent_fill = None;
            }
            let style_node = symbol_node(*id, node, &style);
            let ink = style_node.style.text;
            let name_index = usize::from(node.bands.first().is_some_and(|(band, _)| band == id));
            let header = view.source.class_headers.get(&view.origins[id.0]);
            let stroke_color = style_node.style.stroke;
            let surface_start = scene.items.len();
            match node.glyph {
                Glyph::Package => {
                    if style_node.style.package_shape == Some(diagrs_core::PackageShape::Unpainted)
                    {
                        continue;
                    }
                    let path = symbols::paint_package(
                        &mut scene,
                        &style_node,
                        bounds,
                        Size {
                            height: measured.label_size().height + 5.0,
                            ..measured.label_size()
                        },
                    );
                    outlines.insert(*id, path);
                }
                glyph if glyph.is_terminal() && view.node_styles.contains_key(id) => {
                    paint_terminal(&mut scene, *id, bounds, glyph, &style);
                }
                glyph if glyph.is_terminal() => {
                    if glyph == Glyph::Final {
                        ellipse(&mut scene, *id, bounds, canvas);
                    }
                    let inset = if glyph == Glyph::Final { 4.0 } else { 0.0 };
                    let color = view
                        .node_fills
                        .get(id)
                        .map_or(Theme::INK, |fill| fill.value.into());
                    ellipse(&mut scene, *id, inset_rect(bounds, inset), color);
                }
                glyph => {
                    if let Some(symbol) = glyph.symbol() {
                        let path = symbols::paint(&mut scene, &style_node, symbol, bounds);
                        outlines.insert(*id, path);
                    } else {
                        let radius = style.corner_radius.as_ref().map_or(
                            if matches!(glyph, Glyph::State | Glyph::CompositeState) {
                                10.0
                            } else {
                                0.0
                            },
                            |radius| radius.value,
                        );
                        let corner = if glyph == Glyph::Boundary {
                            style_node.style.diagonal_corner
                        } else {
                            0.0
                        };
                        let frame = if corner > 0.0 {
                            Paint::chamfered_frame(bounds, corner, None, stroke_color)
                        } else {
                            Paint::frame(bounds, radius, None, stroke_color)
                        };
                        let Paint::Path { commands, .. } = frame else {
                            unreachable!("frame path")
                        };
                        if radius > 0.0 || corner > 0.0 {
                            outlines.insert(*id, commands.clone());
                        }
                        let fill_header = header.filter(|header| {
                            let origin = &view.origins[id.0];
                            style
                                .fill
                                .as_ref()
                                .is_none_or(|body| &body.origin != origin)
                                && !style
                                    .transparent_fill
                                    .as_ref()
                                    .is_some_and(|body| &body.origin == origin)
                                && header.fill.as_ref().is_some_and(|fill| {
                                    style
                                        .fill
                                        .as_ref()
                                        .is_none_or(|body| body.value != fill.value)
                                        || style.fill_end != header.fill_end
                                        || style.fill_opacity.as_ref().map(|opacity| opacity.value)
                                            != header
                                                .fill_opacity
                                                .as_ref()
                                                .map(|opacity| opacity.value)
                                })
                        });
                        scene.items.push(
                            Item {
                                occurrence: Some(*id),
                                paint: Paint::patterned_path(
                                    commands.clone(),
                                    style_node.style.surface_fill(),
                                    style_node.style.fill_end,
                                    Some(stroke_color),
                                    style_node.style.stroke_width,
                                    style_node.style.dash,
                                )
                                .with_fill_opacity(style_node.style.fill_opacity),
                            }
                            .with_shadow(style_node.style.shadow),
                        );
                        if let Some(header) = fill_header {
                            let header_height = measured
                                .labels
                                .iter()
                                .take(name_index + 1)
                                .map(|band| band.size.height)
                                .sum::<f64>()
                                + 2.0 * LABEL_INSET;
                            let header_fill = Paint::patterned_path(
                                commands.clone(),
                                header.fill.as_ref().map(|fill| fill.value.into()),
                                header.fill_end,
                                None,
                                1.0,
                                None,
                            )
                            .with_fill_opacity(
                                header.fill_opacity.as_ref().map(|opacity| opacity.value),
                            );
                            push(
                                &mut scene,
                                *id,
                                Paint::Group {
                                    offset: Point::default(),
                                    clip: Some(Rect {
                                        origin: bounds.origin,
                                        size: Size {
                                            height: header_height.min(bounds.size.height),
                                            ..bounds.size
                                        },
                                    }),
                                    items: vec![Item {
                                        occurrence: Some(*id),
                                        paint: header_fill,
                                    }],
                                },
                            );
                            push(
                                &mut scene,
                                *id,
                                Paint::patterned_path(
                                    commands,
                                    None,
                                    None,
                                    Some(stroke_color),
                                    style_node.style.stroke_width,
                                    style_node.style.dash,
                                ),
                            );
                        }
                    }
                }
            }

            if !node.glyph.is_terminal() {
                super::style_outline(&mut scene.items[surface_start..], &style_node.style);
            }

            // The common adapter stacks measured bands at the header origin.
            // Center headings independently from left-aligned member rows.
            let package_offset =
                symbols::package_label_offset(style_node.style.package_shape, measured.size);
            let symbol_offset = node.glyph.symbol().map_or(Point::default(), |symbol| {
                symbols::label_offset(symbol, bounds.size)
            });
            for (((band, label), position), measured) in
                node.bands.iter().zip(&placed.labels).zip(&measured.labels)
            {
                let super::LabelContent::Text(text, _) = &measured.content else {
                    continue;
                };
                let mut position = position.offset(symbol_offset).offset(package_offset);
                let heading = node
                    .bands
                    .get(name_index)
                    .is_some_and(|(heading, _)| band == heading);
                let ink = header
                    .filter(|_| heading)
                    .and_then(|style| style.text.as_ref())
                    .map_or(ink, |v| v.value.into());
                if label.centered
                    || heading
                        && matches!(node.glyph, Glyph::Instance | Glyph::State | Glyph::UseCase)
                {
                    position.x = bounds.origin.x + (bounds.size.width - text.size.width) / 2.0;
                }
                if label.divider || heading && node.glyph == Glyph::CompositeState {
                    let y = position.y
                        + if label.divider {
                            2.0
                        } else {
                            text.size.height + 5.0
                        };
                    push(
                        &mut scene,
                        *band,
                        Paint::patterned_path(
                            vec![
                                Path::Move(Point {
                                    x: bounds.origin.x,
                                    y,
                                }),
                                Path::Line(Point {
                                    x: bounds.origin.x + bounds.size.width,
                                    y,
                                }),
                            ],
                            None,
                            None,
                            (!style_node.style.transparent_stroke).then_some(stroke_color),
                            style_node.style.stroke_width,
                            style_node.style.dash,
                        )
                        .with_stroke_opacity(style_node.style.stroke_opacity),
                    );
                }
                if heading && node.glyph == Glyph::Instance {
                    let y = position.y + text.size.height - 1.0;
                    stroke(
                        &mut scene,
                        *band,
                        ink,
                        vec![
                            Path::Move(Point { x: position.x, y }),
                            Path::Line(Point {
                                x: position.x + text.size.width,
                                y,
                            }),
                        ],
                    );
                }
                if label.divider {
                    position.y += 6.0;
                }
                push(
                    &mut scene,
                    *band,
                    Paint::Text {
                        origin: position,
                        text: text.clone(),
                        fill: ink,
                    },
                );
            }
        }

        let nodes: HashMap<_, _> = view
            .nodes
            .iter()
            .map(|(id, node)| (*id, node.glyph))
            .collect();
        for ((id, edge), measured) in view.edges.iter().zip(&measured.edges) {
            let Some(placed) = placement.edges.get(id) else {
                continue;
            };
            let style = view
                .source
                .connector_styles
                .get(&view.origins[id.0])
                .cloned()
                .unwrap_or_default();
            if style.hidden.as_ref().is_some_and(|hidden| hidden.value) {
                continue;
            }
            let mut route = placed.route.clone();
            route.dedup();
            if route.len() >= 2 {
                let last = route.len() - 1;
                for (endpoint, tip, next) in [(edge.from, 0, 1), (edge.to, last, last - 1)] {
                    let (Some(glyph), Some(geometry)) =
                        (nodes.get(&endpoint), placement.nodes.get(&endpoint))
                    else {
                        continue;
                    };
                    if let Some(outline) = outlines.get(&endpoint) {
                        route[tip] = if let Some(symbol) = glyph.symbol() {
                            symbols::attachment(
                                symbol,
                                geometry.bounds,
                                outline,
                                route[tip],
                                route[next],
                            )
                        } else {
                            symbols::outline_intersection(outline, route[tip], route[next])
                                .unwrap_or(route[tip])
                        };
                    } else if glyph.is_terminal() {
                        let center = geometry.bounds.origin.offset(Point {
                            x: geometry.bounds.size.width / 2.0,
                            y: geometry.bounds.size.height / 2.0,
                        });
                        let radius = geometry.bounds.size.width / 2.0;
                        let delta = Point {
                            x: route[tip].x - center.x,
                            y: route[tip].y - center.y,
                        };
                        let distance = delta.x.hypot(delta.y);
                        if distance > 0.0 {
                            route[tip] = center.offset(Point {
                                x: delta.x * radius / distance,
                                y: delta.y * radius / distance,
                            });
                        }
                    }
                }
                paint_edge(&mut scene, *id, route, edge, &style, canvas);
            }
            if let (Some(origin), Some(text)) = (placed.label, &measured.label) {
                if let Some(fill) = &style.fill {
                    Theme::label_backing(&mut scene, *id, origin, text, fill.value.into());
                }
                push(
                    &mut scene,
                    *id,
                    Paint::Text {
                        origin,
                        text: text.clone(),
                        fill: style
                            .text
                            .as_ref()
                            .map_or(Theme::INK, |text| text.value.into()),
                    },
                );
            }
        }
        Theme::styled_canvas(&mut scene, canvas, &view.source.canvas_decoration);
        scene
    }
}

impl<F: CompoundFamily> Presenter for CompoundPresenter<F> {
    type Family = F;
    type View = Diagram<F::Object>;
    type Measured = MeasuredGraph;
    type Placement = PlacedGraph;

    fn view(&self, model: &F::Model) -> Diagram<F::Object> {
        F::compound(model)
    }

    fn view_with_source(&self, model: &F::Model, block: &Block) -> Diagram<F::Object> {
        let mut view = self.view(model);
        view.node_fills = view
            .nodes
            .iter()
            .filter_map(|(id, _)| Some((*id, F::node_fill(block, view.object(*id)?)?.clone())))
            .collect();
        view.node_styles = view
            .nodes
            .iter()
            .filter_map(|(id, _)| Some((*id, F::node_style(block, view.object(*id)?)?.clone())))
            .collect();
        if let Some(source) = F::authored_presentation(block) {
            view.source = source.clone();
            let mut hidden = HashSet::new();
            let mut ids = HashMap::new();
            view.nodes.retain(|(id, node)| {
                let key = view.node_keys.get(id);
                if key.is_some_and(|key| source.hidden.contains(key))
                    || F::node_hidden(block, &view.objects[id.0])
                    || node.parent.is_some_and(|parent| hidden.contains(&parent))
                {
                    hidden.insert(*id);
                    false
                } else {
                    if let Some(&key) = key {
                        ids.insert(key, *id);
                    }
                    true
                }
            });
            view.edges
                .retain(|(_, edge)| !hidden.contains(&edge.from) && !hidden.contains(&edge.to));
            view.groups = source
                .groups
                .iter()
                .map(|group| {
                    group
                        .members
                        .iter()
                        .filter_map(|key| ids.get(key).copied())
                        .collect()
                })
                .collect();
            for (id, node) in &mut view.nodes {
                let origin = &view.origins[id.0];
                let roles = view
                    .node_keys
                    .get(id)
                    .and_then(|key| source.node_stereotypes.get(key))
                    .or_else(|| source.stereotypes.get(origin));
                if let Some(roles) = roles.filter(|roles| !roles.is_empty()) {
                    let text = roles
                        .iter()
                        .map(|role| format!("«{role}»"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    node.bands.insert(0, (*id, Label::new(text, origin)));
                }
            }
        }
        view
    }

    fn measure(&self, view: &Diagram<F::Object>) -> MeasuredGraph {
        self.measure_with_widths(view, &BTreeMap::new())
    }

    fn measure_with_widths(
        &self,
        view: &Diagram<F::Object>,
        widths: &BTreeMap<Id, f64>,
    ) -> MeasuredGraph {
        let mut nodes: Vec<_> = view
            .nodes
            .iter()
            .map(|(id, node)| {
                let origin = &view.origins[id.0];
                let style = view.source.styles.get(origin);
                let width = widths.get(id).copied();
                let header = view.source.class_headers.get(origin);
                let name_index =
                    usize::from(node.bands.first().is_some_and(|(band, _)| band == id));
                let labels: Vec<_> = node
                    .bands
                    .iter()
                    .enumerate()
                    .map(|(index, (_, label))| {
                        let role = header.filter(|_| index == name_index).or(style);
                        let font_size = role
                            .and_then(|style| style.font_size.as_ref())
                            .map_or(Theme::LABEL_SIZE, |size| size.value);
                        let width = width
                            .or_else(|| {
                                role.and_then(|style| style.wrap_width.as_ref())
                                    .map(|value| value.value)
                            })
                            .unwrap_or(360.0);
                        let mut band: super::MeasuredLabel =
                            self.text(view, label, font_size, width, role).into();
                        if label.divider {
                            band.size.height += 6.0;
                        }
                        band
                    })
                    .collect();
                let mut size = Size {
                    width: labels
                        .iter()
                        .map(|label| label.size.width)
                        .fold(20.0, f64::max)
                        + 2.0 * LABEL_INSET,
                    height: labels.iter().map(|label| label.size.height).sum::<f64>()
                        + 2.0 * LABEL_INSET,
                };
                let external_glyph = (node.glyph == Glyph::Actor).then_some(Size {
                    width: 30.0,
                    height: 45.0,
                });
                if let Some(symbol) = node.glyph.symbol() {
                    symbols::padding(symbol, &mut size);
                }
                if let Some(minimum) = style
                    .and_then(|style| style.minimum_width.as_ref())
                    .filter(|_| !matches!(node.glyph, Glyph::State | Glyph::Actor))
                {
                    size.width = size.width.max(minimum.value);
                }
                if node.glyph == Glyph::Package {
                    size.width += 16.0;
                    symbols::package_padding(
                        style
                            .and_then(|s| s.package_shape.as_ref())
                            .map(|s| s.value),
                        &mut size,
                    );
                }
                if node.glyph.is_terminal() {
                    size = Size {
                        width: 20.0,
                        height: 20.0,
                    };
                }
                MeasuredNode {
                    id: *id,
                    parent: node.parent,
                    size,
                    labels,
                    label_alignment: if node.glyph == Glyph::Actor {
                        LabelAlignment::Center
                    } else {
                        LabelAlignment::Left
                    },
                    component_symbol: None,
                    interface_diameter: None,
                    external_glyph,
                }
            })
            .collect();
        group_nodes(&mut nodes, view.origins.len(), &view.groups);
        let edges = view
            .edges
            .iter()
            .map(|(id, edge)| {
                let origin = &view.origins[id.0];
                let style = view.source.connector_styles.get(origin);
                let hidden = style
                    .and_then(|s| s.hidden.as_ref())
                    .is_some_and(|v| v.value);
                MeasuredEdge {
                    id: *id,
                    from: edge.from,
                    to: edge.to,
                    hidden,
                    no_rank: style
                        .and_then(|style| style.no_rank.as_ref())
                        .is_some_and(|v| v.value),
                    direction: view
                        .relation_keys
                        .get(id)
                        .and_then(|key| view.source.relation_directions.get(key))
                        .map(|&value| Constraint {
                            value,
                            strength: Strength::Preference,
                            scope: None,
                            origin: origin.clone(),
                        }),
                    label: (!hidden && (!edge.label.is_empty() || edge.stereotype.is_some())).then(
                        || {
                            let origin = &view.origins[id.0];
                            let size = style
                                .and_then(|style| style.font_size.as_ref())
                                .map_or(Theme::EDGE_SIZE, |style| style.value);
                            let width = widths.get(id).copied().unwrap_or_else(|| {
                                style
                                    .and_then(|s| s.wrap_width.as_ref())
                                    .map_or(260.0, |v| v.value)
                            });
                            if let Some(stereotype) = edge.stereotype {
                                if let Some(rich) = view.source.label(origin, &edge.label) {
                                    let mut document = rich.clone();
                                    document.blocks.insert(
                                        0,
                                        Located::generated(RichBlock::Paragraph(vec![
                                            Located::generated(Inline::Text(stereotype.to_owned())),
                                        ])),
                                    );
                                    return self
                                        .font
                                        .measure_rich(
                                            &document,
                                            size,
                                            width,
                                            &TextStyle {
                                                hyperlink: style
                                                    .and_then(ElementStyle::hyperlink_paint),
                                                ..TextStyle::default()
                                            },
                                            &[],
                                        )
                                        .with_foreground_opacity(
                                            style.and_then(ElementStyle::text_alpha),
                                        );
                                }
                                let raw = if edge.label.is_empty() {
                                    stereotype.to_owned()
                                } else {
                                    format!("{stereotype}\n{}", edge.label)
                                };
                                self.font
                                    .measure(&raw, size, width)
                                    .with_foreground_opacity(
                                        style.and_then(ElementStyle::text_alpha),
                                    )
                            } else {
                                self.text(
                                    view,
                                    &Label::new(&edge.label, origin),
                                    size,
                                    width,
                                    style,
                                )
                            }
                        },
                    ),
                }
            })
            .collect();
        let axis = view.source.sideways.map(|sideways| {
            if sideways {
                Direction::Right
            } else {
                Direction::Down
            }
        });
        MeasuredGraph {
            nodes,
            edges,
            orientation: axis.zip(view.source.orientation_origin.as_ref()).map(
                |(value, origin)| Constraint {
                    value,
                    strength: Strength::Preference,
                    scope: None,
                    origin: origin.clone(),
                },
            ),
            default_direction: axis.or(view.source.default_direction).or(view.direction),
            ..MeasuredGraph::default()
        }
    }

    fn paint(&self, view: &Diagram<F::Object>, placement: &PlacedGraph) -> Scene {
        self.paint_graph(view, &self.measure(view), placement)
    }

    fn paint_with_measurements(
        &self,
        view: &Diagram<F::Object>,
        measured: &MeasuredGraph,
        placement: &PlacedGraph,
    ) -> Scene {
        self.paint_graph(view, measured, placement)
    }
}

fn symbol_node(id: Id, node: &Node, authored: &ElementStyle) -> ViewNode {
    ViewNode {
        id,
        parent: node.parent,
        kind: node
            .glyph
            .symbol()
            .map_or(ElementKind::Rectangle, ElementKind::Symbol),
        side: None,
        labels: Vec::new(),
        label_bands: None,
        package_tab: None,
        rich_label: None,
        stereotype: None,
        stereotype_opacity: None,
        label_alignment: LabelAlignment::Left,
        style: Style {
            fill: authored.fill.as_ref().map_or_else(
                || match node.glyph {
                    Glyph::Package | Glyph::Deployment => Theme::GROUP,
                    Glyph::Boundary => Theme::CANVAS,
                    _ => Theme::ELEMENT,
                },
                |fill| fill.value.into(),
            ),
            fill_end: authored.fill_end,
            fill_opacity: authored.fill_opacity.as_ref().map(|opacity| opacity.value),
            transparent_fill: authored
                .transparent_fill
                .as_ref()
                .is_some_and(|fill| fill.value)
                || (authored.fill.is_none() && authored.package_shape.is_some()),
            transparent_stroke: authored.has_transparent_stroke(),
            stroke_opacity: authored.stroke_alpha(),
            stroke: authored
                .stroke
                .as_ref()
                .map_or(Theme::LINE, |stroke| stroke.value.into()),
            text: authored
                .text
                .as_ref()
                .map_or(Theme::INK, |text| text.value.into()),
            text_opacity: authored.text_alpha(),
            font_size: authored
                .font_size
                .as_ref()
                .map_or(Theme::LABEL_SIZE, |font| font.value),
            font_name: None,
            hyperlink: None,
            wrap_width: 320.0,
            minimum_width: 0.0,
            stroke_width: authored.stroke_width.as_ref().map_or(1.0, |v| v.value),
            dash: authored.dash.as_ref().and_then(|v| v.value),
            corner_radius: authored.corner_radius.as_ref().map(|v| v.value),
            diagonal_corner: authored.diagonal_corner.as_ref().map_or(0.0, |v| v.value),
            shadow: authored.shadow.as_ref().map_or(0.0, |v| v.value),
            font_emphasis: (false, false),
            package_shape: authored.package_shape.as_ref().map(|v| v.value),
        },
    }
}

fn inset_rect(bounds: Rect, inset: f64) -> Rect {
    Rect {
        origin: bounds.origin.offset(Point { x: inset, y: inset }),
        size: Size {
            width: bounds.size.width - 2.0 * inset,
            height: bounds.size.height - 2.0 * inset,
        },
    }
}

fn paint_terminal(scene: &mut Scene, id: Id, bounds: Rect, glyph: Glyph, style: &ElementStyle) {
    let fill = (!style.transparent_fill.as_ref().is_some_and(|v| v.value))
        .then(|| style.fill.as_ref().map_or(Theme::INK, |v| v.value.into()));
    let stroke = (!style.has_transparent_stroke())
        .then(|| style.stroke.as_ref().map_or(Theme::INK, |v| v.value.into()));
    let width = style.stroke_width.as_ref().map_or(1.0, |v| v.value);
    let dash = style.dash.as_ref().and_then(|v| v.value);
    let shadow = style.shadow.as_ref().map_or(0.0, |v| v.value);
    let final_state = glyph == Glyph::Final;
    let outer = Paint::patterned_path(
        symbols::ellipse(bounds),
        if final_state { None } else { fill },
        if final_state { None } else { style.fill_end },
        stroke,
        width,
        dash,
    )
    .with_stroke_opacity(style.stroke_alpha())
    .with_fill_opacity(style.fill_opacity.as_ref().map(|opacity| opacity.value));
    scene.items.push(
        Item {
            occurrence: Some(id),
            paint: outer,
        }
        .with_shadow(shadow),
    );
    if final_state {
        push(
            scene,
            id,
            Paint::patterned_path(
                symbols::ellipse(inset_rect(bounds, 4.0)),
                fill,
                style.fill_end,
                stroke,
                1.0,
                None,
            )
            .with_stroke_opacity(style.stroke_alpha())
            .with_fill_opacity(style.fill_opacity.as_ref().map(|opacity| opacity.value)),
        );
    }
}

fn ellipse(scene: &mut Scene, id: Id, bounds: Rect, fill: Color) {
    // A circular frame uses the same path and stroke in both exporters.
    push(
        scene,
        id,
        Paint::frame(bounds, bounds.size.width / 2.0, Some(fill), Theme::INK),
    );
}

fn push(scene: &mut Scene, id: Id, paint: Paint) {
    scene.items.push(Item {
        occurrence: Some(id),
        paint,
    });
}

fn stroke(scene: &mut Scene, id: Id, color: Color, commands: Vec<Path>) {
    push(
        scene,
        id,
        Paint::Path {
            commands,
            fill: None,
            stroke: Some(color),
        },
    );
}

fn paint_edge(
    scene: &mut Scene,
    id: Id,
    mut route: Vec<Point>,
    edge: &Edge,
    style: &ElementStyle,
    canvas: Color,
) {
    let ending = edge.ending;
    let color = style
        .stroke
        .as_ref()
        .map_or(Theme::LINE, |stroke| stroke.value.into());
    let width = style
        .stroke_width
        .as_ref()
        .map_or(1.0, |stroke| stroke.value);
    let head_color = style
        .head_color
        .as_ref()
        .map_or(color, |value| value.value.into());
    let last = route.len() - 1;
    let tip = route[last];
    let adjacent = route[last - 1];
    let dx = adjacent.x - tip.x;
    let dy = adjacent.y - tip.y;
    let length = dx.hypot(dy);
    let paint_head = !style.has_transparent_head()
        && (!style.has_transparent_stroke() || style.head_color.is_some());
    if length > 0.0 && paint_head && !matches!(ending, Ending::None) {
        let depth = match ending {
            Ending::Triangle => 12.0_f64,
            _ => 8.0,
        }
        .min(length);
        let back = tip.offset(Point {
            x: dx / length * depth,
            y: dy / length * depth,
        });
        let side = Point {
            x: -dy / length * 4.0,
            y: dx / length * 4.0,
        };
        let mut head = vec![
            Path::Move(back.offset(side)),
            Path::Line(tip),
            Path::Line(back.offset(Point {
                x: -side.x,
                y: -side.y,
            })),
        ];
        if matches!(ending, Ending::Triangle) {
            route[last] = back;
            head.push(Path::Close);
            push(
                scene,
                id,
                Paint::styled_path(head, Some(canvas), None, Some(head_color), width)
                    .with_stroke_opacity(style.head_alpha()),
            );
        } else {
            push(
                scene,
                id,
                Paint::styled_path(head, None, None, Some(head_color), width)
                    .with_stroke_opacity(style.head_alpha()),
            );
        }
    }
    let dash = style.dash.as_ref().map_or_else(
        || {
            edge.dashed
                .then_some(diagrs_core::DashPattern { ink: 4.5, gap: 3.5 })
        },
        |dash| dash.value,
    );
    let commands: Vec<_> = std::iter::once(Path::Move(route[0]))
        .chain(route[1..].iter().copied().map(Path::Line))
        .collect();
    let parallel = style
        .parallel_colors
        .as_ref()
        .map(|colors| (commands.clone(), &colors.value));
    if !style.has_transparent_stroke() {
        push(
            scene,
            id,
            Paint::patterned_path(commands, None, None, Some(color), width, dash)
                .with_stroke_opacity(style.stroke_alpha()),
        );
    }
    if let Some((commands, colors)) = parallel {
        let opacities = style
            .parallel_opacities
            .as_ref()
            .map_or(&[][..], |v| v.value.as_slice());
        super::paint_parallel_shafts(scene, id, &commands, colors, opacities, width, dash);
    }
}
