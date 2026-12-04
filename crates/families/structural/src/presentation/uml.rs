//! Compound-graph presentation for the typed UML inventories.

mod endpoint_labels;
mod families;

use std::collections::{BTreeMap, HashMap, HashSet};

use diagrs_core::{
    rich_text::{Decoration, Inline, Located, RichBlock, RichDocument, TextStyle},
    Block, ElementStyle, Family, Origin, Styled, UmlNodeKey, UmlPresentation,
};
use diagrs_graphics::{
    annotate_with_note_anchors, AnnotationLabel, Color, Font, Item, LightTheme as Theme,
    MeasuredText, NoteTarget, OccurrenceId as Id, Paint, PathCommand as Path, Point, Presenter,
    Rect, Scene, Size, Strength,
};

use super::{
    group_nodes, symbols, Constraint, DiamondLabelClearance, MeasuredEdge, MeasuredGraph,
    MeasuredNode, MeasuredNoteLane, MeasuredNoteRow, MeasuredRowAnchor, PlacedGraph, Side, Style,
    ViewNode, LABEL_INSET,
};
use crate::{
    uml::{
        class::{Cardinality, Class, Spot},
        object::Object,
    },
    Direction, ElementKind, LabelAlignment, Symbol,
};

const SPOT_SIZE: f64 = 22.0;
const SPOT_GAP: f64 = 6.0;
const FIELD_INSET: f64 = 12.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Classifier,
    Component,
    Instance,
    Package,
    Boundary,
    Actor,
    UseCase,
    Deployment,
    Artifact,
    Symbol(Symbol),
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
            Self::Symbol(symbol) => Some(symbol),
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
    Diamond { filled: bool },
    Cardinality(Cardinality),
}

struct EdgeEnds {
    start: Ending,
    multiplicities: [Option<String>; 2],
}

pub struct Label {
    pub text: String,
    pub origin: Origin,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub entity_field_required: Option<bool>,
    member_icon: Option<(crate::uml::class::Visibility, bool)>,
    member_icon_gutter: bool,
    member: Option<crate::uml::class::MemberId>,
    natural_width: bool,
    pub divider: bool,
    pub section_rule: Option<crate::uml::class::SectionRule>,
    pub centered: bool,
}

impl Label {
    pub fn new(text: impl Into<String>, origin: &Origin) -> Self {
        Self {
            text: text.into(),
            origin: origin.clone(),
            bold: false,
            italic: false,
            underline: false,
            entity_field_required: None,
            member_icon: None,
            member_icon_gutter: false,
            member: None,
            natural_width: false,
            divider: false,
            section_rule: None,
            centered: false,
        }
    }
}

pub struct Node {
    pub parent: Option<Id>,
    pub glyph: Glyph,
    pub bands: Vec<(Id, Label)>,
    spot: Option<Spot>,
    class_header: bool,
    member_icon_size: f64,
}

impl Node {
    fn member_gutter(&self, label: &Label) -> f64 {
        let entity = if label.entity_field_required.is_some() {
            FIELD_INSET
        } else {
            0.0
        };
        let visibility = if label.member_icon_gutter && !label.centered && !label.text.is_empty() {
            self.member_icon_size + 4.0
        } else {
            0.0
        };
        entity.max(visibility)
    }

    fn spot_inset(&self, index: usize, name_index: usize) -> f64 {
        if self.spot.is_some() && (index == name_index || self.class_header && index < name_index) {
            SPOT_SIZE + SPOT_GAP
        } else {
            0.0
        }
    }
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
    edge_ends: HashMap<Id, EdgeEnds>,
    edge_rows: HashMap<Id, [Option<Id>; 2]>,
    origins: Vec<Origin>,
    objects: Vec<O>,
    source: UmlPresentation,
    node_fills: HashMap<Id, Styled<[u8; 3]>>,
    node_styles: HashMap<Id, ElementStyle>,
    pub direction: Option<Direction>,
    orientation: Option<Constraint<Direction>>,
    edge_directions: HashMap<Id, Direction>,
    groups: Vec<Vec<Id>>,
    node_keys: HashMap<Id, UmlNodeKey>,
    relation_keys: HashMap<Id, usize>,
}

impl<O> Default for Diagram<O> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            edge_ends: HashMap::new(),
            edge_rows: HashMap::new(),
            origins: Vec::new(),
            objects: Vec::new(),
            source: UmlPresentation::default(),
            node_fills: HashMap::new(),
            node_styles: HashMap::new(),
            direction: None,
            orientation: None,
            edge_directions: HashMap::new(),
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
                spot: None,
                class_header: false,
                member_icon_size: 0.0,
            },
        ));
        id
    }

    pub fn set_node_key(&mut self, occurrence: Id, key: UmlNodeKey) {
        self.node_keys.insert(occurrence, key);
    }

    pub fn set_relation_key(&mut self, occurrence: Id, key: usize) {
        self.relation_keys.insert(occurrence, key);
    }

    pub fn set_orientation_preference(&mut self, value: Direction, origin: &Origin) {
        self.orientation = Some(Constraint {
            value,
            strength: Strength::Preference,
            scope: None,
            origin: origin.clone(),
        });
    }

    pub fn set_edge_direction(&mut self, occurrence: Id, direction: Direction) {
        self.edge_directions.insert(occurrence, direction);
    }

    pub fn edge(&mut self, edge: Edge, origin: &Origin, object: O) -> Id {
        let id = self.occurrence(origin, object);
        self.edges.push((id, edge));
        id
    }
}

/// A family maps its typed model to compound occurrences before measurement.
pub trait CompoundFamily: Family {
    type Object: 'static;
    const CLEAR_EDGE_LABELS: bool = false;

    fn compound(model: &Self::Model) -> Diagram<Self::Object>;

    fn compound_with_source(model: &Self::Model, _block: &Block) -> Diagram<Self::Object> {
        Self::compound(model)
    }

    fn authored_presentation(block: &Block) -> Option<&UmlPresentation> {
        block.presentation()
    }

    fn member_key(_object: &Self::Object) -> Option<UmlNodeKey> {
        None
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

fn is_table(document: Option<&RichDocument>) -> bool {
    document.is_some_and(|document| {
        matches!(
            document.blocks.as_slice(),
            [Located {
                value: RichBlock::Table(_),
                ..
            }]
        )
    })
}

impl<F: CompoundFamily> CompoundPresenter<F> {
    pub fn new(font: Font) -> Self {
        Self {
            font,
            family: std::marker::PhantomData,
        }
    }

    fn paint_spot(&self, scene: &mut Scene, id: Id, spot: &Spot, x: f64, y: f64) {
        ellipse(
            scene,
            id,
            Rect {
                origin: Point { x, y },
                size: Size {
                    width: SPOT_SIZE,
                    height: SPOT_SIZE,
                },
            },
            spot.color.into(),
        );
        let text = self
            .font
            .measure_styled(&spot.letter.to_string(), 13.0, SPOT_SIZE, true, false);
        push(
            scene,
            id,
            Paint::Text {
                origin: Point {
                    x: x + (SPOT_SIZE - text.size.width) / 2.0,
                    y: y + (SPOT_SIZE - text.size.height) / 2.0,
                },
                text,
                fill: Theme::INK,
            },
        );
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
        let rich = label
            .member
            .and_then(|member| view.source.member_label(member.index()))
            .or_else(|| view.source.label(&label.origin, &label.text));
        let measured = if rich.is_some() || label.underline {
            let plain;
            let document = if let Some(rich) = rich {
                rich
            } else {
                plain = RichDocument {
                    blocks: vec![Located::generated(RichBlock::Paragraph(vec![
                        Located::generated(Inline::Text(label.text.clone())),
                    ]))],
                };
                &plain
            };
            self.font.measure_rich_aligned(
                document,
                size,
                width,
                &TextStyle {
                    font: font_name.map(str::to_owned),
                    hyperlink: style.and_then(ElementStyle::hyperlink_paint),
                    bold: Some(bold),
                    italic: Some(italic),
                    underline: label.underline.then_some(Decoration::Ink),
                    ..Default::default()
                },
                &[],
                alignment,
            )
        } else {
            let mut plain = self.font.for_run(font_name, &label.text).measure_styled(
                &label.text,
                size,
                width,
                bold,
                italic,
            );
            plain.align_lines(alignment);
            plain
        };
        measured.with_foreground_opacity(style.and_then(ElementStyle::text_alpha))
    }

    fn paint_graph(
        &self,
        view: &Diagram<F::Object>,
        measured_graph: &MeasuredGraph,
        placement: &PlacedGraph,
    ) -> Scene {
        let paint_placement = placement.for_paint();
        let placement = paint_placement.as_ref();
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
        let mut member_targets = HashMap::new();
        let mut relation_labels = HashMap::new();
        let mut endpoint_label_bounds: Option<Rect> = None;
        for ((id, node), measured) in view.nodes.iter().zip(&measured_graph.nodes) {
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

            if node.glyph == Glyph::Component {
                super::draw_component_symbol(
                    &mut scene,
                    &style_node,
                    bounds,
                    super::COMPONENT_SYMBOL,
                );
            }

            // The common adapter stacks measured bands at the header origin.
            // Center headings independently from left-aligned member rows.
            let package_offset =
                symbols::package_label_offset(style_node.style.package_shape, measured.size);
            let symbol_offset = node.glyph.symbol().map_or(Point::default(), |symbol| {
                symbols::label_offset(symbol, bounds.size)
            });
            let header_width = measured
                .labels
                .iter()
                .take(name_index + 1)
                .map(|band| band.size.width)
                .fold(0.0, f64::max);
            for (index, (((band, label), position), row)) in node
                .bands
                .iter()
                .zip(&placed.labels)
                .zip(&measured.labels)
                .enumerate()
            {
                let super::LabelContent::Text(text, _) = &row.content else {
                    continue;
                };
                let mut position = position.offset(symbol_offset).offset(package_offset);
                let heading = node
                    .bands
                    .get(name_index)
                    .is_some_and(|(heading, _)| band == heading);
                let stereotype = node.class_header && index < name_index;
                let heading_style = header.filter(|_| heading);
                let role = heading_style.or(view.source.styles.get(&view.origins[id.0]));
                let text_color = if stereotype {
                    role.and_then(|style| style.stereotype_text.as_ref())
                } else {
                    heading_style.and_then(|style| style.text.as_ref())
                };
                let ink = text_color.map_or(ink, |v| v.value.into());
                if node.class_header && index <= name_index {
                    use diagrs_core::rich_text::TextAlign;
                    let alignment = role
                        .and_then(ElementStyle::line_alignment)
                        .unwrap_or(TextAlign::Center);
                    let inset = node.spot_inset(index, name_index);
                    let available = bounds.size.width - 2.0 * LABEL_INSET;
                    let x = position.x + alignment.offset(available, header_width);
                    if let Some(spot) = node.spot.as_ref().filter(|_| heading) {
                        let top = placed.labels[0].y + symbol_offset.y + package_offset.y;
                        let height = position.y + row.size.height - top;
                        self.paint_spot(&mut scene, *id, spot, x, top + (height - SPOT_SIZE) / 2.0);
                    }
                    position.x =
                        x + inset + alignment.offset(header_width - inset, text.size.width);
                    position.y += (row.size.height - text.size.height) / 2.0;
                } else if label.centered
                    || heading
                        && matches!(node.glyph, Glyph::Instance | Glyph::State | Glyph::UseCase)
                {
                    position.x = bounds.origin.x + (bounds.size.width - text.size.width) / 2.0;
                }
                if let Some(spot) = node.spot.as_ref().filter(|_| heading && !node.class_header) {
                    let x = position.x - (SPOT_SIZE + SPOT_GAP) / 2.0;
                    let y = position.y + (row.size.height - SPOT_SIZE) / 2.0;
                    self.paint_spot(&mut scene, *id, spot, x, y);
                    position.x += (SPOT_SIZE + SPOT_GAP) / 2.0;
                    position.y += (row.size.height - text.size.height) / 2.0;
                }
                if let Some(rule) = label.section_rule {
                    paint_section_rule(
                        &mut scene,
                        *band,
                        bounds,
                        position,
                        (!label.text.is_empty()).then_some(text.size),
                        &style_node.style,
                        rule,
                    );
                    if !label.text.is_empty() {
                        position.y += 3.0;
                    }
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
                if node.class_header && index > name_index && !label.centered {
                    let gutter = node.member_gutter(label);
                    if let Some(alignment) = role.and_then(ElementStyle::line_alignment) {
                        position.x += alignment.offset(
                            bounds.size.width - 2.0 * LABEL_INSET,
                            text.size.width + gutter,
                        );
                    }
                    let height = row.size.height - if label.divider { 6.0 } else { 0.0 };
                    position.y += (height - text.size.height) / 2.0;
                    if let Some((visibility, method)) = label.member_icon {
                        visibility_icon(
                            &mut scene,
                            *band,
                            position.offset(Point {
                                x: node.member_icon_size / 2.0,
                                y: text.size.height / 2.0,
                            }),
                            node.member_icon_size,
                            visibility,
                            method,
                        );
                    }
                    if label.entity_field_required.is_none() {
                        position.x += gutter;
                    }
                }
                if let Some(required) = label.entity_field_required {
                    if required {
                        let dot = Rect {
                            origin: position.offset(Point {
                                x: 0.0,
                                y: (text.size.height - 6.0) / 2.0,
                            }),
                            size: Size {
                                width: 6.0,
                                height: 6.0,
                            },
                        };
                        push(
                            &mut scene,
                            *band,
                            Paint::styled_path(symbols::ellipse(dot), Some(ink), None, None, 1.0),
                        );
                    }
                    position.x += node.member_gutter(label);
                }
                if label.text.is_empty() {
                    continue;
                }
                if !measured_graph.annotations.is_empty() {
                    if let Some(key) = view.object(*band).and_then(F::member_key) {
                        member_targets.insert(
                            key,
                            NoteTarget {
                                occurrence: *band,
                                bounds: Rect {
                                    origin: Point {
                                        x: bounds.origin.x,
                                        y: position.y,
                                    },
                                    size: Size {
                                        width: bounds.size.width,
                                        height: text.size.height,
                                    },
                                },
                            },
                        );
                    }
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
        let measured_nodes: HashMap<_, _> = measured_graph
            .nodes
            .iter()
            .map(|node| (node.id, node))
            .collect();
        let avoid_note_shafts = matches!(F::KEY, Class::KEY | Object::KEY)
            && view.source.document.annotations.iter().any(|annotation| {
                annotation.kind == diagrs_core::AnnotationKind::Note
                    && !annotation.targets.is_empty()
            });
        let mut note_shafts = Vec::new();
        let mut note_endpoint_labels = Vec::new();
        for ((id, edge), measured) in view.edges.iter().zip(&measured_graph.edges) {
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
            let curves = placement.edge_curves.get(id).map_or(&[][..], Vec::as_slice);
            let mut route = placed.route.clone();
            route.dedup();
            if route.len() >= 2 {
                let last = route.len() - 1;
                for (end, endpoint, tip, next) in
                    [(0, edge.from, 0, 1), (1, edge.to, last, last - 1)]
                {
                    let adjacent = super::curve_neighbor(curves, end).unwrap_or(route[next]);
                    let (Some(glyph), Some(geometry)) =
                        (nodes.get(&endpoint), placement.nodes.get(&endpoint))
                    else {
                        continue;
                    };
                    if !curves.is_empty()
                        && measured_nodes[&endpoint].keeps_actor_anchor(geometry, route[tip])
                    {
                        continue;
                    }
                    if let Some(outline) = outlines.get(&endpoint) {
                        route[tip] = if let Some(symbol) = glyph.symbol() {
                            symbols::attachment(
                                symbol,
                                geometry.bounds,
                                outline,
                                route[tip],
                                adjacent,
                            )
                        } else {
                            symbols::outline_intersection(outline, route[tip], adjacent)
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
                let details = view.edge_ends.get(id);
                if let Some(labels) = measured_graph.endpoint_labels.get(id) {
                    let positions = placement.endpoint_labels.get(id);
                    for (end, tip, next) in [(0, 0, 1), (1, last, last - 1)] {
                        let Some(text) = &labels[end] else { continue };
                        let ending = if end == 0 {
                            details.map_or(Ending::None, |details| details.start)
                        } else {
                            edge.ending
                        };
                        let origin = positions.and_then(|positions| positions[end]).or_else(|| {
                            let adjacent =
                                super::curve_neighbor(curves, end).unwrap_or(route[next]);
                            fallback_endpoint_label(text.size, [route[tip], adjacent], ending)
                        });
                        let Some(origin) = origin else { continue };
                        let bounds = Rect {
                            origin,
                            size: text.size,
                        };
                        if avoid_note_shafts {
                            note_endpoint_labels.push(bounds);
                        }
                        endpoint_label_bounds =
                            Some(endpoint_label_bounds.map_or(bounds, |previous| {
                                let origin = Point {
                                    x: bounds.origin.x.min(previous.origin.x),
                                    y: bounds.origin.y.min(previous.origin.y),
                                };
                                Rect {
                                    origin,
                                    size: Size {
                                        width: (bounds.origin.x + bounds.size.width)
                                            .max(previous.origin.x + previous.size.width)
                                            - origin.x,
                                        height: (bounds.origin.y + bounds.size.height)
                                            .max(previous.origin.y + previous.size.height)
                                            - origin.y,
                                    },
                                }
                            }));
                        push(
                            &mut scene,
                            *id,
                            Paint::Text {
                                origin,
                                text: text.clone(),
                                fill: style
                                    .text
                                    .as_ref()
                                    .map_or(Theme::INK, |value| value.value.into()),
                            },
                        );
                    }
                }
                let start = details.map_or(Ending::None, |details| details.start);
                if avoid_note_shafts && !measured.hidden {
                    let width = style.stroke_width.as_ref().map_or(1.0, |width| width.value);
                    super::note_route_obstacles(&mut note_shafts, &route, curves, width);
                }
                paint_edge(&mut scene, *id, route, curves, edge, start, &style, canvas);
            }
            if let (Some(origin), Some(text)) = (placed.label, &measured.label) {
                if !measured_graph.annotations.is_empty() {
                    relation_labels.insert(
                        *id,
                        Rect {
                            origin,
                            size: text.size,
                        },
                    );
                }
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
        let origin_shift = endpoint_label_bounds.map_or(Point::default(), |bounds| Point {
            x: (-bounds.origin.x).max(0.0),
            y: (-bounds.origin.y).max(0.0),
        });
        if let Some(bounds) = endpoint_label_bounds {
            scene.include_bounds(bounds);
        }
        if !measured_graph.annotations.is_empty() {
            let shift = |bounds: Rect| Rect {
                origin: bounds.origin.offset(origin_shift),
                ..bounds
            };
            let frames: HashSet<_> = measured_graph
                .nodes
                .iter()
                .filter_map(|node| node.parent)
                .collect();
            let occupied: Vec<_> = placement
                .nodes
                .iter()
                .map(|(id, node)| (shift(node.bounds), frames.contains(id)))
                .chain(
                    relation_labels
                        .values()
                        .copied()
                        .chain(note_endpoint_labels)
                        .map(|bounds| (shift(bounds), false)),
                )
                .collect();
            let obstacles: Vec<_> = occupied.iter().map(|&(bounds, _)| bounds).collect();
            let targets: HashMap<_, _> = view
                .node_keys
                .iter()
                .filter_map(|(&occurrence, &key)| {
                    let bounds = placement.nodes.get(&occurrence)?.bounds;
                    Some((key, NoteTarget { occurrence, bounds }))
                })
                .chain(member_targets)
                .map(|(key, mut anchor)| {
                    anchor.bounds = shift(anchor.bounds);
                    (key, anchor)
                })
                .collect();
            note_shafts
                .iter_mut()
                .for_each(|bounds| *bounds = shift(*bounds));
            let placed_notes: BTreeMap<_, _> = placement
                .notes
                .iter()
                .filter_map(|(&index, note)| {
                    let mut note = note.clone();
                    note.bounds = shift(note.bounds);
                    if occupied
                        .iter()
                        .copied()
                        .chain(note_shafts.iter().map(|&shaft| (shaft, false)))
                        .any(|(obstacle, frame)| note_body_blocked(obstacle, note.bounds, frame))
                    {
                        return None;
                    }
                    for point in &mut note.leader {
                        *point = point.offset(origin_shift);
                    }
                    Some((index, note))
                })
                .collect();
            annotate_with_note_anchors(
                &mut scene,
                &view.source.document.annotations,
                &measured_graph.annotations,
                &obstacles,
                &note_shafts,
                |index| placed_notes.get(&index),
                |index, annotation| {
                    if let Some(&id) = view.source.document.relationship_notes.get(&index) {
                        return Some(view.relation_keys.iter().find_map(|(&occurrence, &key)| {
                            if key != id {
                                return None;
                            }
                            let mut anchor = placement.relationship_note(
                                occurrence,
                                relation_labels.get(&occurrence).copied(),
                            )?;
                            anchor.bounds = shift(anchor.bounds);
                            Some(anchor.into())
                        }));
                    }
                    NoteTarget::from_targets(annotation, |id| targets.get(&id).copied()).map(
                        |anchor| {
                            anchor.map(|anchor| {
                                if !matches!(F::KEY, Class::KEY | Object::KEY) {
                                    return anchor;
                                }
                                if let (Class::KEY, [key @ UmlNodeKey::Package(_)]) =
                                    (F::KEY, annotation.targets.as_slice())
                                {
                                    let anchor = anchor.with_dashed_leader();
                                    let tip = targets.get(key).and_then(|target| {
                                        let bounds =
                                            placement.nodes.get(&target.occurrence)?.bounds;
                                        let outline = outlines.get(&target.occurrence)?;
                                        let (tip, adjacent) =
                                            symbols::note_ray(bounds, &annotation.placement)?;
                                        symbols::outline_intersection(outline, tip, adjacent)
                                    });
                                    return if let Some(tip) = tip {
                                        anchor.with_leader_tip(tip.offset(origin_shift))
                                    } else {
                                        anchor
                                    };
                                }
                                if annotation.targets.len() == 1 {
                                    anchor.with_tapered_callout()
                                } else {
                                    anchor.with_dashed_leader()
                                }
                            })
                        },
                    )
                },
            );
        }
        Theme::styled_canvas(&mut scene, canvas, &view.source.canvas_decoration);
        scene
    }
}

// An engine may leave labels on an unranked edge unplaced. Use opposite
// normals at its two ends so short routes still separate the endpoint text.
fn fallback_endpoint_label(
    size: Size,
    [tip, adjacent]: [Point; 2],
    ending: Ending,
) -> Option<Point> {
    let dx = adjacent.x - tip.x;
    let dy = adjacent.y - tip.y;
    let length = dx.hypot(dy);
    if length == 0.0 {
        return None;
    }
    let axis = Point {
        x: dx / length,
        y: dy / length,
    };
    let side = Point {
        x: -axis.y,
        y: axis.x,
    };
    let tangent_half = (axis.x.abs() * size.width + axis.y.abs() * size.height) / 2.0;
    let normal_half = (side.x.abs() * size.width + side.y.abs() * size.height) / 2.0;
    let inset = match ending {
        Ending::Cardinality(_) | Ending::Diamond { .. } => 10.0,
        _ => 3.0,
    };
    Some(tip.offset(Point {
        x: axis.x * (inset + tangent_half) + side.x * (4.0 + normal_half) - size.width / 2.0,
        y: axis.y * (inset + tangent_half) + side.y * (4.0 + normal_half) - size.height / 2.0,
    }))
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
        let mut view = F::compound_with_source(model, block);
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
                    let mut label = Label::new(text, origin);
                    label.centered = node.class_header;
                    label.italic = node.class_header;
                    node.bands.insert(0, (*id, label));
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
                        let stereotype = node.class_header && index < name_index;
                        let font_size = role
                            .and_then(|style| {
                                if stereotype {
                                    style.stereotype_size.as_ref()
                                } else {
                                    style.font_size.as_ref()
                                }
                            })
                            .map_or(Theme::LABEL_SIZE, |size| size.value);
                        let width = width
                            .or_else(|| {
                                role.and_then(|style| style.wrap_width.as_ref())
                                    .map(|value| value.value)
                            })
                            .unwrap_or(if label.natural_width {
                                f64::INFINITY
                            } else {
                                360.0
                            });
                        let mut text = self.text(view, label, font_size, width, role);
                        if stereotype {
                            text = text.with_foreground_opacity(
                                role.and_then(|style| {
                                    style
                                        .stereotype_text_opacity
                                        .as_ref()
                                        .or(style.text_opacity.as_ref())
                                })
                                .map(|opacity| opacity.value),
                            );
                        }
                        if node.class_header
                            && index <= name_index
                            && role.and_then(ElementStyle::line_alignment).is_none()
                        {
                            text.align_lines(diagrs_core::rich_text::TextAlign::Center);
                        }
                        let mut band: super::MeasuredLabel = text.into();
                        if label.section_rule.is_some() {
                            if label.text.is_empty() {
                                band.size.height = 6.0;
                            } else {
                                band.size.height += 6.0;
                                band.size.width += 16.0;
                            }
                        }
                        if index == 0 && node.glyph == Glyph::Component {
                            band.size.width += super::COMPONENT_SYMBOL.width + super::SYMBOL_GAP;
                            band.size.height = band.size.height.max(super::COMPONENT_SYMBOL.height);
                        }
                        if label.divider {
                            if label.text.is_empty() {
                                band.size.height = 6.0;
                            } else {
                                band.size.height += 6.0;
                            }
                        }
                        if index > name_index || !node.class_header {
                            band.size.width += node.member_gutter(label);
                            if label.member_icon.is_some() {
                                let divider = if label.divider { 6.0 } else { 0.0 };
                                band.size.height =
                                    band.size.height.max(node.member_icon_size + divider);
                            }
                        }
                        let inset = node.spot_inset(index, name_index);
                        band.size.width += inset;
                        if inset > 0.0 && index == name_index && name_index == 0 {
                            band.size.height = band.size.height.max(SPOT_SIZE);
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
                    label_left_inset: LABEL_INSET,
                    component_symbol: None,
                    interface_diameter: None,
                    external_glyph,
                    caption_anchor: node.glyph == Glyph::Actor,
                }
            })
            .collect();
        group_nodes(&mut nodes, view.origins.len(), &view.groups);
        let edges: Vec<_> = view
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
                    track: view
                        .relation_keys
                        .get(id)
                        .and_then(|key| view.source.relation_tracks.get(key))
                        .copied(),
                    direction: view
                        .relation_keys
                        .get(id)
                        .and_then(|key| view.source.relation_directions.get(key))
                        .or_else(|| view.edge_directions.get(id))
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
        let endpoint_labels: BTreeMap<_, _> = view
            .edges
            .iter()
            .filter_map(|(id, _)| {
                let details = view.edge_ends.get(id)?;
                let style = view.source.connector_styles.get(&view.origins[id.0]);
                if style
                    .and_then(|style| style.hidden.as_ref())
                    .is_some_and(|value| value.value)
                    || details.multiplicities.iter().all(Option::is_none)
                {
                    return None;
                }
                let size = style
                    .and_then(|style| style.font_size.as_ref())
                    .map_or(Theme::EDGE_SIZE, |value| value.value);
                let labels = details.multiplicities.each_ref().map(|text| {
                    text.as_ref().map(|text| {
                        self.font
                            .measure(text, size, 260.0)
                            .with_foreground_opacity(style.and_then(ElementStyle::text_alpha))
                    })
                });
                Some((*id, labels))
            })
            .collect();
        let mut row_anchors = BTreeMap::new();
        if !view.edge_rows.is_empty() {
            let mut rows = HashMap::new();
            for ((_, node), measured) in view.nodes.iter().zip(&nodes) {
                if node.glyph != Glyph::Instance {
                    continue;
                }
                let mut top = LABEL_INSET;
                for ((row, label), band) in node.bands.iter().zip(&measured.labels) {
                    if let super::LabelContent::Text(text, _) = &band.content {
                        let offset_y =
                            top + if label.divider { 6.0 } else { 0.0 } + text.size.height / 2.0;
                        rows.insert(
                            *row,
                            MeasuredRowAnchor {
                                row: *row,
                                offset_y,
                            },
                        );
                    }
                    top += band.size.height;
                }
            }
            for edge in &edges {
                if let Some(ends) = view.edge_rows.get(&edge.id) {
                    row_anchors.insert(
                        edge.id,
                        ends.map(|row| row.and_then(|id| rows.get(&id).copied())),
                    );
                }
            }
        }
        let diamond_labels = view
            .edges
            .iter()
            .filter_map(|(id, edge)| {
                if F::KEY != Object::KEY
                    || !endpoint_labels.contains_key(id)
                    || !matches!(view.edge_ends[id].start, Ending::Diamond { .. })
                {
                    return None;
                }
                let stroke_width = view
                    .source
                    .connector_styles
                    .get(&view.origins[id.0])
                    .and_then(|style| style.stroke_width.as_ref())
                    .map_or(1.0, |width| width.value);
                Some((
                    *id,
                    DiamondLabelClearance {
                        target_arrow: matches!(edge.ending, Ending::Arrow),
                        stroke_width,
                    },
                ))
            })
            .collect();
        let axis = view.source.sideways.map(|sideways| {
            if sideways {
                Direction::Right
            } else {
                Direction::Down
            }
        });
        let mut placement_links = Vec::new();
        if view.source.conventional_layout.is_some() {
            let connected: HashSet<_> =
                edges.iter().flat_map(|edge| [edge.from, edge.to]).collect();
            let parents: HashSet<_> = nodes.iter().filter_map(|node| node.parent).collect();
            let mut islands: BTreeMap<_, Vec<_>> = BTreeMap::new();
            for ((id, node), measured) in view.nodes.iter().zip(&nodes) {
                if node.glyph == Glyph::Classifier
                    && !connected.contains(id)
                    && !parents.contains(id)
                {
                    islands.entry(measured.parent).or_default().push(*id);
                }
            }
            placement_links = super::pack_islands(islands);
        }
        let mut compound_terminals = BTreeMap::<Id, [Option<Id>; 2]>::new();
        for ((_, node), measured) in view.nodes.iter().zip(&nodes) {
            if let Some(parent) = measured.parent {
                let index = match node.glyph {
                    Glyph::Initial => 0,
                    Glyph::Final => 1,
                    _ => continue,
                };
                compound_terminals.entry(parent).or_default()[index] = Some(measured.id);
            }
        }
        let annotations: Vec<_> = view
            .source
            .document
            .annotations
            .iter()
            .map(|annotation| {
                let natural_table = F::KEY == Class::KEY
                    && annotation.kind == diagrs_core::AnnotationKind::Legend
                    && annotation.style.wrap_width.is_none()
                    && is_table(annotation.rich.as_ref());
                AnnotationLabel::measure(
                    annotation,
                    &self.font,
                    &view.source.document.sprites,
                    natural_table.then_some(f64::INFINITY),
                )
            })
            .collect();
        let note_lanes = if F::KEY == Class::KEY && !annotations.is_empty() {
            measure_note_lanes::<F>(view, &nodes, &annotations)
        } else {
            BTreeMap::new()
        };
        let occurrences: HashMap<_, _> =
            view.node_keys.iter().map(|(id, key)| (*key, *id)).collect();
        let package_placement = view
            .source
            .package_placement
            .iter()
            .filter_map(|(key, placement)| {
                Some((
                    *occurrences.get(key)?,
                    placement.map_near(|target| occurrences.get(target).copied()),
                ))
            })
            .collect();
        MeasuredGraph {
            package_placement,
            package_layout_diagnostics: view.source.package_layout_diagnostics.clone(),
            placement_links,
            compound_terminals,
            clear_edge_labels: F::CLEAR_EDGE_LABELS,
            conventional_layout: view.source.conventional_layout.clone(),
            nodes,
            edges,
            annotations,
            note_lanes,
            endpoint_labels,
            row_anchors,
            diamond_labels,
            orientation: view.orientation.clone().or_else(|| {
                axis.zip(view.source.orientation_origin.as_ref())
                    .map(|(value, origin)| Constraint {
                        value,
                        strength: Strength::Preference,
                        scope: None,
                        origin: origin.clone(),
                    })
            }),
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

fn note_body_blocked(obstacle: Rect, body: Rect, frame: bool) -> bool {
    let right = |rect: Rect| rect.origin.x + rect.size.width;
    let bottom = |rect: Rect| rect.origin.y + rect.size.height;
    let overlaps = obstacle.origin.x < right(body)
        && body.origin.x < right(obstacle)
        && obstacle.origin.y < bottom(body)
        && body.origin.y < bottom(obstacle);
    // A group frame can contain the entire lane.
    let contains = frame
        && obstacle.origin.x <= body.origin.x
        && obstacle.origin.y <= body.origin.y
        && right(body) <= right(obstacle)
        && bottom(body) <= bottom(obstacle);
    overlaps && !contains
}

fn measure_note_lanes<F: CompoundFamily>(
    view: &Diagram<F::Object>,
    nodes: &[MeasuredNode],
    labels: &[AnnotationLabel],
) -> BTreeMap<Id, Vec<MeasuredNoteLane>> {
    let mut anchors = HashMap::new();
    for ((id, node), measured) in view.nodes.iter().zip(nodes) {
        if node.glyph != Glyph::Classifier {
            continue;
        }
        let mut y = LABEL_INSET;
        for ((band, label), row) in node.bands.iter().zip(&measured.labels) {
            if !label.text.is_empty() {
                if let Some(key) = view.object(*band).and_then(F::member_key) {
                    let divider = if label.divider { 6.0 } else { 0.0 };
                    anchors.insert(key, (*id, y + (row.size.height + divider) / 2.0));
                }
            }
            y += row.size.height;
        }
    }
    let mut lanes: BTreeMap<Id, [Vec<MeasuredNoteRow>; 2]> = BTreeMap::new();
    for (index, note) in view.source.document.annotations.iter().enumerate() {
        if note.suppressed || note.without_leader || note.note_alias.is_some() {
            continue;
        }
        if let [target] = note.targets.as_slice() {
            if let Some(&(owner, y)) = anchors.get(target) {
                let side = match note.placement.as_str() {
                    "left" => 0,
                    "right" => 1,
                    _ => continue,
                };
                lanes.entry(owner).or_default()[side].push(MeasuredNoteRow {
                    annotation: index,
                    offset_y: y,
                    size: labels[index].note_size(),
                });
            }
        }
    }
    let mut result = BTreeMap::<_, Vec<_>>::new();
    for (owner, sides) in lanes {
        for (mut rows, side) in sides.into_iter().zip([Side::West, Side::East]) {
            if rows.len() >= 2 {
                rows.sort_by(|a, b| a.offset_y.total_cmp(&b.offset_y));
                result
                    .entry(owner)
                    .or_default()
                    .push(MeasuredNoteLane { side, rows });
            }
        }
    }
    result
}

fn paint_section_rule(
    scene: &mut Scene,
    id: Id,
    bounds: Rect,
    position: Point,
    caption: Option<Size>,
    style: &Style,
    rule: crate::uml::class::SectionRule,
) {
    use crate::uml::class::SectionRule::*;
    let y = position.y + caption.map_or(0.0, |size| size.height / 2.0) + 2.0;
    let left = bounds.origin.x;
    let right = left + bounds.size.width;
    let mut segments = vec![(left, right)];
    if let Some(size) = caption {
        segments = vec![
            (left, position.x - 3.0),
            (position.x + size.width + 3.0, right),
        ];
    }
    let offsets: &[f64] = if rule == Double { &[0.0, 2.0] } else { &[0.0] };
    let dash = (rule == Dotted).then_some(diagrs_core::DashPattern { ink: 1.0, gap: 2.0 });
    let width = if rule == Thin {
        style.stroke_width / 2.0
    } else {
        style.stroke_width
    };
    for (x1, x2) in segments {
        for offset in offsets {
            let y = y + offset;
            push(
                scene,
                id,
                Paint::patterned_path(
                    vec![
                        Path::Move(Point { x: x1, y }),
                        Path::Line(Point { x: x2, y }),
                    ],
                    None,
                    None,
                    (!style.transparent_stroke).then_some(style.stroke),
                    width,
                    dash,
                )
                .with_stroke_opacity(style.stroke_opacity),
            );
        }
    }
}

fn symbol_node(id: Id, node: &Node, authored: &ElementStyle) -> ViewNode {
    ViewNode {
        id,
        parent: node.parent,
        kind: node.glyph.symbol().map_or(
            if node.glyph == Glyph::Component {
                ElementKind::Component
            } else {
                ElementKind::Rectangle
            },
            ElementKind::Symbol,
        ),
        component_style: Default::default(),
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

fn visibility_icon(
    scene: &mut Scene,
    id: Id,
    center: Point,
    size: f64,
    visibility: crate::uml::class::Visibility,
    method: bool,
) {
    use crate::uml::class::Visibility::*;
    let point = |x, y| center.offset(Point { x, y });
    let half = (size / 2.0 - 1.0).max(0.5);
    let small = (half - 1.0).max(0.5);
    let (stroke, fill, commands) = match visibility {
        Public => (
            Color(3, 128, 72),
            Color(132, 190, 132),
            symbols::ellipse(Rect {
                origin: point(-small, -small),
                size: Size {
                    width: 2.0 * small,
                    height: 2.0 * small,
                },
            }),
        ),
        Private => (
            Color(200, 41, 48),
            Color(242, 77, 92),
            vec![
                Path::Move(point(-small, -small)),
                Path::Line(point(small, -small)),
                Path::Line(point(small, small)),
                Path::Line(point(-small, small)),
                Path::Close,
            ],
        ),
        Protected => (
            Color(179, 141, 34),
            Color(255, 255, 68),
            vec![
                Path::Move(point(0.0, -half)),
                Path::Line(point(half, 0.0)),
                Path::Line(point(0.0, half)),
                Path::Line(point(-half, 0.0)),
                Path::Close,
            ],
        ),
        Package => (
            Color(25, 99, 160),
            Color(65, 119, 175),
            vec![
                Path::Move(point(0.0, -small)),
                Path::Line(point(half, small)),
                Path::Line(point(-half, small)),
                Path::Close,
            ],
        ),
    };
    push(
        scene,
        id,
        Paint::Path {
            commands,
            fill: method.then_some(fill),
            stroke: Some(stroke),
        },
    );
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
    curves: &[super::CubicPath],
    edge: &Edge,
    start: Ending,
    style: &ElementStyle,
    canvas: Color,
) {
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
    let paint_head = !style.has_transparent_head()
        && (!style.has_transparent_stroke() || style.head_color.is_some());
    if paint_head {
        let last = route.len() - 1;
        for (end, ending, tip, adjacent) in [(0, start, 0, 1), (1, edge.ending, last, last - 1)] {
            if !matches!(ending, Ending::None) {
                route[tip] = paint_ending(
                    scene,
                    id,
                    ending,
                    route[tip],
                    super::curve_neighbor(curves, end).unwrap_or(route[adjacent]),
                    head_color,
                    canvas,
                    width,
                    style.head_alpha(),
                );
            }
        }
    }
    let dash = style.dash.as_ref().map_or_else(
        || {
            edge.dashed
                .then_some(diagrs_core::DashPattern { ink: 4.5, gap: 3.5 })
        },
        |dash| dash.value,
    );
    let commands = if curves.is_empty() {
        std::iter::once(Path::Move(route[0]))
            .chain(route[1..].iter().copied().map(Path::Line))
            .collect()
    } else {
        super::curve_commands(curves, route[0], route[route.len() - 1])
    };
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

fn paint_ending(
    scene: &mut Scene,
    id: Id,
    ending: Ending,
    tip: Point,
    adjacent: Point,
    color: Color,
    canvas: Color,
    width: f64,
    opacity: Option<u8>,
) -> Point {
    let dx = adjacent.x - tip.x;
    let dy = adjacent.y - tip.y;
    let length = dx.hypot(dy);
    if length == 0.0 {
        return tip;
    }
    let at = |depth: f64, side: f64| Point {
        x: tip.x + dx / length * depth.min(length) - dy / length * side,
        y: tip.y + dy / length * depth.min(length) + dx / length * side,
    };
    let mut draw = |path, fill| {
        push(
            scene,
            id,
            Paint::styled_path(path, fill, None, Some(color), width).with_stroke_opacity(opacity),
        );
    };
    match ending {
        Ending::None => tip,
        Ending::Arrow | Ending::Triangle => {
            let triangle = matches!(ending, Ending::Triangle);
            let depth = if triangle {
                12.0
            } else {
                endpoint_labels::ARROW_DEPTH
            };
            let mut path = vec![
                Path::Move(at(depth, 4.0)),
                Path::Line(tip),
                Path::Line(at(depth, -4.0)),
            ];
            if triangle {
                path.push(Path::Close);
            }
            draw(path, triangle.then_some(canvas));
            if triangle {
                at(depth, 0.0)
            } else {
                tip
            }
        }
        Ending::Diamond { filled } => {
            use endpoint_labels::{DIAMOND_DEPTH, MARKER_HALF_WIDTH};
            draw(
                vec![
                    Path::Move(tip),
                    Path::Line(at(DIAMOND_DEPTH / 2.0, MARKER_HALF_WIDTH)),
                    Path::Line(at(DIAMOND_DEPTH, 0.0)),
                    Path::Line(at(DIAMOND_DEPTH / 2.0, -MARKER_HALF_WIDTH)),
                    Path::Close,
                ],
                Some(if filled { color } else { canvas }),
            );
            at(DIAMOND_DEPTH, 0.0)
        }
        Ending::Cardinality(cardinality) => {
            use Cardinality::*;
            let fork = matches!(cardinality, ZeroOrMany | OneOrMany | Many);
            let circle = matches!(cardinality, ZeroOrOne | ZeroOrMany);
            let mut path = Vec::new();
            if fork {
                for side in [-5.0, 0.0, 5.0] {
                    path.extend([Path::Move(at(8.0, 0.0)), Path::Line(at(0.0, side))]);
                }
            }
            match cardinality {
                ExactlyOne => {
                    for depth in [3.0, 6.0] {
                        path.extend([Path::Move(at(depth, 4.0)), Path::Line(at(depth, -4.0))]);
                    }
                }
                ZeroOrOne | OneOrMany => {
                    let depth = if fork { 10.0 } else { 4.0 };
                    path.extend([Path::Move(at(depth, 4.0)), Path::Line(at(depth, -4.0))]);
                }
                _ => {}
            }
            if circle {
                let depth = if fork { 12.0 } else { 10.0 };
                if !fork {
                    path.extend([Path::Move(tip), Path::Line(at(depth - 4.0, 0.0))]);
                }
                draw(path, None);
                let center = at(depth, 0.0);
                draw(
                    symbols::ellipse(Rect {
                        origin: center.offset(Point { x: -4.0, y: -4.0 }),
                        size: Size {
                            width: 8.0,
                            height: 8.0,
                        },
                    }),
                    None,
                );
                at(depth + 4.0, 0.0)
            } else {
                draw(path, None);
                tip
            }
        }
    }
}
