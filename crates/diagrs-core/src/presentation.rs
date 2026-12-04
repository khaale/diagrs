use crate::{ExpansionSpan, Origin, SourceSpan};

/// A source-linked style declaration in cascade order.
#[derive(Clone, Debug)]
pub struct StyleProperty {
    pub selectors: Vec<String>,
    pub name: String,
    pub value: String,
    pub origin: Origin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Styled<T> {
    pub value: T,
    pub origin: Origin,
}

/// Visible and empty lengths of a repeating stroke, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DashPattern {
    pub ink: f64,
    pub gap: f64,
}

impl DashPattern {
    pub const DASHED: Self = Self { ink: 7.0, gap: 7.0 };
    pub const DOTTED: Self = Self { ink: 1.0, gap: 3.0 };
    pub const SEQUENCE: Self = Self { ink: 2.0, gap: 2.0 };
}

/// Color of an authored connector stroke, including its optional alpha channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StrokeColor {
    pub rgb: [u8; 3],
    pub opacity: Option<u8>,
}

/// One independently styled stroke and head on a parallel Activity arrow.
#[derive(Clone, Copy, Debug)]
pub struct ConnectorTrack {
    pub color: Option<[u8; 3]>,
    pub dash: Option<Option<DashPattern>>,
    pub width: Option<f64>,
    pub hidden: bool,
}

/// The visible enclosure of a package. Containment belongs to the family model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageShape {
    Folder,
    Frame,
    Rectangle,
    Node,
    Cloud,
    Database,
    Card,
    Unpainted,
}

impl PackageShape {
    pub fn has_tab(self) -> bool {
        matches!(self, Self::Folder | Self::Frame)
    }
}

/// Direction from the first to the second color of a two-stop fill.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GradientDirection {
    Down,
    Right,
    DownRight,
    UpRight,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GradientStop {
    pub color: [u8; 3],
    pub direction: GradientDirection,
    pub opacity: Option<u8>,
}

/// Additional source-authored paint of the complete diagram surface.
#[derive(Clone, Debug, Default)]
pub struct CanvasDecoration {
    pub gradient: Option<GradientStop>,
    pub transparent: Option<Styled<bool>>,
    pub opacity: Option<Styled<u8>>,
}

/// Insets with the same clockwise order as PlantUML's style declarations.
#[derive(Clone, Copy, Debug, Default)]
pub struct Insets {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

/// Effective source-authored properties, with one winning declaration per property.
#[derive(Clone, Debug, Default)]
pub struct ElementStyle {
    pub fill: Option<Styled<[u8; 3]>>,
    pub transparent_fill: Option<Styled<bool>>,
    pub fill_opacity: Option<Styled<u8>>,
    /// End color and direction of a gradient whose initial color and origin are in `fill`.
    pub fill_end: Option<GradientStop>,
    pub stroke: Option<Styled<[u8; 3]>>,
    pub stroke_opacity: Option<Styled<u8>>,
    pub transparent_stroke: Option<Styled<bool>>,
    pub head_color: Option<Styled<[u8; 3]>>,
    pub head_opacity: Option<Styled<u8>>,
    pub transparent_head: Option<Styled<bool>>,
    pub parallel_colors: Option<Styled<Vec<[u8; 3]>>>,
    pub parallel_opacities: Option<Styled<Vec<Option<u8>>>>,
    pub activity_tracks: Option<Styled<Vec<ConnectorTrack>>>,
    pub activity_track_opacities: Option<Styled<Vec<Option<u8>>>>,
    pub activity_track_gap: Option<Styled<u16>>,
    pub stroke_width: Option<Styled<f64>>,
    pub dash: Option<Styled<Option<DashPattern>>>,
    pub hidden: Option<Styled<bool>>,
    pub no_rank: Option<Styled<bool>>,
    pub wrap_width: Option<Styled<f64>>,
    pub minimum_width: Option<Styled<f64>>,
    pub font_emphasis: Option<Styled<(bool, bool)>>,
    pub package_shape: Option<Styled<PackageShape>>,
    pub text: Option<Styled<[u8; 3]>>,
    pub text_opacity: Option<Styled<u8>>,
    pub font_size: Option<Styled<f64>>,
    pub font_name: Option<Styled<String>>,
    pub show_stereotype: Option<Styled<bool>>,
    pub padding: Option<Styled<Insets>>,
    pub margin: Option<Styled<Insets>>,
    pub diagonal_corner: Option<Styled<f64>>,
    pub shadow: Option<Styled<f64>>,
    pub horizontal_alignment: Option<Styled<crate::rich_text::TextAlign>>,
    pub default_alignment: Option<Styled<crate::rich_text::TextAlign>>,
    pub corner_radius: Option<Styled<f64>>,
    pub hyperlink_color: Option<Styled<[u8; 3]>>,
    pub hyperlink_opacity: Option<Styled<u8>>,
    pub hyperlink_underline_width: Option<Styled<f64>>,
    pub hyperlink_underline_dash: Option<Styled<Option<DashPattern>>>,
    pub stereotype_text: Option<Styled<[u8; 3]>>,
    pub stereotype_text_opacity: Option<Styled<u8>>,
    pub stereotype_size: Option<Styled<f64>>,
}

impl ElementStyle {
    pub fn has_transparent_stroke(&self) -> bool {
        self.transparent_stroke.as_ref().is_some_and(|v| v.value)
            || self.stroke_opacity.as_ref().is_some_and(|v| v.value == 0)
    }

    pub fn has_transparent_head(&self) -> bool {
        self.transparent_head.as_ref().is_some_and(|v| v.value)
            || self.head_opacity.as_ref().is_some_and(|v| v.value == 0)
    }

    pub fn stroke_alpha(&self) -> Option<u8> {
        self.stroke_opacity.as_ref().map(|v| v.value)
    }

    pub fn text_alpha(&self) -> Option<u8> {
        self.text_opacity.as_ref().map(|v| v.value)
    }

    pub fn head_alpha(&self) -> Option<u8> {
        if self.head_color.is_some() {
            self.head_opacity.as_ref().map(|v| v.value)
        } else {
            self.stroke_alpha()
        }
    }

    pub fn line_alignment(&self) -> Option<crate::rich_text::TextAlign> {
        self.default_alignment
            .as_ref()
            .or(self.horizontal_alignment.as_ref())
            .map(|v| v.value)
    }

    pub fn hyperlink_paint(&self) -> Option<crate::rich_text::HyperlinkPaint> {
        (self.hyperlink_color.is_some()
            || self.hyperlink_underline_width.is_some()
            || self.hyperlink_underline_dash.is_some())
        .then(|| crate::rich_text::HyperlinkPaint {
            color: self
                .hyperlink_color
                .as_ref()
                .map_or([0, 0, 255], |color| color.value),
            opacity: self.hyperlink_opacity.as_ref().map(|value| value.value),
            underline_width: self
                .hyperlink_underline_width
                .as_ref()
                .map_or(1.0, |width| width.value),
            underline_dash: self
                .hyperlink_underline_dash
                .as_ref()
                .and_then(|dash| dash.value),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AnnotationKind {
    Title,
    Caption,
    Header,
    Footer,
    Legend,
    Note,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoteShape {
    #[default]
    Default,
    Rectangle,
    Hexagon,
    /// A note body with a folded top-right corner, independent of its attachment.
    Folded,
}

/// Authored text and its resolved family-local targets.
#[derive(Clone, Debug)]
pub struct Annotation<Id> {
    pub kind: AnnotationKind,
    pub placement: String,
    pub targets: Vec<Id>,
    /// An attached note whose body is placed without a leader.
    pub without_leader: bool,
    pub note_shape: NoteShape,
    /// Optional name authored on a standalone note.
    pub note_alias: Option<String>,
    /// The authored note is retained even when its host suppresses its paint.
    pub suppressed: bool,
    pub text: String,
    /// Visible text prepared by the notation frontend.
    pub display: String,
    pub style: ElementStyle,
    pub links: Vec<InlineLink>,
    pub rich: Option<crate::rich_text::RichDocument>,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Hyperlink {
    pub destination: String,
    pub label: Option<String>,
}

/// Byte range in the annotation's visible text.
#[derive(Clone, Debug)]
pub struct InlineLink {
    pub range: std::ops::Range<usize>,
    pub link: Hyperlink,
}

#[derive(Clone, Debug)]
pub struct VisualGroup<Id> {
    pub label: String,
    pub members: Vec<Id>,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Sprite {
    pub name: String,
    pub format: String,
    pub data: String,
    pub origin: Origin,
    /// Validated authored artwork for sprites with intrinsic colors.
    pub image: Option<crate::rich_text::ImageSnapshot>,
}

/// A validated, uncompressed monochrome sprite in row-major order.
#[derive(Clone, Debug, PartialEq)]
pub struct SpritePixels {
    width: usize,
    height: usize,
    levels: u8,
    values: Vec<u8>,
}

impl SpritePixels {
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    pub fn levels(&self) -> u8 {
        self.levels
    }

    pub fn rows(&self) -> impl Iterator<Item = &[u8]> {
        self.values.chunks_exact(self.width)
    }
}

impl Sprite {
    pub fn pixels(&self) -> Option<SpritePixels> {
        let (width, height, levels) = if self.format.is_empty() {
            (
                self.data.lines().next()?.len(),
                self.data.lines().count(),
                16,
            )
        } else {
            let (dimensions, levels) = self.format.split_once('/')?;
            let (width, height) = dimensions.split_once('x')?;
            (
                width.parse().ok()?,
                height.parse().ok()?,
                levels.parse().ok()?,
            )
        };
        if width == 0 || height == 0 || !matches!(levels, 4 | 8 | 16) {
            return None;
        }
        let mut values = Vec::new();
        for row in self.data.lines() {
            if row.len() != width {
                return None;
            }
            for ch in row.chars() {
                let value = ch.to_digit(16)? as u8;
                if value >= levels {
                    return None;
                }
                values.push(value);
            }
        }
        (values.len() == width.checked_mul(height)?).then_some(SpritePixels {
            width,
            height,
            levels,
            values,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TextReferenceKind {
    Link {
        target: String,
        label: Option<String>,
    },
    Sprite {
        name: String,
    },
    Markup,
}

#[derive(Clone, Debug)]
pub struct TextReference {
    pub kind: TextReferenceKind,
    pub authored: String,
    pub expanded: ExpansionSpan,
    /// Exact authored bytes when the reference is in an unchanged command.
    pub source: Option<SourceSpan>,
    pub owner: Option<String>,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct DocumentPresentation<Id> {
    pub canvas: Option<Styled<[u8; 3]>>,
    pub canvas_decoration: CanvasDecoration,
    pub annotations: Vec<Annotation<Id>>,
    /// Annotation indexes mapped to the family model's relationship indexes.
    pub relationship_notes: std::collections::BTreeMap<usize, usize>,
    pub groups: Vec<VisualGroup<Id>>,
    pub sprites: Vec<Sprite>,
    pub references: Vec<TextReference>,
    /// Object-level links in authored order.
    pub object_links: Vec<(Id, Hyperlink)>,
}

impl<Id> Default for DocumentPresentation<Id> {
    fn default() -> Self {
        Self {
            canvas: None,
            canvas_decoration: CanvasDecoration::default(),
            annotations: Vec::new(),
            relationship_notes: std::collections::BTreeMap::new(),
            groups: Vec::new(),
            sprites: Vec::new(),
            references: Vec::new(),
            object_links: Vec::new(),
        }
    }
}

impl<Id: PartialEq> DocumentPresentation<Id> {
    pub fn object_link(&self, id: Id) -> Option<&Hyperlink> {
        self.object_links
            .iter()
            .rev()
            .find_map(|(target, link)| (*target == id).then_some(link))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub fn reversed(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }
}

/// Route style requested for a conventional structural layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructuralRouting {
    Spline,
    Orthogonal,
}

/// Diagram-wide settings for the conventional structural layout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConventionalLayout {
    /// Rank direction in the absence of an authored orientation.
    pub default_direction: Direction,
    pub routing: StructuralRouting,
    /// Authored distances in logical pixels for conventional layout.
    pub node_spacing: Option<Styled<u32>>,
    pub rank_spacing: Option<Styled<u32>>,
    /// Use a one-unit rank length for all parallel links when any is one unit.
    pub shorten_parallel_links: bool,
}

/// Conventional constraints in semantic source-to-target order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LinkTrack {
    pub direction: Direction,
    /// Minimum rank separation, including zero for a same-rank link.
    pub min_ranks: usize,
    /// The authored link occupies one unit in conventional DOT ordering.
    pub short: bool,
}

/// A model-local key for applying view directives. Class packages have a
/// separate model inventory from classifiers.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum UmlNodeKey {
    Element(usize),
    Package(usize),
    Member(usize),
}

/// Authored placement controls keyed by the subject in the surrounding graph.
#[derive(Clone, Debug)]
pub struct PackagePlacement<Id> {
    pub near: Option<Styled<Id>>,
    pub direction: Option<Styled<Direction>>,
    pub position: Option<Styled<[i64; 2]>>,
}

impl<Id> Default for PackagePlacement<Id> {
    fn default() -> Self {
        Self {
            near: None,
            direction: None,
            position: None,
        }
    }
}

impl<Id> PackagePlacement<Id> {
    pub fn map_near<Other>(
        &self,
        resolve: impl FnOnce(&Id) -> Option<Other>,
    ) -> PackagePlacement<Other> {
        PackagePlacement {
            near: self.near.as_ref().and_then(|near| {
                Some(Styled {
                    value: resolve(&near.value)?,
                    origin: near.origin.clone(),
                })
            }),
            direction: self.direction.clone(),
            position: self.position.clone(),
        }
    }
}

/// Source-prepared labels shared by typed UML presenters. The frontend keeps
/// authored markup and resource snapshots separate from the semantic model.
#[derive(Clone, Debug, Default)]
pub struct UmlPresentation {
    pub package_placement: std::collections::HashMap<UmlNodeKey, PackagePlacement<UmlNodeKey>>,
    pub package_layout_diagnostics: Vec<crate::Diagnostic>,
    pub document: DocumentPresentation<UmlNodeKey>,
    pub canvas: Option<Styled<[u8; 3]>>,
    pub canvas_decoration: CanvasDecoration,
    pub sideways: Option<bool>,
    pub orientation_origin: Option<Origin>,
    pub default_direction: Option<Direction>,
    pub conventional_layout: Option<ConventionalLayout>,
    pub relation_tracks: std::collections::HashMap<usize, LinkTrack>,
    pub relation_directions: std::collections::HashMap<usize, Direction>,
    pub groups: Vec<VisualGroup<UmlNodeKey>>,
    pub hidden: std::collections::HashSet<UmlNodeKey>,
    /// Classifier keys whose operation rows are omitted from the implicit view.
    pub hidden_class_methods: std::collections::HashSet<UmlNodeKey>,
    /// Enables classifier presentation for a Class view and gives its member icon size.
    pub class_member_icon_size: Option<f64>,
    pub hidden_class_spots: std::collections::HashSet<UmlNodeKey>,
    pub node_stereotypes: std::collections::HashMap<UmlNodeKey, Vec<String>>,
    pub styles: std::collections::HashMap<Origin, ElementStyle>,
    pub class_headers: std::collections::HashMap<Origin, ElementStyle>,
    pub stereotypes: std::collections::HashMap<Origin, Vec<String>>,
    pub connector_styles: std::collections::HashMap<Origin, ElementStyle>,
    labels: Vec<crate::rich_text::RichDocument>,
    label_indexes: std::collections::HashMap<Origin, Vec<(String, usize)>>,
    member_labels: std::collections::HashMap<usize, usize>,
}

impl UmlPresentation {
    /// Associate authored rich content with a typed Class member occurrence.
    pub fn insert_member_label(&mut self, member: usize, document: crate::rich_text::RichDocument) {
        self.member_labels.insert(member, self.labels.len());
        self.labels.push(document);
    }

    pub fn member_label(&self, member: usize) -> Option<&crate::rich_text::RichDocument> {
        self.labels.get(*self.member_labels.get(&member)?)
    }

    pub fn insert(
        &mut self,
        origin: Origin,
        raw: String,
        document: crate::rich_text::RichDocument,
    ) {
        self.label_indexes
            .entry(origin)
            .or_default()
            .push((raw, self.labels.len()));
        self.labels.push(document);
    }

    pub fn label(&self, origin: &Origin, raw: &str) -> Option<&crate::rich_text::RichDocument> {
        let labels = self.label_indexes.get(origin)?;
        let (_, index) = labels.iter().find(|(text, _)| text == raw)?;
        self.labels.get(*index)
    }

    pub fn documents_mut(&mut self) -> &mut [crate::rich_text::RichDocument] {
        &mut self.labels
    }
}
