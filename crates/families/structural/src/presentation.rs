//! Present structural occurrences and exchange measured and placed graphs with layout engines.

mod inline_sprite;
mod symbols;
pub mod uml;

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap, HashSet},
};

use diagrs_core::{
    rich_text::{Inline, Inlines, RichBlock, RichDocument, TextAlign, TextAsset, TextStyle},
    AnnotationKind, Block, Origin, SpritePixels,
};
pub use diagrs_core::{ConventionalLayout, Insets, LinkTrack, StructuralRouting};
use diagrs_graphics::{
    annotate_with_note_anchors, link_object, AnnotationLabel, Color, Font, Item, LightTheme,
    MeasuredText, NoteAnchor, NoteTarget, OccurrenceId, Paint, PathCommand, PlacedNote, Point,
    Presenter, Rect, Scene, Size, Strength,
};

use crate::{
    ComponentStyle, Direction, Element, ElementId, ElementKind, LabelAlignment, LabelBand, Model,
    PackagePlacement, PortKind, Presentation, RelationId, RelationKind, Sockets, Structural,
    Symbol,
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
    pub fill_end: Option<diagrs_core::GradientStop>,
    pub fill_opacity: Option<u8>,
    pub transparent_fill: bool,
    pub transparent_stroke: bool,
    pub stroke_opacity: Option<u8>,
    pub stroke: Color,
    pub text: Color,
    pub text_opacity: Option<u8>,
    pub font_size: f64,
    pub font_name: Option<String>,
    pub hyperlink: Option<diagrs_core::rich_text::HyperlinkPaint>,
    pub wrap_width: f64,
    pub minimum_width: f64,
    pub stroke_width: f64,
    pub dash: Option<diagrs_core::DashPattern>,
    pub corner_radius: Option<f64>,
    pub diagonal_corner: f64,
    pub shadow: f64,
    pub font_emphasis: (bool, bool),
    pub package_shape: Option<diagrs_core::PackageShape>,
}

impl Style {
    fn surface_fill(&self) -> Option<Color> {
        (!self.transparent_fill).then_some(self.fill)
    }
}

#[derive(Clone, Debug)]
pub struct ViewNode {
    pub id: OccurrenceId,
    pub parent: Option<OccurrenceId>,
    pub kind: ElementKind,
    pub component_style: ComponentStyle,
    pub side: Option<Constraint<Side>>,
    pub labels: Vec<String>,
    /// Formatting metadata associated with the original label values and positions.
    pub label_bands: Option<Vec<LabelBand>>,
    pub package_tab: Option<String>,
    pub rich_label: Option<RichDocument>,
    pub stereotype: Option<(String, f64, Color)>,
    pub stereotype_opacity: Option<u8>,
    pub label_alignment: LabelAlignment,
    pub style: Style,
}

#[derive(Clone, Debug)]
pub struct ViewEdge {
    pub id: OccurrenceId,
    pub from: OccurrenceId,
    pub to: OccurrenceId,
    pub kind: RelationKind,
    pub sockets: Sockets,
    pub hidden: bool,
    pub no_rank: bool,
    pub direction: Option<Constraint<Direction>>,
    pub track: Option<LinkTrack>,
    pub label: Option<String>,
    pub rich_label: Option<RichDocument>,
    pub stroke: Color,
    pub transparent_stroke: bool,
    pub stroke_opacity: Option<u8>,
    pub head_color: Option<Color>,
    pub head_opacity: Option<u8>,
    pub transparent_head: bool,
    pub parallel_colors: Vec<[u8; 3]>,
    pub parallel_opacities: Vec<Option<u8>>,
    pub stroke_width: f64,
    pub dash: Option<diagrs_core::DashPattern>,
    pub wrap_width: f64,
    pub italic: bool,
    pub hyperlink: Option<diagrs_core::rich_text::HyperlinkPaint>,
    pub font_name: Option<String>,
    pub text: Color,
    pub text_opacity: Option<u8>,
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
    pub conventional_layout: Option<ConventionalLayout>,
    pub orientation: Option<Constraint<Direction>>,
    pub document: diagrs_core::DocumentPresentation<ElementId>,
    package_placement: BTreeMap<OccurrenceId, PackagePlacement<OccurrenceId>>,
    package_layout_diagnostics: Vec<diagrs_core::Diagnostic>,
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
    /// Left inset between the layout bounds and the available label area.
    pub label_left_inset: f64,
    /// Size of the UML symbol reserved in a gutter to the right of the label bands.
    pub component_symbol: Option<Size>,
    /// Diameter of a circular glyph with labels below it.
    pub interface_diameter: Option<f64>,
    /// Rectangular envelope of a noncircular glyph with labels below it.
    pub external_glyph: Option<Size>,
    /// Allows attachments to the lower edge of the glyph's label envelope.
    pub caption_anchor: bool,
}

impl MeasuredNode {
    pub fn glyph_size(&self) -> Option<Size> {
        self.external_glyph.or_else(|| {
            self.interface_diameter.map(|diameter| Size {
                width: diameter,
                height: diameter,
            })
        })
    }

    /// Connection points on the exposed sides of the actor glyph.
    pub fn actor_glyph_anchor(&self, bounds: Rect, side: Direction) -> Option<Point> {
        if !self.caption_anchor {
            return None;
        }
        let x = match side {
            Direction::Left => 0.0,
            Direction::Right => bounds.size.width,
            Direction::Up => bounds.size.width / 2.0,
            Direction::Down => return None,
        };
        let y = if side == Direction::Up {
            0.0
        } else {
            bounds.size.height * ACTOR_ARM_LEVEL
        };
        Some(bounds.origin.offset(Point { x, y }))
    }

    pub(super) fn keeps_actor_anchor(&self, geometry: &PlacedNode, tip: Point) -> bool {
        self.caption_anchor
            && (tip.y > geometry.bounds.origin.y + geometry.bounds.size.height
                || [Direction::Left, Direction::Right, Direction::Up]
                    .into_iter()
                    .any(|side| {
                        let anchor = self.actor_glyph_anchor(geometry.bounds, side).unwrap();
                        (anchor.x - tip.x).abs() < 1e-6 && (anchor.y - tip.y).abs() < 1e-6
                    }))
    }

    /// Points used by the structural presenter to avoid this glyph's own
    /// external label. The iterator begins at this endpoint.
    pub fn endpoint_label_detour(
        &self,
        geometry: &PlacedNode,
        points: impl Iterator<Item = Point>,
    ) -> Option<[Point; 4]> {
        self.glyph_size()?;
        label_detour(points, external_label_bounds(geometry, self)?)
    }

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

    /// Circular symbols reserve the authored minimum independently of the
    /// diameter used for connector attachment.
    pub fn external_label_width(&self) -> f64 {
        let width = self.label_size().width;
        if self
            .interface_diameter
            .is_some_and(|diameter| self.size.width > diameter)
        {
            width.max(self.size.width)
        } else {
            width
        }
    }

    pub fn header_height(&self) -> f64 {
        let labels = self.label_size().height;
        let content = self
            .component_symbol
            .map_or(labels, |symbol| labels.max(symbol.height));
        if self.glyph_size().is_some() {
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
    /// Route this connector after ranking the other edges.
    pub no_rank: bool,
    pub direction: Option<Constraint<Direction>>,
    pub track: Option<LinkTrack>,
    pub label: Option<MeasuredText>,
}

/// A visible single-target note that a layout engine can place beside the graph.
#[derive(Clone, Debug)]
pub struct MeasuredNote {
    pub annotation: usize,
    pub target: OccurrenceId,
    pub side: Side,
    pub size: Size,
}

/// An attachment on the side of a card, level with a visible row.
#[derive(Clone, Copy, Debug)]
pub struct MeasuredRowAnchor {
    pub row: OccurrenceId,
    /// Vertical distance from the card's top to the center of the row text.
    pub offset_y: f64,
}

/// A stack of same-side member notes that reserves space beside a card.
#[derive(Clone, Debug)]
pub struct MeasuredNoteLane {
    pub side: Side,
    pub rows: Vec<MeasuredNoteRow>,
}

#[derive(Clone, Copy, Debug)]
pub struct MeasuredNoteRow {
    pub annotation: usize,
    pub offset_y: f64,
    pub size: Size,
}

impl MeasuredNoteLane {
    const GAP: f64 = 8.0;
    const POINTER_GAP: f64 = 26.0;

    fn size(&self) -> Size {
        Size {
            width: self
                .rows
                .iter()
                .map(|row| row.size.width)
                .fold(0.0, f64::max),
            height: self.rows.iter().map(|row| row.size.height).sum::<f64>()
                + Self::GAP * self.rows.len().saturating_sub(1) as f64,
        }
    }

    pub fn reserve(&self, card: Size, insets: &mut Insets) {
        let size = self.size();
        let vertical = ((size.height - card.height) / 2.0).max(0.0).ceil();
        insets.top = insets.top.max(vertical);
        insets.bottom = insets.bottom.max(vertical);
        let width = (size.width + Self::POINTER_GAP).ceil();
        match self.side {
            Side::West => insets.left = width,
            Side::East => insets.right = width,
            _ => {}
        }
    }

    pub fn place(&self, card: Rect) -> impl Iterator<Item = (usize, PlacedNote)> + '_ {
        let mut y = card.origin.y + (card.size.height - self.size().height) / 2.0;
        let left = self.side == Side::West;
        let face = card.origin.x + if left { 0.0 } else { card.size.width };
        self.rows.iter().map(
            move |&MeasuredNoteRow {
                      annotation,
                      offset_y,
                      size,
                  }| {
                let x = if left {
                    face - Self::POINTER_GAP - size.width
                } else {
                    face + Self::POINTER_GAP
                };
                let bounds = Rect {
                    origin: Point { x, y },
                    size,
                };
                y += size.height + Self::GAP;
                (
                    annotation,
                    PlacedNote {
                        bounds,
                        leader: vec![
                            Point {
                                x: face,
                                y: card.origin.y + offset_y,
                            },
                            Point {
                                x: x + if left { size.width } else { 0.0 },
                                y: bounds.origin.y + size.height / 2.0,
                            },
                        ],
                    },
                )
            },
        )
    }
}

/// Clearance needed by an Object link with a diamond at its source.
#[derive(Clone, Copy, Debug)]
pub struct DiamondLabelClearance {
    pub target_arrow: bool,
    pub stroke_width: f64,
}

/// Paint information that can affect node sizing and route clearance.
#[derive(Clone, Debug)]
pub struct NodeAppearance {
    pub kind: ElementKind,
    pub style: Style,
    pub label: String,
    pub has_rich_label: bool,
    pub has_link: bool,
}

#[derive(Clone, Debug)]
pub struct EdgeAppearance {
    pub kind: RelationKind,
    pub label: Option<String>,
    pub stroke: Color,
    pub stroke_width: f64,
    pub stroke_opacity: Option<u8>,
    pub transparent_stroke: bool,
    pub head_visible: bool,
    pub has_parallel_shaft: bool,
    pub dash: Option<diagrs_core::DashPattern>,
    pub text: Color,
    pub font_name: Option<String>,
    pub italic: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MeasuredGraph {
    pub package_placement: BTreeMap<OccurrenceId, PackagePlacement<OccurrenceId>>,
    pub package_layout_diagnostics: Vec<diagrs_core::Diagnostic>,
    pub node_appearance: BTreeMap<OccurrenceId, NodeAppearance>,
    pub edge_appearance: BTreeMap<OccurrenceId, EdgeAppearance>,
    pub nodes: Vec<MeasuredNode>,
    pub ports: Vec<MeasuredPort>,
    pub edges: Vec<MeasuredEdge>,
    /// Maximum painted shaft extent from its centerline when it exceeds 1.5 px.
    pub edge_shaft_extents: BTreeMap<OccurrenceId, f64>,
    /// Container titles drawn at the layout engine's measured label origins.
    pub unshifted_headings: HashSet<OccurrenceId>,
    /// Optional edge labels in semantic source/target order.
    pub endpoint_labels: BTreeMap<OccurrenceId, [Option<MeasuredText>; 2]>,
    /// Row attachments in semantic source/target order. Edges retain their card identities.
    pub row_anchors: BTreeMap<OccurrenceId, [Option<MeasuredRowAnchor>; 2]>,
    /// Edges whose endpoint labels need clearance around a diamond.
    pub diamond_labels: BTreeMap<OccurrenceId, DiamondLabelClearance>,
    pub orientation: Option<Constraint<Direction>>,
    pub annotations: Vec<AnnotationLabel>,
    pub notes: Vec<MeasuredNote>,
    /// Visible side notes whose targets are relation occurrences.
    pub relation_notes: Vec<MeasuredNote>,
    /// External space for dense member annotations, keyed by their owning card.
    pub note_lanes: BTreeMap<OccurrenceId, Vec<MeasuredNoteLane>>,
    pub default_direction: Option<Direction>,
    pub conventional_layout: Option<ConventionalLayout>,
    /// Internal entry and exit occurrences that guide external compound routes.
    pub compound_terminals: BTreeMap<OccurrenceId, [Option<OccurrenceId>; 2]>,
    /// Request edge label clearance around curved routes and compound headers.
    pub clear_edge_labels: bool,
    /// Invisible constraints between sibling occurrences, with minimum rank separation.
    pub placement_links: Vec<(OccurrenceId, OccurrenceId, usize)>,
}

fn group_nodes(nodes: &mut Vec<MeasuredNode>, base: usize, groups: &[Vec<OccurrenceId>]) {
    for (index, group) in groups.iter().enumerate() {
        let id = OccurrenceId(base + index);
        let mut members = nodes.iter_mut().filter(|node| group.contains(&node.id));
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
        nodes.push(MeasuredNode {
            id,
            parent,
            size: Size::default(),
            labels: Vec::new(),
            label_alignment: LabelAlignment::Left,
            label_left_inset: LABEL_INSET,
            component_symbol: None,
            interface_diameter: None,
            external_glyph: None,
            caption_anchor: false,
        });
    }
}

// Pack unconnected siblings into a compact grid with layout-only rank constraints.
fn pack_islands(
    islands: BTreeMap<Option<OccurrenceId>, Vec<OccurrenceId>>,
) -> Vec<(OccurrenceId, OccurrenceId, usize)> {
    let mut links = Vec::new();
    for siblings in islands.values().filter(|group| group.len() >= 3) {
        let lanes = (siblings.len() as f64).sqrt().ceil() as usize;
        for (index, &target) in siblings.iter().enumerate().skip(1) {
            let new_rank = index % lanes == 0;
            let source = if new_rank { index - lanes } else { index - 1 };
            links.push((siblings[source], target, usize::from(new_rank)));
        }
    }
    links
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
    /// Polyline from semantic source to target. For a cubic route this is a
    /// sampled projection. Consumers that need subpath boundaries read
    /// `PlacedGraph::edge_curves`.
    pub route: Vec<Point>,
    pub label: Option<Point>,
}

#[derive(Clone, Debug)]
pub struct CubicPath {
    pub start: Point,
    pub segments: Vec<CubicSegment>,
}

#[derive(Clone, Copy, Debug)]
pub struct CubicSegment {
    pub control1: Point,
    pub control2: Point,
    pub end: Point,
}

impl CubicPath {
    pub fn end(&self) -> Point {
        self.segments
            .last()
            .map_or(self.start, |segment| segment.end)
    }

    /// Approximate this individual subpath for geometry queries.
    pub fn sample(&self) -> Vec<Point> {
        let mut points = vec![self.start];
        let mut start = self.start;
        for segment in &self.segments {
            for step in 1..=8 {
                let t = f64::from(step) / 8.0;
                let u = 1.0 - t;
                let at = |a, b, c, d| {
                    u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
                };
                points.push(Point {
                    x: at(
                        start.x,
                        segment.control1.x,
                        segment.control2.x,
                        segment.end.x,
                    ),
                    y: at(
                        start.y,
                        segment.control1.y,
                        segment.control2.y,
                        segment.end.y,
                    ),
                });
            }
            start = segment.end;
        }
        points
    }
}

fn curve_neighbor(paths: &[CubicPath], end: usize) -> Option<Point> {
    let (tip, candidates) = if end == 0 {
        let path = paths.first()?;
        let segment = path.segments.first()?;
        (
            path.start,
            [segment.control1, segment.control2, segment.end],
        )
    } else {
        let path = paths.last()?;
        let mut segments = path.segments.iter().rev();
        let segment = segments.next()?;
        (
            segment.end,
            [
                segment.control2,
                segment.control1,
                segments.next().map_or(path.start, |previous| previous.end),
            ],
        )
    };
    candidates.into_iter().find(|point| *point != tip)
}

fn curve_commands(paths: &[CubicPath], start: Point, end: Point) -> Vec<PathCommand> {
    let mut commands = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        commands.push(PathCommand::Move(if index == 0 {
            start
        } else {
            path.start
        }));
        for (segment_index, segment) in path.segments.iter().enumerate() {
            let tip = if index + 1 == paths.len() && segment_index + 1 == path.segments.len() {
                end
            } else {
                segment.end
            };
            commands.push(PathCommand::Cubic(segment.control1, segment.control2, tip));
        }
    }
    commands
}

#[derive(Clone, Debug, Default)]
pub struct PlacedGraph {
    /// Optional paint extent in the root frame. Fitting it never changes the returned placement.
    pub paint_bounds: Option<Rect>,
    pub size: Size,
    pub nodes: BTreeMap<OccurrenceId, PlacedNode>,
    pub ports: BTreeMap<OccurrenceId, PlacedPort>,
    pub edges: BTreeMap<OccurrenceId, PlacedEdge>,
    /// Cubic subpaths in semantic source-to-target order, in the same
    /// root coordinate frame as the nodes and ports. Presenters paint these
    /// in place of the corresponding sampled polyline.
    pub edge_curves: BTreeMap<OccurrenceId, Vec<CubicPath>>,
    /// Top-left label origins in semantic source/target order.
    pub endpoint_labels: BTreeMap<OccurrenceId, [Option<Point>; 2]>,
    pub notes: BTreeMap<usize, PlacedNote>,
}

impl PlacedGraph {
    fn for_paint(&self) -> std::borrow::Cow<'_, Self> {
        match self.paint_bounds {
            Some(bounds) => {
                let mut placement = self.clone();
                placement.include_bounds(bounds);
                std::borrow::Cow::Owned(placement)
            }
            None => std::borrow::Cow::Borrowed(self),
        }
    }

    /// Expand the layout viewport to contain additional geometry.
    pub fn include_bounds(&mut self, bounds: Rect) {
        let offset = Point {
            x: (-bounds.origin.x).max(0.0),
            y: (-bounds.origin.y).max(0.0),
        };
        self.size.width = self.size.width.max(bounds.origin.x + bounds.size.width) + offset.x;
        self.size.height = self.size.height.max(bounds.origin.y + bounds.size.height) + offset.y;
        if offset == Point::default() {
            return;
        }
        let shift = |point: &mut Point| *point = point.offset(offset);
        for node in self.nodes.values_mut() {
            shift(&mut node.bounds.origin);
            node.labels.iter_mut().for_each(shift);
        }
        for port in self.ports.values_mut() {
            shift(&mut port.bounds.origin);
            shift(&mut port.anchor);
            shift(&mut port.label);
        }
        for edge in self.edges.values_mut() {
            edge.route
                .iter_mut()
                .chain(edge.label.iter_mut())
                .for_each(shift);
        }
        for labels in self.endpoint_labels.values_mut() {
            labels.iter_mut().flatten().for_each(shift);
        }
        for path in self.edge_curves.values_mut().flatten() {
            shift(&mut path.start);
            for segment in &mut path.segments {
                shift(&mut segment.control1);
                shift(&mut segment.control2);
                shift(&mut segment.end);
            }
        }
        for note in self.notes.values_mut() {
            shift(&mut note.bounds.origin);
            note.leader.iter_mut().for_each(shift);
        }
    }

    fn relationship_note(&self, id: OccurrenceId, label: Option<Rect>) -> Option<NoteTarget> {
        let edge = self.edges.get(&id)?;
        if let Some(paths) = self.edge_curves.get(&id).filter(|paths| paths.len() > 1) {
            let samples: Vec<_> = paths.iter().map(CubicPath::sample).collect();
            return NoteTarget::relationship_paths(id, samples.iter().map(Vec::as_slice), label);
        }
        NoteTarget::relationship(id, &edge.route, label)
    }
}

const PARALLEL_SHAFT_OFFSET: f64 = 2.0;
pub const LABEL_INSET: f64 = 10.0;
pub const INTERFACE_LABEL_GAP: f64 = 5.0;
pub const MAX_SOCKET_RADIUS: f64 = 8.0;
const ACTOR_ARM_LEVEL: f64 = 24.0 / 58.0;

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
        let parents: HashSet<_> = model
            .elements()
            .iter()
            .filter_map(|element| element.parent)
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
                        ElementKind::Package if parents.contains(&element.id) => LightTheme::GROUP,
                        ElementKind::Port(_) => LightTheme::ACCENT,
                        _ => LightTheme::ELEMENT,
                    },
                    fill_end: None,
                    fill_opacity: None,
                    transparent_fill: false,
                    transparent_stroke: false,
                    stroke_opacity: None,
                    stroke: LightTheme::LINE,
                    text: LightTheme::INK,
                    text_opacity: None,
                    font_size: if element.kind == ElementKind::Package {
                        LightTheme::GROUP_SIZE
                    } else {
                        LightTheme::LABEL_SIZE
                    },
                    font_name: None,
                    hyperlink: None,
                    wrap_width: 220.0,
                    minimum_width: 0.0,
                    stroke_width: 1.0,
                    dash: None,
                    corner_radius: None,
                    diagonal_corner: 0.0,
                    shadow: 0.0,
                    font_emphasis: (false, false),
                    package_shape: None,
                };
                let properties = presentation.and_then(|data| data.elements.get(&element.id));
                if let Some(properties) = properties {
                    style.hyperlink = properties.hyperlink_paint();
                    style.transparent_stroke = properties.has_transparent_stroke();
                    style.stroke_opacity = properties.stroke_alpha();
                    style.text_opacity = properties.text_alpha();
                    style.font_name = properties.font_name.as_ref().map(|name| name.value.clone());
                    style.wrap_width = properties
                        .wrap_width
                        .as_ref()
                        .map_or(style.wrap_width, |v| v.value);
                    style.minimum_width =
                        properties.minimum_width.as_ref().map_or(0.0, |v| v.value);
                    style.stroke_width = properties.stroke_width.as_ref().map_or(1.0, |v| v.value);
                    style.dash = properties.dash.as_ref().and_then(|v| v.value);
                    style.diagonal_corner =
                        properties.diagonal_corner.as_ref().map_or(0.0, |v| v.value);
                    style.shadow = properties.shadow.as_ref().map_or(0.0, |v| v.value);
                    style.corner_radius = properties.corner_radius.as_ref().map(|v| v.value);
                    style.font_emphasis = properties
                        .font_emphasis
                        .as_ref()
                        .map_or((false, false), |v| v.value);
                    style.package_shape = properties.package_shape.as_ref().map(|v| v.value);
                    style.transparent_fill = properties
                        .transparent_fill
                        .as_ref()
                        .is_some_and(|fill| fill.value)
                        || (style.package_shape.is_some()
                            && parents.contains(&element.id)
                            && properties.fill.is_none());
                    if let Some(value) = &properties.fill {
                        let [r, g, b] = value.value;
                        style.fill = Color(r, g, b);
                        style.fill_end = properties.fill_end;
                        style.fill_opacity = properties
                            .fill_opacity
                            .as_ref()
                            .map(|opacity| opacity.value);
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
                if matches!(element.kind, ElementKind::Port(_)) {
                    style.stroke_width = 1.5;
                    style.dash = None;
                    style.shadow = 0.0;
                    style.corner_radius = None;
                    style.diagonal_corner = 0.0;
                }
                let stereotype_size = properties.and_then(|style| style.stereotype_size.as_ref());
                let stereotype_text = properties.and_then(|style| style.stereotype_text.as_ref());
                let stereotype_opacity = if stereotype_text.is_some() {
                    properties
                        .and_then(|style| style.stereotype_text_opacity.as_ref())
                        .map(|value| value.value)
                } else {
                    style.text_opacity
                };
                let show_stereotype = presentation
                    .and_then(|data| data.show_stereotypes)
                    .unwrap_or(true);
                let roles = presentation
                    .and_then(|data| data.visible_roles.get(&element.id))
                    .unwrap_or(&element.roles);
                let stereotype = (show_stereotype
                    && !roles.is_empty()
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
                        roles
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
                let component_style = presentation
                    .and_then(|data| data.component_styles.get(&element.id))
                    .map_or(ComponentStyle::default(), |style| style.value);
                // Java uses the UML2 badge for an expanded UML1 container.
                let component_style =
                    if component_style == ComponentStyle::Uml1 && parents.contains(&element.id) {
                        ComponentStyle::Uml2
                    } else {
                        component_style
                    };
                ViewNode {
                    id,
                    parent,
                    kind: element.kind,
                    component_style,
                    side,
                    style,
                    stereotype,
                    stereotype_opacity,
                    label_alignment,
                    label_bands: label_bands.cloned(),
                    rich_label: presentation
                        .and_then(|data| data.rich_elements.get(&element.id))
                        .cloned(),
                    package_tab: (element.kind == ElementKind::Package
                        && !parents.contains(&element.id))
                    .then(|| {
                        element
                            .alias
                            .as_ref()
                            .filter(|alias| **alias != element.name)
                            .cloned()
                    })
                    .flatten(),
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
                let relation_style = presentation
                    .and_then(|data| data.relation_styles.get(&RelationId(index)))
                    .or(relation_style);
                let emphasis = relation_style.and_then(|style| style.font_emphasis.as_ref());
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
                    track: presentation
                        .and_then(|data| data.relation_tracks.get(&RelationId(index)))
                        .copied(),
                    id,
                    from: ids[&relation.from],
                    to: ids[&relation.to],
                    sockets: presentation
                        .and_then(|data| data.sockets.get(&RelationId(index)).copied())
                        .unwrap_or_default(),
                    hidden: relation.hidden,
                    no_rank: relation_style
                        .and_then(|style| style.no_rank.as_ref())
                        .is_some_and(|v| v.value),
                    kind: relation.kind,
                    label_background: relation_style
                        .and_then(|style| style.fill.as_ref())
                        .map(|fill| fill.value.into()),
                    transparent_stroke: relation_style
                        .is_some_and(|style| style.has_transparent_stroke()),
                    stroke_opacity: relation_style
                        .and_then(diagrs_core::ElementStyle::stroke_alpha),
                    head_opacity: relation_style.and_then(diagrs_core::ElementStyle::head_alpha),
                    transparent_head: relation_style
                        .is_some_and(|style| style.has_transparent_head()),
                    head_color: relation_style
                        .and_then(|style| style.head_color.as_ref())
                        .map(|color| color.value.into()),
                    parallel_colors: relation_style
                        .and_then(|style| style.parallel_colors.as_ref())
                        .map_or_else(Vec::new, |colors| colors.value.clone()),
                    parallel_opacities: relation_style
                        .and_then(|style| style.parallel_opacities.as_ref())
                        .map_or_else(Vec::new, |opacities| opacities.value.clone()),
                    stroke: relation_style
                        .and_then(|style| style.stroke.as_ref())
                        .map_or(LightTheme::LINE, |value| value.value.into()),
                    stroke_width: relation_style
                        .and_then(|style| style.stroke_width.as_ref())
                        .map_or(1.0, |value| value.value),
                    dash: relation_style.and_then(|style| style.dash.as_ref()?.value),
                    wrap_width: relation_style
                        .and_then(|style| style.wrap_width.as_ref())
                        .map_or(150.0, |v| v.value),
                    italic: emphasis.is_some_and(|v| v.value.1),
                    hyperlink: relation_style.and_then(diagrs_core::ElementStyle::hyperlink_paint),
                    font_name: relation_style
                        .and_then(|style| style.font_name.as_ref())
                        .map(|name| name.value.clone()),
                    text: relation_style
                        .and_then(|style| style.text.as_ref())
                        .map_or(LightTheme::INK, |value| value.value.into()),
                    text_opacity: relation_style.and_then(diagrs_core::ElementStyle::text_alpha),
                    font_size: relation_style
                        .and_then(|style| style.font_size.as_ref())
                        .map_or(LightTheme::EDGE_SIZE, |value| value.value),
                    bold: emphasis.is_some_and(|v| v.value.0)
                        || presentation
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
            conventional_layout: presentation.and_then(|data| data.conventional_layout.clone()),
            package_placement: presentation
                .into_iter()
                .flat_map(|data| &data.package_placement)
                .filter_map(|(id, settings)| {
                    Some((
                        *ids.get(id)?,
                        settings.map_near(|target| ids.get(target).copied()),
                    ))
                })
                .collect(),
            package_layout_diagnostics: presentation
                .map_or_else(Vec::new, |data| data.package_layout_diagnostics.clone()),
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
        let placement = placed.for_paint();
        let placed = placement.as_ref();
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
        let external_labels: HashMap<_, _> = measured
            .nodes
            .iter()
            .filter_map(|node| {
                node.glyph_size()?;
                let geometry = placed.nodes.get(&node.id)?;
                external_label_bounds(geometry, node).map(|bounds| (node.id, bounds))
            })
            .collect();
        let avoid_note_shafts = view.document.annotations.iter().any(|annotation| {
            annotation.kind == AnnotationKind::Note && !annotation.targets.is_empty()
        });
        let note_heading_ids: HashSet<_> = view
            .nodes
            .iter()
            .filter(|_| avoid_note_shafts)
            .filter_map(|node| node.parent)
            .collect();
        let mut note_headings = Vec::new();
        let mut symbol_outlines = HashMap::new();
        let symbols: HashMap<_, _> = view
            .nodes
            .iter()
            .filter_map(|node| match node.kind {
                ElementKind::Symbol(symbol) if node.style.package_shape.is_none() => {
                    Some((node.id, symbol))
                }
                _ => None,
            })
            .collect();
        for node in paint_order(&view.nodes) {
            if node.style.package_shape == Some(diagrs_core::PackageShape::Unpainted) {
                continue;
            }
            if let Some(geometry) = placed.nodes.get(&node.id) {
                let start = scene.items.len();
                let measured_node = measured_nodes.get(&node.id);
                if let Some(&symbol) = symbols.get(&node.id) {
                    symbol_outlines.insert(
                        node.id,
                        symbols::paint(&mut scene, node, symbol, geometry.bounds),
                    );
                } else if let Some(tab) = measured_node
                    .filter(|_| node.package_tab.is_some() || node.style.package_shape.is_some())
                    .and_then(|node| node.labels.first())
                {
                    symbol_outlines.insert(
                        node.id,
                        symbols::paint_package(&mut scene, node, geometry.bounds, tab.size),
                    );
                } else if measured_node.is_some_and(|node| node.interface_diameter.is_some()) {
                    draw_interface(&mut scene, node, geometry.bounds);
                } else if node.uses_component_tabs() {
                    symbol_outlines.insert(
                        node.id,
                        draw_component_tabs(&mut scene, node, geometry.bounds),
                    );
                } else {
                    draw_box(&mut scene, node, geometry.bounds);
                }
                if let Some(size) = measured_node.and_then(|measured| measured.component_symbol) {
                    draw_component_symbol(&mut scene, node, geometry.bounds, size);
                }
                style_outline(&mut scene.items[start..], &node.style);
                let link = view.association(node.id).and_then(|item| match item.model {
                    ModelObject::Element(id) => view.document.object_link(id),
                    _ => None,
                });
                if let Some(measured) = measured_node {
                    let label_surface = if measured.glyph_size().is_some() {
                        node.parent
                            .and_then(|id| fills.get(&id).copied())
                            .unwrap_or(view.canvas)
                    } else {
                        node.style.fill
                    };
                    for (index, (&origin, label)) in
                        geometry.labels.iter().zip(&measured.labels).enumerate()
                    {
                        let origin = if index == 0
                            && (node.package_tab.is_some()
                                || node
                                    .style
                                    .package_shape
                                    .is_some_and(diagrs_core::PackageShape::has_tab))
                        {
                            Point {
                                x: geometry.bounds.origin.x + LABEL_INSET,
                                ..origin
                            }
                        } else {
                            symbols
                                .get(&node.id)
                                .map_or(origin, |&symbol| {
                                    origin.offset(symbols::label_offset(symbol, measured.size))
                                })
                                .offset(symbols::package_label_offset(
                                    node.style.package_shape,
                                    measured.size,
                                ))
                        };
                        if note_heading_ids.contains(&node.id) {
                            note_headings.push(Rect {
                                origin,
                                size: label.size,
                            });
                        }
                        draw_label(&mut scene, node, origin, &label.content, label_surface);
                    }
                }
                if let Some(link) = link {
                    link_object(&mut scene, start, node.id, link);
                }
            }
        }
        let mut note_shafts = Vec::new();
        for edge in view.edges.iter().filter(|edge| !edge.hidden) {
            if let Some(geometry) = placed.edges.get(&edge.id) {
                let curves = placed
                    .edge_curves
                    .get(&edge.id)
                    .map_or(&[][..], Vec::as_slice);
                let mut route = Cow::Borrowed(geometry.route.as_slice());
                let last = route.len().saturating_sub(1);
                for (end, id, index, neighbor) in [
                    (0, edge.from, 0, 1),
                    (1, edge.to, last, last.saturating_sub(1)),
                ] {
                    if let (Some(outline), Some(node), Some(&tip), Some(adjacent)) = (
                        symbol_outlines.get(&id),
                        placed.nodes.get(&id),
                        geometry.route.get(index),
                        curve_neighbor(curves, end)
                            .or_else(|| geometry.route.get(neighbor).copied()),
                    ) {
                        if !curves.is_empty() && measured_nodes[&id].keeps_actor_anchor(node, tip) {
                            continue;
                        }
                        route.to_mut()[index] = if let Some(&symbol) = symbols.get(&id) {
                            symbols::attachment(symbol, node.bounds, outline, tip, adjacent)
                        } else {
                            symbols::outline_intersection(outline, tip, adjacent).unwrap_or(tip)
                        };
                    }
                }
                if curves.is_empty() {
                    if let Some(detour) = external_labels
                        .get(&edge.from)
                        .and_then(|label| label_detour(route.iter().copied(), *label))
                    {
                        route.to_mut().dedup();
                        route.to_mut().splice(1..1, detour);
                    }
                    if let Some(detour) = external_labels
                        .get(&edge.to)
                        .and_then(|label| label_detour(route.iter().rev().copied(), *label))
                    {
                        route.to_mut().dedup();
                        let end = route.len() - 1;
                        route.to_mut().splice(end..end, detour.into_iter().rev());
                    }
                }
                if avoid_note_shafts {
                    note_route_obstacles(&mut note_shafts, &route, curves, edge.stroke_width);
                }
                draw_edge(&mut scene, edge, &route, curves);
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
                            .filter(|node| node.glyph_size().is_some())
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
                .chain(note_headings)
                .collect();
            let symbol_notes: BTreeMap<_, _> = measured
                .notes
                .iter()
                .filter_map(|note| {
                    let geometry = placed.notes.get(&note.annotation)?;
                    let outline = symbol_outlines.get(&note.target)?;
                    let bounds = placed.nodes.get(&note.target)?.bounds;
                    let tip = *geometry.leader.first()?;
                    let next = geometry.leader.iter().position(|&point| point != tip)?;
                    let adjacent = geometry.leader[next];
                    let mut geometry = geometry.clone();
                    let intersection = || symbols::outline_intersection(outline, tip, adjacent);
                    let projected = if let Some(&symbol) = symbols.get(&note.target) {
                        symbols::attachment(symbol, bounds, outline, tip, adjacent)
                    } else {
                        intersection().unwrap_or(tip)
                    };
                    let horizontal = (tip.y - adjacent.y).abs() <= 1e-5;
                    if (horizontal && (tip.y - projected.y).abs() <= 1e-5)
                        || (!horizontal && (tip.x - projected.x).abs() <= 1e-5)
                    {
                        geometry.leader[0] = projected;
                    } else if let Some(aligned) = intersection() {
                        geometry.leader[0] = aligned;
                    } else {
                        // An open glyph can have no outline on this ray. Keep
                        // the correction inside the original glyph envelope.
                        let corner = if horizontal {
                            Point {
                                x: tip.x,
                                y: projected.y,
                            }
                        } else {
                            Point {
                                x: projected.x,
                                y: tip.y,
                            }
                        };
                        geometry.leader.splice(..next, [projected, corner, tip]);
                    }
                    Some((note.annotation, geometry))
                })
                .collect();
            annotate_with_note_anchors(
                &mut scene,
                &view.document.annotations,
                &measured.annotations,
                &obstacles,
                &note_shafts,
                |index| {
                    symbol_notes
                        .get(&index)
                        .or_else(|| placed.notes.get(&index))
                },
                |index, annotation| {
                    if let Some(&id) = view.document.relationship_notes.get(&index) {
                        return Some(view.occurrences().find_map(|(occurrence, association)| {
                            if association.model != ModelObject::Relation(RelationId(id)) {
                                return None;
                            }
                            let edge = placed.edges.get(&occurrence)?;
                            let label = edge.label.zip(edge_labels.get(&occurrence)).map(
                                |(origin, text)| Rect {
                                    origin,
                                    size: text.size,
                                },
                            );
                            placed.relationship_note(occurrence, label).map(Into::into)
                        }));
                    }
                    let mut separate = annotation.targets.len() > 1;
                    let mut tapered = false;
                    NoteTarget::from_targets(annotation, |id| {
                        let occurrence =
                            view.occurrences().find_map(|(occurrence, association)| {
                                (association.model == ModelObject::Element(id))
                                    .then_some(occurrence)
                            })?;
                        let mut bounds = occupied_bounds(occurrence)?;
                        separate |= note_heading_ids.contains(&occurrence);
                        tapered = view.nodes.iter().any(|node| {
                            node.id == occurrence
                                && matches!(
                                    node.kind,
                                    ElementKind::Component | ElementKind::Package
                                )
                        });
                        if let (Some(outline), Some(node)) = (
                            symbol_outlines.get(&occurrence),
                            placed.nodes.get(&occurrence),
                        ) {
                            if bounds == node.bounds {
                                bounds = symbols::note_anchor(
                                    symbols.get(&occurrence).copied(),
                                    bounds,
                                    outline,
                                    &annotation.placement,
                                );
                            }
                        }
                        Some(NoteTarget { occurrence, bounds })
                    })
                    .map(|anchor| {
                        anchor.map(|anchor| {
                            if separate {
                                NoteAnchor::with_dashed_leader(anchor)
                            } else if tapered {
                                NoteAnchor::with_tapered_callout(anchor)
                            } else {
                                anchor
                            }
                        })
                    })
                },
            );
        }
        LightTheme::styled_canvas(&mut scene, view.canvas, &view.document.canvas_decoration);
        scene
    }
}

fn note_route_obstacles(
    obstacles: &mut Vec<Rect>,
    route: &[Point],
    curves: &[CubicPath],
    stroke: f64,
) {
    let padding = stroke / 2.0 + 1.0;
    let mut add_shafts = |points: &[Point]| {
        for pair in points.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            // Subdivide long diagonals so their bounds leave room on either side.
            let steps = if a.x == b.x || a.y == b.y {
                1
            } else {
                ((a.x - b.x).abs().max((a.y - b.y).abs()) / 12.0).ceil() as usize
            };
            for step in 0..steps {
                let at = |i| {
                    let fraction = i as f64 / steps as f64;
                    Point {
                        x: a.x + (b.x - a.x) * fraction,
                        y: a.y + (b.y - a.y) * fraction,
                    }
                };
                let [a, b] = [at(step), at(step + 1)];
                obstacles.push(Rect {
                    origin: Point {
                        x: a.x.min(b.x) - padding,
                        y: a.y.min(b.y) - padding,
                    },
                    size: Size {
                        width: (a.x - b.x).abs() + 2.0 * padding,
                        height: (a.y - b.y).abs() + 2.0 * padding,
                    },
                });
            }
        }
    };
    if curves.is_empty() {
        add_shafts(route);
    } else {
        for path in curves {
            add_shafts(&path.sample());
        }
    }
}

fn external_label_bounds(geometry: &PlacedNode, node: &MeasuredNode) -> Option<Rect> {
    geometry
        .labels
        .iter()
        .zip(&node.labels)
        .map(|(origin, label)| Rect {
            origin: *origin,
            size: label.size,
        })
        .reduce(|a, b| {
            let origin = Point {
                x: a.origin.x.min(b.origin.x),
                y: a.origin.y.min(b.origin.y),
            };
            let right = (a.origin.x + a.size.width).max(b.origin.x + b.size.width);
            let bottom = (a.origin.y + a.size.height).max(b.origin.y + b.size.height);
            Rect {
                origin,
                size: Size {
                    width: right - origin.x,
                    height: bottom - origin.y,
                },
            }
        })
}

/// A bottom-exiting stem can cross the glyph's own external text even though
/// ELK reserves the label envelope. Bend the painted stem around that envelope
/// and rejoin the original segment before its first bend.
fn label_detour(mut points: impl Iterator<Item = Point>, label: Rect) -> Option<[Point; 4]> {
    let tip = points.next()?;
    let adjacent = points.find(|point| *point != tip)?;
    let left = label.origin.x;
    let right = left + label.size.width;
    let bottom = label.origin.y + label.size.height;
    let gap = 2.0;
    if tip.y >= label.origin.y || adjacent.y <= bottom + gap {
        return None;
    }
    let x_at = |y| tip.x + (adjacent.x - tip.x) * (y - tip.y) / (adjacent.y - tip.y);
    let x_top = x_at(label.origin.y);
    let x_bottom = x_at(bottom);
    if x_top.max(x_bottom) < left - gap || x_top.min(x_bottom) > right + gap {
        return None;
    }
    let before = f64::midpoint(tip.y, label.origin.y);
    let after = bottom + gap;
    let x = if f64::midpoint(x_top, x_bottom) < f64::midpoint(left, right) {
        left - gap
    } else {
        right + gap
    };
    Some([
        Point {
            x: x_at(before),
            y: before,
        },
        Point { x, y: before },
        Point { x, y: after },
        Point {
            x: x_at(after),
            y: after,
        },
    ])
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
        let parents: HashSet<_> = view.nodes.iter().filter_map(|node| node.parent).collect();
        let mut result = MeasuredGraph {
            package_placement: view.package_placement.clone(),
            package_layout_diagnostics: view.package_layout_diagnostics.clone(),
            node_appearance: view
                .nodes
                .iter()
                .map(|node| {
                    let has_link = view.association(node.id).is_some_and(|association| {
                        match association.model {
                            ModelObject::Element(id) => view.document.object_link(id).is_some(),
                            ModelObject::Relation(_) => false,
                        }
                    });
                    (
                        node.id,
                        NodeAppearance {
                            kind: node.kind,
                            style: node.style.clone(),
                            label: node.labels.join("\n"),
                            has_rich_label: node.rich_label.is_some(),
                            has_link,
                        },
                    )
                })
                .collect(),
            edge_appearance: view
                .edges
                .iter()
                .filter(|edge| !edge.hidden)
                .map(|edge| {
                    (
                        edge.id,
                        EdgeAppearance {
                            kind: edge.kind,
                            label: edge.label.clone(),
                            stroke: edge.stroke,
                            stroke_width: edge.stroke_width,
                            stroke_opacity: edge.stroke_opacity,
                            transparent_stroke: edge.transparent_stroke,
                            head_visible: !edge.transparent_head
                                && edge.head_opacity != Some(0)
                                && (!edge.transparent_stroke || edge.head_color.is_some()),
                            has_parallel_shaft: edge.parallel_colors.iter().enumerate().any(
                                |(index, _)| {
                                    edge.parallel_opacities.get(index).copied().flatten() != Some(0)
                                },
                            ),
                            dash: edge.dash,
                            text: edge.text,
                            font_name: edge.font_name.clone(),
                            italic: edge.italic,
                        },
                    )
                })
                .collect(),
            orientation: view.orientation.clone(),
            default_direction: view.default_direction,
            conventional_layout: view.conventional_layout.clone(),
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
        result.notes = view
            .document
            .annotations
            .iter()
            .enumerate()
            .filter_map(|(index, annotation)| {
                if annotation.kind != AnnotationKind::Note {
                    return None;
                }
                let [target] = annotation.targets.as_slice() else {
                    return None;
                };
                let side = match annotation.placement.as_str() {
                    "left" => Side::West,
                    "right" => Side::East,
                    "top" => Side::North,
                    "bottom" => Side::South,
                    _ => return None,
                };
                let target = view
                    .nodes
                    .iter()
                    .find(|node| {
                        node.side.is_none()
                            && view
                                .association(node.id)
                                .is_some_and(|entry| entry.model == ModelObject::Element(*target))
                    })?
                    .id;
                Some(MeasuredNote {
                    annotation: index,
                    target,
                    side,
                    size: result.annotations[index].note_size(),
                })
            })
            .collect();
        if !view.document.relationship_notes.is_empty() {
            let relations: HashMap<_, _> = view
                .edges
                .iter()
                .filter(|edge| !edge.hidden)
                .filter_map(|edge| match view.association(edge.id)?.model {
                    ModelObject::Relation(id) => Some((id.0, edge.id)),
                    _ => None,
                })
                .collect();
            result.relation_notes = view
                .document
                .annotations
                .iter()
                .enumerate()
                .filter_map(|(index, annotation)| {
                    if annotation.kind != AnnotationKind::Note || annotation.suppressed {
                        return None;
                    }
                    let target = relations.get(view.document.relationship_notes.get(&index)?)?;
                    let side = match annotation.placement.as_str() {
                        "left" => Side::West,
                        "right" | "" => Side::East,
                        "top" => Side::North,
                        "bottom" => Side::South,
                        _ => return None,
                    };
                    Some(MeasuredNote {
                        annotation: index,
                        target: *target,
                        side,
                        size: result.annotations[index].note_size(),
                    })
                })
                .collect();
        }
        for node in &view.nodes {
            let width = widths
                .get(&node.id)
                .copied()
                .unwrap_or(node.style.wrap_width);
            let bold_name = node.style.package_shape.is_some() && node.package_tab.is_none();
            let measure_text = |text: &str, size, bold, italic| {
                let mut measured = self
                    .font
                    .for_run(node.style.font_name.as_deref(), text)
                    .measure_styled(
                        text,
                        size,
                        width,
                        bold || node.style.font_emphasis.0,
                        italic || node.style.font_emphasis.1,
                    );
                measured.align_lines(node.label_alignment);
                measured.with_foreground_opacity(node.style.text_opacity)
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
                !plain && (node.style.hyperlink.is_some() || artwork || node.label_bands.is_none() || !legacy_bands(document))
            });
            let mut labels: Vec<MeasuredLabel> = if let Some(document) = rich {
                vec![self
                    .font
                    .measure_rich_aligned(
                        document,
                        node.style.font_size,
                        width,
                        &TextStyle {
                            font: node.style.font_name.clone(),
                            hyperlink: node.style.hyperlink,
                            bold: Some(bold_name || node.style.font_emphasis.0),
                            italic: Some(node.style.font_emphasis.1),
                            ..TextStyle::default()
                        },
                        &view.document.sprites,
                        match node.label_alignment {
                            LabelAlignment::Left => TextAlign::Left,
                            LabelAlignment::Center => TextAlign::Center,
                            LabelAlignment::Right => TextAlign::Right,
                        },
                    )
                    .with_foreground_opacity(node.style.text_opacity)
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
                                    measure_text(
                                        text,
                                        size,
                                        *bold || bold_name && index == 0,
                                        *italic,
                                    )
                                    .into()
                                } else {
                                    inline_sprite::measure(
                                        text,
                                        sprites,
                                        &view.document.sprites,
                                        width,
                                        node.label_alignment,
                                        |run, width| {
                                            self.font
                                                .measure_styled(
                                                    run,
                                                    size,
                                                    width,
                                                    *bold || bold_name && index == 0,
                                                    *italic,
                                                )
                                                .with_foreground_opacity(node.style.text_opacity)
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
                            None => measure_text(
                                text,
                                node.style.font_size,
                                bold_name && index == 0,
                                false,
                            )
                            .into(),
                        }
                    })
                    .collect()
            };
            if let Some((text, size, color)) = &node.stereotype {
                let text = measure_text(text, *size, false, true)
                    .with_foreground_opacity(node.stereotype_opacity);
                labels.insert(
                    usize::from(bold_name && !labels.is_empty()),
                    MeasuredLabel {
                        size: text.size,
                        content: LabelContent::Text(text, Some(*color)),
                    },
                );
            }
            if let Some(tab) = &node.package_tab {
                let text = measure_text(tab, node.style.font_size, true, false);
                labels.insert(0, text.into());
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
                let component_symbol = (node.kind == ElementKind::Component
                    && node.component_style == ComponentStyle::Uml2)
                    .then_some(COMPONENT_SYMBOL);
                // The pinned glyphs are defined relative to the 14 px label
                // baseline. Authored font sizing scales the glyph with its text.
                let scale = node.style.font_size / LightTheme::LABEL_SIZE;
                let interface_diameter = match node.kind {
                    ElementKind::Interface | ElementKind::Symbol(Symbol::Circle) => {
                        Some(16.0 * scale)
                    }
                    ElementKind::Symbol(Symbol::Control | Symbol::Entity) => Some(24.0 * scale),
                    _ => None,
                };
                let external_glyph = match node.kind {
                    ElementKind::Symbol(Symbol::Actor | Symbol::ActorBusiness) => Some(Size {
                        width: 26.0 * scale,
                        height: 58.0 * scale,
                    }),
                    ElementKind::Symbol(Symbol::Boundary) => Some(Size {
                        width: 41.0 * scale,
                        height: 24.0 * scale,
                    }),
                    _ => None,
                };
                let mut measured = MeasuredNode {
                    id: node.id,
                    parent: node.parent,
                    size: Size::default(),
                    labels,
                    label_alignment: node.label_alignment,
                    label_left_inset: LABEL_INSET + node.component_tab_inset(),
                    component_symbol,
                    interface_diameter,
                    external_glyph,
                    caption_anchor: matches!(
                        node.kind,
                        ElementKind::Symbol(Symbol::Actor | Symbol::ActorBusiness)
                    ),
                };
                let label = measured.label_size();
                measured.size = if let Some(glyph) = measured.glyph_size() {
                    Size {
                        width: label.width.max(glyph.width),
                        height: glyph.height + INTERFACE_LABEL_GAP + label.height,
                    }
                } else {
                    Size {
                        width: label.width
                            + measured.label_left_inset
                            + measured.label_right_inset(),
                        height: measured.header_height() + 2.0 * LABEL_INSET,
                    }
                };
                if node.style.package_shape.is_none() {
                    if let ElementKind::Symbol(symbol) = node.kind {
                        symbols::padding(symbol, &mut measured.size);
                    }
                }
                if node.package_tab.is_some() && node.style.package_shape.is_none() {
                    measured.size.width += 8.0;
                }
                symbols::package_padding(node.style.package_shape, &mut measured.size);
                measured.size.width = measured.size.width.max(node.style.minimum_width);
                let tab = node.package_tab.is_some()
                    || node
                        .style
                        .package_shape
                        .is_some_and(diagrs_core::PackageShape::has_tab);
                if parents.contains(&node.id)
                    && !matches!(node.kind, ElementKind::Symbol(_))
                    && !matches!(
                        node.style.package_shape,
                        Some(
                            diagrs_core::PackageShape::Node
                                | diagrs_core::PackageShape::Cloud
                                | diagrs_core::PackageShape::Database
                        )
                    )
                    && (!tab
                        || (measured.label_left_inset == LABEL_INSET
                            && measured.label_alignment == LabelAlignment::Left))
                {
                    result.unshifted_headings.insert(node.id);
                }
                result.nodes.push(measured);
            }
        }
        group_nodes(&mut result.nodes, view.group_base, &view.groups);
        result.edge_shaft_extents = view
            .edges
            .iter()
            .filter_map(|edge| {
                let extent = edge.stroke_width / 2.0
                    + PARALLEL_SHAFT_OFFSET * edge.parallel_colors.len() as f64;
                (extent > 1.5).then_some((edge.id, extent))
            })
            .collect();
        result.edges = view
            .edges
            .iter()
            .map(|edge| MeasuredEdge {
                id: edge.id,
                from: edge.from,
                to: edge.to,
                hidden: edge.hidden,
                no_rank: edge.no_rank,
                direction: edge.direction.clone(),
                track: edge.track,
                label: (!edge.hidden)
                    .then(|| {
                        let width = widths.get(&edge.id).copied().unwrap_or(edge.wrap_width);
                        let label = if let Some(document) = &edge.rich_label {
                            Some(self.font.measure_rich(
                                document,
                                edge.font_size,
                                width,
                                &TextStyle {
                                    font: edge.font_name.clone(),
                                    hyperlink: edge.hyperlink,
                                    bold: Some(edge.bold),
                                    italic: Some(edge.italic),
                                    ..TextStyle::default()
                                },
                                &view.document.sprites,
                            ))
                        } else {
                            edge.label.as_ref().map(|label| {
                                self.font
                                    .for_run(edge.font_name.as_deref(), label)
                                    .measure_styled(
                                        label,
                                        edge.font_size,
                                        width,
                                        edge.bold,
                                        edge.italic,
                                    )
                            })
                        };
                        label.map(|label| label.with_foreground_opacity(edge.text_opacity))
                    })
                    .flatten(),
            })
            .collect();
        if view.conventional_layout.is_some() {
            let connected: HashSet<_> = result
                .edges
                .iter()
                .flat_map(|edge| [edge.from, edge.to])
                .collect();
            let parents: HashSet<_> = result.nodes.iter().filter_map(|node| node.parent).collect();
            let packages: HashSet<_> = view
                .nodes
                .iter()
                .filter(|node| node.kind == ElementKind::Package)
                .map(|node| node.id)
                .collect();
            let mut islands: BTreeMap<_, Vec<_>> = BTreeMap::new();
            for node in &result.nodes {
                if node.parent.is_some()
                    && !connected.contains(&node.id)
                    && !parents.contains(&node.id)
                    && packages.contains(&node.id)
                {
                    islands.entry(node.parent).or_default().push(node.id);
                }
            }
            result.placement_links = pack_islands(islands);
        }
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
const COMPONENT_TAB_OVERHANG: f64 = 5.0;

impl ViewNode {
    fn uses_component_tabs(&self) -> bool {
        self.kind == ElementKind::Component && self.component_style == ComponentStyle::Uml1
    }

    fn component_tab_inset(&self) -> f64 {
        if self.uses_component_tabs() {
            COMPONENT_TAB_OVERHANG
        } else {
            0.0
        }
    }
}

fn draw_component_tabs(scene: &mut Scene, node: &ViewNode, bounds: Rect) -> Vec<PathCommand> {
    let body = Rect {
        origin: bounds.origin.offset(Point {
            x: COMPONENT_TAB_OVERHANG,
            y: 0.0,
        }),
        size: Size {
            width: bounds.size.width - COMPONENT_TAB_OVERHANG,
            height: bounds.size.height,
        },
    };
    draw_box(scene, node, body);
    let outline = |rect| {
        let Paint::Path { commands, .. } = Paint::frame(rect, 0.0, None, node.style.stroke) else {
            unreachable!("frame path")
        };
        commands
    };
    let mut contours = outline(body);
    let tab_height = 5.0;
    for y in [5.0, bounds.size.height - 10.0] {
        let tab = Rect {
            origin: bounds.origin.offset(Point { x: 0.0, y }),
            size: Size {
                width: 2.0 * COMPONENT_TAB_OVERHANG,
                height: tab_height,
            },
        };
        draw_box(scene, node, tab);
        contours.extend(outline(tab));
    }
    contours
}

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
            fill: node.style.surface_fill(),
            stroke: Some(node.style.stroke),
        }
        .with_fill_opacity(node.style.fill_opacity),
    });
}

fn style_outline(items: &mut [Item], style: &Style) {
    for item in items {
        if style.transparent_stroke {
            item.paint.clear_stroke();
        } else if let Some(opacity) = style.stroke_opacity {
            item.paint.set_stroke_opacity(opacity);
        }
    }
}

fn draw_box(scene: &mut Scene, node: &ViewNode, bounds: Rect) {
    scene.items.push(
        Item {
            occurrence: Some(node.id),
            paint: if node.style.transparent_fill
                || node.style.corner_radius.is_some_and(|radius| radius > 0.0)
                || node.style.diagonal_corner > 0.0
                || node.style.stroke_width != 1.0
                || node.style.dash.is_some()
            {
                let frame = if node.style.diagonal_corner > 0.0 {
                    Paint::chamfered_frame(
                        bounds,
                        node.style.diagonal_corner,
                        None,
                        node.style.stroke,
                    )
                } else {
                    Paint::frame(
                        bounds,
                        node.style.corner_radius.unwrap_or(0.0),
                        None,
                        node.style.stroke,
                    )
                };
                let Paint::Path { commands, .. } = frame else {
                    unreachable!("frame path")
                };
                Paint::patterned_path(
                    commands,
                    node.style.surface_fill(),
                    node.style.fill_end,
                    Some(node.style.stroke),
                    node.style.stroke_width,
                    node.style.dash,
                )
            } else if let Some(end) = node.style.fill_end {
                Paint::gradient_box(bounds, node.style.fill, end, Some(node.style.stroke))
            } else {
                Paint::Box {
                    bounds,
                    fill: node.style.fill,
                    stroke: node.style.stroke,
                }
            }
            .with_transparent_stroke(node.style.transparent_stroke)
            .with_stroke_opacity(node.style.stroke_opacity)
            .with_fill_opacity(node.style.fill_opacity),
        }
        .with_shadow(node.style.shadow),
    );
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

fn draw_edge(scene: &mut Scene, edge: &ViewEdge, route: &[Point], curves: &[CubicPath]) {
    let Some((&start, rest)) = route.split_first() else {
        return;
    };
    let start_points = || {
        std::iter::once(start)
            .chain(curve_neighbor(curves, 0))
            .chain(rest.iter().copied())
    };
    let end = route.last().copied().unwrap_or(start);
    let end_points = || {
        std::iter::once(end)
            .chain(curve_neighbor(curves, 1))
            .chain(route.iter().rev().skip(1).copied())
    };
    let from = edge.sockets.from.then(|| socket(start_points())).flatten();
    let to = edge.sockets.to.then(|| socket(end_points())).flatten();
    let shaft_start = from.as_ref().map_or(start, |(stem, _)| *stem);
    let shaft_end = to.as_ref().map_or(end, |(stem, _)| *stem);
    let mut commands = if curves.is_empty() {
        std::iter::once(PathCommand::Move(shaft_start))
            .chain(rest.iter().enumerate().map(|(index, &point)| {
                PathCommand::Line(if index + 1 == rest.len() {
                    shaft_end
                } else {
                    point
                })
            }))
            .collect()
    } else {
        curve_commands(curves, shaft_start, shaft_end)
    };
    let parallel_route = (!edge.parallel_colors.is_empty()).then(|| commands.clone());
    let mut heads = Vec::new();
    let paint_head =
        !edge.transparent_head && (!edge.transparent_stroke || edge.head_color.is_some());
    if paint_head
        && matches!(
            edge.kind,
            RelationKind::Dependency | RelationKind::Bidirectional
        )
    {
        arrow(&mut heads, end_points());
    }
    if paint_head && edge.kind == RelationKind::Bidirectional {
        arrow(&mut heads, start_points());
    }
    let head_color = edge.head_color.unwrap_or(edge.stroke);
    if !edge.transparent_stroke
        && edge.dash.is_none()
        && head_color == edge.stroke
        && edge.stroke_opacity == edge.head_opacity
    {
        commands.append(&mut heads);
    }
    if !edge.transparent_stroke {
        let sockets = from.into_iter().chain(to).flat_map(|(_, arc)| arc);
        if edge.dash.is_some() {
            scene.items.push(Item {
                occurrence: Some(edge.id),
                paint: Paint::patterned_path(
                    commands,
                    None,
                    None,
                    Some(edge.stroke),
                    edge.stroke_width,
                    edge.dash,
                )
                .with_stroke_opacity(edge.stroke_opacity),
            });
            let sockets: Vec<_> = sockets.collect();
            if !sockets.is_empty() {
                scene.items.push(Item {
                    occurrence: Some(edge.id),
                    paint: Paint::styled_path(
                        sockets,
                        None,
                        None,
                        Some(edge.stroke),
                        edge.stroke_width,
                    )
                    .with_stroke_opacity(edge.stroke_opacity),
                });
            }
        } else {
            commands.extend(sockets);
            scene.items.push(Item {
                occurrence: Some(edge.id),
                paint: Paint::styled_path(
                    commands,
                    None,
                    None,
                    Some(edge.stroke),
                    edge.stroke_width,
                )
                .with_stroke_opacity(edge.stroke_opacity),
            });
        }
    }
    if !heads.is_empty() {
        scene.items.push(Item {
            occurrence: Some(edge.id),
            paint: Paint::styled_path(heads, None, None, Some(head_color), edge.stroke_width)
                .with_stroke_opacity(edge.head_opacity),
        });
    }
    if let Some(commands) = parallel_route {
        paint_parallel_shafts(
            scene,
            edge.id,
            &commands,
            &edge.parallel_colors,
            &edge.parallel_opacities,
            edge.stroke_width,
            edge.dash,
        );
    }
}

fn paint_parallel_shafts(
    scene: &mut Scene,
    occurrence: OccurrenceId,
    commands: &[PathCommand],
    colors: &[[u8; 3]],
    opacities: &[Option<u8>],
    width: f64,
    dash: Option<diagrs_core::DashPattern>,
) {
    for (index, &color) in colors.iter().enumerate() {
        let shift = PARALLEL_SHAFT_OFFSET * (index + 1) as f64;
        scene.items.push(Item {
            occurrence: Some(occurrence),
            paint: Paint::Group {
                offset: Point { x: shift, y: shift },
                clip: None,
                items: vec![Item {
                    occurrence: Some(occurrence),
                    paint: Paint::patterned_path(
                        commands.to_vec(),
                        None,
                        None,
                        Some(color.into()),
                        width,
                        dash,
                    )
                    .with_stroke_opacity(opacities.get(index).copied().flatten()),
                }],
            },
        });
    }
}

/// A half circle opens toward the interface. The stem ends on the arc.
fn socket(mut points: impl Iterator<Item = Point>) -> Option<(Point, [PathCommand; 3])> {
    let tip = points.next()?;
    let previous = points.find(|point| *point != tip)?;
    let dx = previous.x - tip.x;
    let dy = previous.y - tip.y;
    let length = dx.hypot(dy);
    let u = dx / length;
    let v = dy / length;
    let radius = MAX_SOCKET_RADIUS.min(length);
    let p = |along: f64, across: f64| Point {
        x: tip.x + radius * (along * u - across * v),
        y: tip.y + radius * (along * v + across * u),
    };
    let k = 0.5522847498307936;
    let stem = p(1.0, 0.0);
    Some((
        stem,
        [
            PathCommand::Move(p(0.0, -1.0)),
            PathCommand::Cubic(p(k, -1.0), p(1.0, -k), stem),
            PathCommand::Cubic(p(1.0, k), p(k, 1.0), p(0.0, 1.0)),
        ],
    ))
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
    for edge in view
        .edges
        .iter()
        .filter(|edge| !edge.hidden && !edge.transparent_stroke)
    {
        if placed.edge_curves.contains_key(&edge.id) {
            continue;
        }
        let Some(geometry) = placed.edges.get(&edge.id) else {
            continue;
        };
        if placed.ports.contains_key(&edge.from) {
            stems.entry(edge.from).or_default().push((
                geometry.route.clone(),
                edge.stroke,
                edge.stroke_opacity,
            ));
        }
        if placed.ports.contains_key(&edge.to) {
            stems.entry(edge.to).or_default().push((
                geometry.route.iter().rev().copied().collect(),
                edge.stroke,
                edge.stroke_opacity,
            ));
        }
    }
    for (id, routes) in stems {
        let port = &placed.ports[&id];
        let clearance = port.bounds.size.width.max(port.bounds.size.height) / 2.0 + JUNCTION_RADIUS;
        let mut drawn = Vec::new();
        for (index, (left, color, opacity)) in routes.iter().enumerate() {
            for (right, _, _) in &routes[..index] {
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
                            }
                            .with_fill_opacity(*opacity),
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
