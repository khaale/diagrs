//! Notation-independent label content. All positions are in source snapshots.

use std::sync::Arc;

use crate::{ExpansionSpan, Origin, SourceSpan};

#[derive(Clone, Debug, Default)]
pub struct RichDocument {
    pub blocks: Vec<Located<RichBlock>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextOrigin {
    /// Exact bytes when this fragment survived expansion unchanged.
    pub source: Option<SourceSpan>,
    pub expanded: Option<ExpansionSpan>,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Located<T> {
    pub value: T,
    /// In reading order. An enclosing construct can span several commands.
    pub origins: Vec<TextOrigin>,
}

impl<T> Located<T> {
    pub fn generated(value: T) -> Self {
        Self {
            value,
            origins: Vec::new(),
        }
    }
}

pub type Inlines = Vec<Located<Inline>>;

#[derive(Clone, Debug)]
pub enum RichBlock {
    Paragraph(Inlines),
    Heading { level: u8, content: Inlines },
    List(Vec<ListItem>),
    Rule { kind: RuleKind, title: Inlines },
    Code(Vec<Located<String>>),
    Tree(Vec<TreeItem>),
    Table(Vec<TableRow>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKind {
    Single,
    Double,
    Heavy,
    Dotted,
}

#[derive(Clone, Debug)]
pub struct ListItem {
    pub depth: usize,
    /// Number for an ordered item at this level.
    pub number: Option<usize>,
    pub content: Inlines,
}

#[derive(Clone, Debug)]
pub struct TreeItem {
    pub depth: usize,
    pub content: Inlines,
}

#[derive(Clone, Debug)]
pub struct TableRow {
    pub origins: Vec<TextOrigin>,
    pub cells: Vec<TableCell>,
    pub background: Option<[u8; 3]>,
    pub border: TableBorder,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableBorder {
    #[default]
    Default,
    Hidden,
    Color([u8; 3]),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

impl TextAlign {
    /// Offset content inside its available width.
    pub fn offset(self, available: f64, width: f64) -> f64 {
        let remaining = (available - width).max(0.0);
        match self {
            Self::Left => 0.0,
            Self::Center => remaining / 2.0,
            Self::Right => remaining,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TableCell {
    pub origins: Vec<TextOrigin>,
    pub content: Inlines,
    pub style: TextStyle,
    pub align: TextAlign,
}

#[derive(Clone, Debug)]
pub enum Inline {
    Text(String),
    /// Authored text with an offline image for faces lacking its outline.
    Glyph {
        text: String,
        fallback: ImageSnapshot,
        prefer_image: bool,
    },
    Break,
    Styled {
        style: TextStyle,
        content: Inlines,
    },
    Link {
        target: String,
        tooltip: Option<String>,
        content: Inlines,
    },
    Asset(TextAsset),
}

#[derive(Clone, Debug)]
pub enum TextAsset {
    Sprite {
        name: String,
        scale: f64,
        color: Option<[u8; 3]>,
    },
    Icon {
        name: String,
        image: ImageSnapshot,
        scale: f64,
        tint: IconTint,
    },
    Image {
        target: String,
        snapshot: Option<ImageSnapshot>,
        scale: f64,
        placement: ImagePlacement,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImagePlacement {
    /// Alignment within the measured line box.
    pub alignment: ImageAlignment,
    /// Padding above and below the visible image, in layout units.
    pub vertical_padding: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageAlignment {
    /// The visible image ends at the ordinary text baseline.
    #[default]
    Baseline,
    Top,
    Middle,
    Bottom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconTint {
    #[default]
    Original,
    Ink,
    Grayscale,
    Color([u8; 3]),
}

#[path = "snapshot_svg.rs"]
mod snapshot_svg;

/// An inert image snapshot with intrinsic pixel dimensions.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageSnapshot {
    bytes: Arc<[u8]>,
    width: u32,
    height: u32,
    mime: &'static str,
}

impl ImageSnapshot {
    // Consumers of this contract supply validated PNG bytes and dimensions.
    pub fn png(bytes: impl Into<Arc<[u8]>>, width: u32, height: u32) -> Self {
        Self {
            bytes: bytes.into(),
            width,
            height,
            mime: "image/png",
        }
    }

    /// Validate and canonicalize a self-contained SVG restricted to basic shapes.
    pub fn svg(bytes: &[u8]) -> Option<Self> {
        let (bytes, width, height) = snapshot_svg::canonical(bytes)?;
        Some(Self {
            bytes: bytes.into_bytes().into(),
            width,
            height,
            mime: "image/svg+xml",
        })
    }

    pub fn mime_type(&self) -> &'static str {
        self.mime
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Baseline {
    Normal,
    Subscript,
    Superscript,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decoration {
    Off,
    Ink,
    Color([u8; 3]),
}

/// Paint for linked glyphs and their decoration. Navigation is kept in Inline::Link.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HyperlinkPaint {
    pub color: [u8; 3],
    pub opacity: Option<u8>,
    pub underline_width: f64,
    pub underline_dash: Option<crate::DashPattern>,
}

/// Present values override inherited properties. Bare text inherits the label style.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextStyle {
    pub reset: bool,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub font: Option<String>,
    pub size: Option<f64>,
    pub foreground: Option<[u8; 3]>,
    pub foreground_opacity: Option<u8>,
    pub background: Option<[u8; 3]>,
    pub baseline: Option<Baseline>,
    pub underline: Option<Decoration>,
    pub strike: Option<Decoration>,
    pub wave: Option<Decoration>,
    pub hyperlink: Option<HyperlinkPaint>,
}

impl RichDocument {
    pub fn plain_text(&self) -> String {
        self.blocks
            .iter()
            .map(|block| match &block.value {
                RichBlock::Paragraph(content)
                | RichBlock::Heading { content, .. }
                | RichBlock::Rule { title: content, .. } => inline_text(content),
                RichBlock::List(items) => items
                    .iter()
                    .map(|item| inline_text(&item.content))
                    .collect::<Vec<_>>()
                    .join("\n"),
                RichBlock::Tree(items) => items
                    .iter()
                    .map(|item| inline_text(&item.content))
                    .collect::<Vec<_>>()
                    .join("\n"),
                RichBlock::Code(lines) => lines
                    .iter()
                    .map(|line| line.value.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
                RichBlock::Table(rows) => rows
                    .iter()
                    .map(|row| {
                        row.cells
                            .iter()
                            .map(|cell| inline_text(&cell.content))
                            .collect::<Vec<_>>()
                            .join("\t")
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn inline_text(content: &[Located<Inline>]) -> String {
    fn append(text: &mut String, content: &[Located<Inline>]) {
        for node in content {
            match &node.value {
                Inline::Text(value) | Inline::Glyph { text: value, .. } => text.push_str(value),
                Inline::Break => text.push('\n'),
                Inline::Styled { content, .. } | Inline::Link { content, .. } => {
                    append(text, content)
                }
                Inline::Asset(TextAsset::Sprite { name, .. } | TextAsset::Icon { name, .. }) => {
                    text.push_str(name)
                }
                Inline::Asset(TextAsset::Image { target, .. }) => text.push_str(target),
            }
        }
    }
    let mut text = String::new();
    append(&mut text, content);
    text
}
