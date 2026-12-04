use diagrs_core::{
    rich_text::{inline_text, Inline, RichBlock, TextStyle},
    Annotation, AnnotationKind, ElementStyle, Hyperlink, Insets, NoteShape, Sprite,
};

use crate::{
    Color, Font, Item, LightTheme, MeasuredText, OccurrenceId, Paint, PathCommand, Point, Rect,
    Scene, Size,
};

const INSET: f64 = 12.0;
const NOTE_GAP: f64 = 22.0;
const NOTE_SIDE_INSET: f64 = 8.0;
const NOTE_PADDING_Y: f64 = 12.0;
const FOLDED_NOTE_RIGHT_INSET: f64 = 11.0;
const ANNOTATION_WRAP: f64 = 360.0;
const NOTE_FILL: Color = Color(255, 249, 218);
const LINK_INK: Color = Color(0, 76, 158);

/// Bounds in the family's placed coordinate space.
#[derive(Clone, Copy)]
pub struct NoteTarget {
    pub occurrence: OccurrenceId,
    pub bounds: Rect,
}

pub struct NoteAnchor {
    primary: NoteTarget,
    additional: Vec<NoteTarget>,
    tapered: bool,
    dashed: bool,
    leader_tip: Option<Point>,
}

impl From<NoteTarget> for NoteAnchor {
    fn from(primary: NoteTarget) -> Self {
        Self {
            primary,
            additional: Vec::new(),
            tapered: false,
            dashed: false,
            leader_tip: None,
        }
    }
}

impl NoteAnchor {
    /// Use a tapered section of the note outline for a single attachment.
    pub fn with_tapered_callout(mut self) -> Self {
        self.tapered = self.additional.is_empty();
        self
    }

    /// Keep a separate dashed leader between the body and its target.
    pub fn with_dashed_leader(mut self) -> Self {
        self.dashed = true;
        self
    }

    /// Project the start of an independent leader onto the painted outline.
    pub fn with_leader_tip(mut self, tip: Point) -> Self {
        self.leader_tip = Some(tip);
        self
    }
}

impl NoteTarget {
    pub fn from_targets<Id: Copy>(
        annotation: &Annotation<Id>,
        target: impl FnMut(Id) -> Option<Self>,
    ) -> Option<Option<NoteAnchor>> {
        (!annotation.targets.is_empty()).then(|| {
            let mut placed = annotation.targets.iter().copied().filter_map(target);
            let first = placed.next()?;
            if annotation.note_alias.is_some() {
                Some(NoteAnchor {
                    primary: first,
                    additional: placed.collect(),
                    tapered: false,
                    dashed: false,
                    leader_tip: None,
                })
            } else {
                Some(
                    Self {
                        occurrence: first.occurrence,
                        bounds: first.anchor(&annotation.placement, placed),
                    }
                    .into(),
                )
            }
        })
    }

    /// Relationship notes sit beside the relationship label when it is present.
    pub fn relationship(
        occurrence: OccurrenceId,
        route: &[Point],
        label: Option<Rect>,
    ) -> Option<Self> {
        Self::relationship_paths(occurrence, std::iter::once(route), label)
    }

    /// Find a relationship note's anchor across disjoint route subpaths.
    pub fn relationship_paths<'a>(
        occurrence: OccurrenceId,
        paths: impl Iterator<Item = &'a [Point]> + Clone,
        label: Option<Rect>,
    ) -> Option<Self> {
        if let Some(bounds) = label {
            return Some(Self { occurrence, bounds });
        }
        let segments = || {
            paths
                .clone()
                .flat_map(|route| route.windows(2))
                .map(|pair| {
                    let start = pair[0];
                    let end = pair[1];
                    let length = (end.x - start.x).hypot(end.y - start.y);
                    (start, end, length)
                })
        };
        let mut remaining = segments().map(|(_, _, length)| length).sum::<f64>() / 2.0;
        let mut origin = *paths.clone().find_map(|route| route.first())?;
        for (start, end, length) in segments().filter(|(_, _, length)| *length > 0.0) {
            if remaining <= length {
                let t = remaining / length;
                origin = Point {
                    x: start.x + t * (end.x - start.x),
                    y: start.y + t * (end.y - start.y),
                };
                break;
            }
            remaining -= length;
        }
        Some(Self {
            occurrence,
            bounds: Rect {
                origin,
                size: Size::default(),
            },
        })
    }

    /// An over-note spans all of its targets; other notes attach to the first.
    pub fn anchor(self, side: &str, remaining: impl Iterator<Item = Self>) -> Rect {
        if matches!(side, "over" | "across") {
            remaining.fold(self.bounds, |span, item| envelope(span, item.bounds))
        } else {
            self.bounds
        }
    }
}

/// Layout geometry for one attached note in root scene coordinates.
#[derive(Clone, Debug)]
pub struct PlacedNote {
    pub bounds: Rect,
    /// Ordered from the authored target to the note.
    pub leader: Vec<Point>,
}

impl PlacedNote {
    /// Connect a reserved note body to its anchor using the standard leader.
    pub fn from_anchor(anchor: Rect, side: &str, bounds: Rect) -> Self {
        Self {
            bounds,
            leader: note_leader(anchor, side, bounds).to_vec(),
        }
    }

    /// Viewport extent for an attached annotation, including its paint inset.
    pub fn scene_extent(&self) -> Rect {
        note_extent(self.bounds)
    }
}

/// Paint an inline hyperlink with the shared text styling.
pub fn paint_link(
    scene: &mut Scene,
    id: OccurrenceId,
    origin: Point,
    text: &MeasuredText,
    link: &Hyperlink,
) {
    paint_aligned_link(scene, id, origin, text, link, |_| 0.0);
}

/// Paint link decorations using the same horizontal offsets as the glyphs.
/// The callback receives the width of each measured line.
pub fn paint_aligned_link(
    scene: &mut Scene,
    id: OccurrenceId,
    origin: Point,
    text: &MeasuredText,
    link: &Hyperlink,
    line_offset: impl Fn(f64) -> f64,
) {
    scene
        .items
        .push(link_item(Some(id), origin, text.clone(), link, line_offset));
}

/// Make the painted object clickable without changing its appearance.
pub fn link_object(scene: &mut Scene, start: usize, id: OccurrenceId, link: &Hyperlink) {
    let items = scene.items.split_off(start);
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::Link {
            destination: link.destination.clone(),
            label: link.label.clone(),
            items,
        },
    });
}

fn text_item(
    occurrence: Option<OccurrenceId>,
    origin: Point,
    text: MeasuredText,
    fill: Color,
) -> Item {
    Item {
        occurrence,
        paint: Paint::Text { origin, text, fill },
    }
}

fn link_item(
    occurrence: Option<OccurrenceId>,
    origin: Point,
    text: MeasuredText,
    link: &Hyperlink,
    line_offset: impl Fn(f64) -> f64,
) -> Item {
    let mut items = Vec::new();
    for line in &text.lines {
        let start = origin.offset(Point {
            x: line_offset(line.width),
            y: line.baseline + 1.5,
        });
        items.push(Item {
            occurrence,
            paint: Paint::Path {
                commands: vec![
                    PathCommand::Move(start),
                    PathCommand::Line(start.offset(Point {
                        x: line.width,
                        y: 0.0,
                    })),
                ],
                fill: None,
                stroke: Some(LINK_INK),
            },
        });
    }
    items.push(text_item(occurrence, origin, text, LINK_INK));
    Item {
        occurrence,
        paint: Paint::Link {
            destination: link.destination.clone(),
            label: link.label.clone(),
            items,
        },
    }
}

#[derive(Clone, Debug)]
pub struct AnnotationLabel {
    size: Size,
    items: Vec<Item>,
}

impl AnnotationLabel {
    pub fn measure<Id>(
        annotation: &Annotation<Id>,
        font: &Font,
        sprites: &[Sprite],
        width: Option<f64>,
    ) -> Self {
        let id = None;
        let size = annotation_size(annotation);
        let ink = annotation.style.text.as_ref().map_or_else(
            || match annotation.kind {
                AnnotationKind::Header | AnnotationKind::Footer => Color(136, 136, 136),
                AnnotationKind::Note => LightTheme::INK,
                _ => Color::BLACK,
            },
            |value| value.value.into(),
        );
        let (bold, italic) = annotation
            .style
            .font_emphasis
            .as_ref()
            .map_or((annotation.kind == AnnotationKind::Title, false), |value| {
                value.value
            });
        let name = annotation
            .style
            .font_name
            .as_ref()
            .map(|value| value.value.as_str());
        let width = width
            .or_else(|| annotation.style.wrap_width.as_ref().map(|v| v.value))
            .unwrap_or(ANNOTATION_WRAP);
        let alignment = annotation.style.line_alignment().unwrap_or_default();
        let opacity = annotation.style.text_alpha();
        if let Some(document) = &annotation.rich {
            let legacy_link = !annotation.links.is_empty()
                && document.plain_text() == annotation.display
                && matches!(document.blocks.as_slice(), [block] if matches!(&block.value,
                    RichBlock::Paragraph(content)
                        if content.iter().all(|node| matches!(node.value, Inline::Text(_) | Inline::Link { tooltip: None, .. }))
                            && content.iter().filter_map(|node| match &node.value {
                                Inline::Link { target, content, .. } if target.starts_with("https://") => Some((target.as_str(), inline_text(content))),
                                _ => None,
                            }).eq(annotation.links.iter().filter_map(|link| Some((
                                link.link.destination.as_str(), annotation.display.get(link.range.clone())?.to_owned()
                            ))))
                ));
            if !legacy_link || annotation.style.hyperlink_paint().is_some() {
                let text = font
                    .measure_rich_aligned(
                        document,
                        size,
                        width,
                        &TextStyle {
                            font: name.map(str::to_owned),
                            bold: Some(bold),
                            italic: Some(italic),
                            hyperlink: annotation.style.hyperlink_paint(),
                            ..Default::default()
                        },
                        sprites,
                        alignment,
                    )
                    .with_foreground_opacity(opacity);
                return Self {
                    size: text.size,
                    items: vec![text_item(id, Point::default(), text, ink)],
                };
            }
        }
        let font = font.for_run(name, &annotation.display);
        let mut text = font
            .measure_styled(&annotation.display, size, width, bold, italic)
            .with_foreground_opacity(opacity);
        text.align_lines(alignment);
        if annotation.links.is_empty() || text.lines.is_empty() {
            return Self {
                size: text.size,
                items: vec![text_item(id, Point::default(), text, ink)],
            };
        }

        // Match measured lines back to visible text. Font wrapping can
        // collapse whitespace, so a displayed space may cover several bytes.
        let mut source = annotation.display.char_indices().peekable();
        let mut links = annotation.links.iter().peekable();
        let advance = text.size.height / text.lines.len() as f64;
        let mut width: f64 = 0.0;
        let mut items = Vec::new();
        for (row, line) in text.lines.iter().enumerate() {
            let mut active = None;
            let mut start = 0;
            let mut x = alignment.offset(text.size.width, line.width);
            let mut draw = |chunk: &str, link: Option<&Hyperlink>| {
                if chunk.is_empty() {
                    return;
                }
                let measured = font.measure_styled(chunk, size, f64::INFINITY, bold, italic);
                let origin = Point {
                    x,
                    y: row as f64 * advance,
                };
                x += measured.size.width;
                items.push(match link {
                    Some(link) => link_item(id, origin, measured, link, |_| 0.0),
                    None => text_item(id, origin, measured.with_foreground_opacity(opacity), ink),
                });
            };
            for (offset, ch) in line.text.char_indices() {
                let authored = source.find(|&(_, original)| {
                    original == ch || (ch == ' ' && original.is_whitespace())
                });
                let current = authored.and_then(|(index, _)| {
                    while links.peek().is_some_and(|link| link.range.end <= index) {
                        links.next();
                    }
                    links
                        .peek()
                        .copied()
                        .filter(|link| link.range.contains(&index))
                });
                if active.map(|link: &diagrs_core::InlineLink| link.range.start)
                    != current.map(|link| link.range.start)
                {
                    draw(&line.text[start..offset], active.map(|link| &link.link));
                    start = offset;
                    active = current;
                }
            }
            draw(&line.text[start..], active.map(|link| &link.link));
            width = width.max(x);
        }
        Self {
            size: Size {
                width,
                height: text.size.height,
            },
            items,
        }
    }

    pub fn note_height(&self) -> f64 {
        self.size.height + NOTE_PADDING_Y
    }

    pub fn note_size(&self) -> Size {
        Size {
            width: self.size.width + 2.0 * NOTE_SIDE_INSET,
            height: self.note_height(),
        }
    }

    /// Compute the same bounds used when painting an attached note.
    pub fn note_bounds(
        &self,
        anchor: Rect,
        side: &str,
        obstacles: &[Rect],
        earlier_notes: &[Rect],
    ) -> Rect {
        let over = matches!(side, "over" | "across");
        let mut size = self.note_size();
        if over {
            size.width = size.width.max(anchor.size.width + 16.0);
        }
        let center = anchor.origin.offset(Point {
            x: anchor.size.width / 2.0,
            y: anchor.size.height / 2.0,
        });
        let bounds = Rect {
            size,
            origin: match side {
                "left" => Point {
                    x: anchor.origin.x - NOTE_GAP - size.width,
                    y: center.y - size.height / 2.0,
                },
                "top" => Point {
                    x: center.x - size.width / 2.0,
                    y: anchor.origin.y - NOTE_GAP - size.height,
                },
                "bottom" => Point {
                    x: center.x - size.width / 2.0,
                    y: bottom(anchor) + NOTE_GAP,
                },
                "over" | "across" => Point {
                    x: center.x - size.width / 2.0,
                    y: anchor.origin.y,
                },
                _ => Point {
                    x: right(anchor) + NOTE_GAP,
                    y: center.y - size.height / 2.0,
                },
            },
        };
        let vertical = !matches!(side, "top" | "bottom");
        let obstacles = obstacles
            .iter()
            .copied()
            .filter(|&rect| !contains(rect, anchor))
            .chain(earlier_notes.iter().copied());
        slide_past_obstacles(bounds, vertical, obstacles)
    }

    fn place(mut self, origin: Point, occurrence: Option<OccurrenceId>) -> Item {
        fn assign(items: &mut [Item], occurrence: Option<OccurrenceId>) {
            for item in items {
                item.occurrence = occurrence;
                if let Paint::Group { items, .. } | Paint::Link { items, .. } = &mut item.paint {
                    assign(items, occurrence);
                }
            }
        }
        assign(&mut self.items, occurrence);
        if let [item] = self.items.as_mut_slice() {
            if let Paint::Text { origin: at, .. } = &mut item.paint {
                *at = at.offset(origin);
                return self.items.pop().unwrap();
            }
        }
        Item {
            occurrence: None,
            paint: Paint::Group {
                offset: origin,
                clip: None,
                items: self.items,
            },
        }
    }
}

fn right(bounds: Rect) -> f64 {
    bounds.origin.x + bounds.size.width
}
fn bottom(bounds: Rect) -> f64 {
    bounds.origin.y + bounds.size.height
}

fn envelope(first: Rect, second: Rect) -> Rect {
    let x = first.origin.x.min(second.origin.x);
    let y = first.origin.y.min(second.origin.y);
    Rect {
        origin: Point { x, y },
        size: Size {
            width: right(first).max(right(second)) - x,
            height: bottom(first).max(bottom(second)) - y,
        },
    }
}

fn note_extent(bounds: Rect) -> Rect {
    Rect {
        origin: bounds.origin.offset(Point {
            x: -INSET,
            y: -INSET,
        }),
        size: Size {
            width: bounds.size.width + 2.0 * INSET,
            height: bounds.size.height + 2.0 * INSET,
        },
    }
}

fn overlaps(first: Rect, second: Rect) -> bool {
    first.origin.x < right(second) + 4.0
        && right(first) + 4.0 > second.origin.x
        && first.origin.y < bottom(second) + 4.0
        && bottom(first) + 4.0 > second.origin.y
}

fn slide_past_obstacles(
    mut bounds: Rect,
    vertical: bool,
    obstacles: impl Iterator<Item = Rect> + Clone,
) -> Rect {
    while let Some(obstacle) = obstacles.clone().find(|&rect| overlaps(rect, bounds)) {
        if vertical {
            bounds.origin.y = bottom(obstacle) + 5.0;
        } else {
            bounds.origin.x = right(obstacle) + 5.0;
        }
    }
    bounds
}

fn contains(outer: Rect, inner: Rect) -> bool {
    outer.origin.x <= inner.origin.x
        && outer.origin.y <= inner.origin.y
        && right(outer) >= right(inner)
        && bottom(outer) >= bottom(inner)
}

fn box_item(occurrence: Option<OccurrenceId>, bounds: Rect, fill: Color, stroke: Color) -> Item {
    Item {
        occurrence,
        paint: Paint::Box {
            bounds,
            fill,
            stroke,
        },
    }
}

fn translate(scene: &mut Scene, offset: Point) {
    if offset == Point::default() {
        return;
    }
    let items = std::mem::take(&mut scene.items);
    scene.items.push(Item {
        occurrence: None,
        paint: Paint::Group {
            offset,
            clip: None,
            items,
        },
    });
    for line in &mut scene.lines {
        line.start = line.start.offset(offset);
        line.end = line.end.offset(offset);
    }
}

fn annotation_size<Id>(annotation: &Annotation<Id>) -> f64 {
    annotation.style.font_size.as_ref().map_or(
        match annotation.kind {
            AnnotationKind::Header | AnnotationKind::Footer => 10.0,
            AnnotationKind::Note => LightTheme::LABEL_SIZE,
            _ => 14.0,
        },
        |value| value.value,
    )
}

#[derive(Clone, Copy)]
struct NotePaint {
    fill: Option<Color>,
    fill_end: Option<diagrs_core::GradientStop>,
    fill_opacity: Option<u8>,
    border: Option<Color>,
    stroke_width: f64,
    stroke_opacity: Option<u8>,
    dash: Option<diagrs_core::DashPattern>,
    folded: bool,
    shape: NoteShape,
    shadow: f64,
}

impl NotePaint {
    fn new(style: &ElementStyle, default_fill: Color, shape: NoteShape) -> Self {
        Self {
            fill: (!style
                .transparent_fill
                .as_ref()
                .is_some_and(|fill| fill.value))
            .then(|| {
                style
                    .fill
                    .as_ref()
                    .map_or(default_fill, |value| value.value.into())
            }),
            fill_end: style.fill_end,
            fill_opacity: style.fill_opacity.as_ref().map(|opacity| opacity.value),
            border: (!style.has_transparent_stroke()).then(|| {
                style
                    .stroke
                    .as_ref()
                    .map_or(LightTheme::LINE, |value| value.value.into())
            }),
            stroke_width: style.stroke_width.as_ref().map_or(1.0, |value| value.value),
            stroke_opacity: style.stroke_alpha(),
            dash: style.dash.as_ref().and_then(|v| v.value),
            shadow: style.shadow.as_ref().map_or(0.0, |v| v.value),
            shape,
            folded: match shape {
                NoteShape::Folded => true,
                NoteShape::Default => {
                    style.fill.is_some()
                        || style.transparent_fill.is_some()
                        || style.stroke.is_some()
                        || style.has_transparent_stroke()
                        || style.text.is_some()
                        || style.font_size.is_some()
                        || style.stroke_width.is_some()
                        || style.dash.is_some()
                        || style.stroke_opacity.is_some()
                }
                NoteShape::Rectangle | NoteShape::Hexagon => false,
            },
        }
    }

    fn draw(self, items: &mut Vec<Item>, id: Option<OccurrenceId>, bounds: Rect) {
        self.draw_with_tip(items, id, bounds, None);
    }

    fn draw_with_tip(
        self,
        items: &mut Vec<Item>,
        id: Option<OccurrenceId>,
        bounds: Rect,
        pointer: Option<NotePointer>,
    ) {
        if let (Some(fill), Some(border)) = (
            self.fill.filter(|_| {
                pointer.is_none()
                    && !self.folded
                    && self.shape == NoteShape::Default
                    && self.shadow <= 0.0
            }),
            self.border,
        ) {
            items.push(box_item(id, bounds, fill, border));
            return;
        }
        let Point { x, y } = bounds.origin;
        let (right, lower) = (right(bounds), bottom(bounds));
        if matches!(self.shape, NoteShape::Rectangle | NoteShape::Hexagon) {
            let path = if self.shape == NoteShape::Hexagon {
                let half = bounds.size.height / 2.0;
                let tip = half.min(7.0);
                vec![
                    PathCommand::Move(Point { x, y: y + half }),
                    PathCommand::Line(Point { x: x + tip, y }),
                    PathCommand::Line(Point { x: right - tip, y }),
                    PathCommand::Line(Point {
                        x: right,
                        y: y + half,
                    }),
                    PathCommand::Line(Point {
                        x: right - tip,
                        y: lower,
                    }),
                    PathCommand::Line(Point {
                        x: x + tip,
                        y: lower,
                    }),
                    PathCommand::Close,
                ]
            } else {
                vec![
                    PathCommand::Move(bounds.origin),
                    PathCommand::Line(Point { x: right, y }),
                    PathCommand::Line(Point { x: right, y: lower }),
                    PathCommand::Line(Point { x, y: lower }),
                    PathCommand::Close,
                ]
            };
            items.push(
                Item {
                    occurrence: id,
                    paint: Paint::patterned_path(
                        path,
                        self.fill,
                        self.fill_end,
                        self.border,
                        self.stroke_width,
                        self.dash,
                    )
                    .with_stroke_opacity(self.stroke_opacity)
                    .with_fill_opacity(self.fill_opacity),
                }
                .with_shadow(self.shadow),
            );
            return;
        }
        let fold = note_fold(bounds);
        let top_fold = Point { x: right - fold, y };
        let tip = Point {
            x: right,
            y: y + fold,
        };
        items.push(
            Item {
                occurrence: id,
                paint: Paint::patterned_path(
                    folded_outline(bounds, top_fold, tip, pointer),
                    self.fill,
                    self.fill_end,
                    self.border,
                    self.stroke_width,
                    self.dash,
                )
                .with_stroke_opacity(self.stroke_opacity)
                .with_fill_opacity(self.fill_opacity),
            }
            .with_shadow(self.shadow),
        );
        items.push(Item {
            occurrence: id,
            paint: Paint::patterned_path(
                vec![
                    PathCommand::Move(top_fold),
                    PathCommand::Line(Point {
                        x: top_fold.x,
                        y: tip.y,
                    }),
                    PathCommand::Line(tip),
                ],
                None,
                None,
                self.border,
                self.stroke_width,
                self.dash,
            )
            .with_stroke_opacity(self.stroke_opacity),
        });
    }
}

// The pointer replaces part of one straight edge of the folded outline.
fn folded_outline(
    bounds: Rect,
    top_fold: Point,
    fold_tip: Point,
    pointer: Option<NotePointer>,
) -> Vec<PathCommand> {
    let corners = [
        bounds.origin,
        top_fold,
        fold_tip,
        Point {
            x: right(bounds),
            y: bottom(bounds),
        },
        Point {
            x: bounds.origin.x,
            y: bottom(bounds),
        },
    ];
    let mut outline = vec![PathCommand::Move(corners[0])];
    for (edge, end) in corners.into_iter().skip(1).chain([corners[0]]).enumerate() {
        if let Some(pointer) = pointer.filter(|pointer| pointer.edge == edge) {
            outline.extend(pointer.points.map(PathCommand::Line));
        }
        if edge < 4 {
            outline.push(PathCommand::Line(end));
        }
    }
    outline.push(PathCommand::Close);
    outline
}

#[derive(Clone, Copy)]
struct NotePointer {
    edge: usize,
    points: [Point; 3],
}

impl NotePointer {
    fn new(anchor: Rect, side: &str, body: Rect) -> Self {
        let [tip, _, _, base] = note_leader(anchor, side, body);
        let fold = note_fold(body);
        let (edge, start, end) = match side {
            "left" => (2, body.origin.y + fold, bottom(body)),
            "bottom" => (0, body.origin.x, right(body) - fold),
            "top" => (3, right(body), body.origin.x),
            _ => (4, bottom(body), body.origin.y),
        };
        let direction = (end - start).signum();
        let vertical = matches!(edge, 2 | 4);
        let axis = |point: Point| if vertical { point.y } else { point.x };
        let length = (end - start).abs();
        let half_base = 4.0_f64.min(length / 4.0);
        let inset = half_base + 1.0_f64.min(length / 4.0);
        let offset = ((axis(base) - start) * direction).clamp(inset, length - inset);
        let center = start + direction * offset;
        let at = |along| {
            if vertical {
                Point { y: along, ..base }
            } else {
                Point { x: along, ..base }
            }
        };
        Self {
            edge,
            points: [
                at(center - direction * half_base),
                tip,
                at(center + direction * half_base),
            ],
        }
    }

    fn crosses(self, rect: Rect) -> bool {
        let corners = [
            rect.origin,
            Point {
                x: right(rect),
                y: rect.origin.y,
            },
            Point {
                x: right(rect),
                y: bottom(rect),
            },
            Point {
                x: rect.origin.x,
                y: bottom(rect),
            },
        ];
        // Separating axes for the rectangle and the three sides of the wedge.
        let normals = [(1.0, 0.0), (0.0, 1.0)].into_iter().chain((0..3).map(|i| {
            let a = self.points[i];
            let b = self.points[(i + 1) % 3];
            (b.y - a.y, a.x - b.x)
        }));
        normals.into_iter().all(|(x, y)| {
            let limits = |points: &[Point]| {
                points
                    .iter()
                    .map(|p| p.x * x + p.y * y)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| {
                        (min.min(value), max.max(value))
                    })
            };
            let (a, b) = limits(&self.points);
            let (c, d) = limits(&corners);
            a < d && c < b
        })
    }
}

fn note_fold(bounds: Rect) -> f64 {
    9.0_f64
        .min(bounds.size.width / 2.0)
        .min(bounds.size.height / 2.0)
}

fn callout_bounds(
    label: &AnnotationLabel,
    anchor: Rect,
    side: &str,
    obstacles: &[Rect],
    shafts: &[Rect],
    notes: &[Rect],
    previous: Option<Rect>,
) -> Rect {
    let vertical = matches!(side, "left" | "right");
    let axis = |bounds: Rect| {
        if vertical {
            bounds.origin.y
        } else {
            bounds.origin.x
        }
    };
    let earliest = previous.map(|bounds| {
        (if vertical {
            bottom(bounds)
        } else {
            right(bounds)
        }) + 5.0
    });
    let mut ideal = label.note_bounds(anchor, side, &[], &[]);
    if let Some(earliest) = earliest {
        if vertical {
            ideal.origin.y = ideal.origin.y.max(earliest);
        } else {
            ideal.origin.x = ideal.origin.x.max(earliest);
        }
    }
    let bodies = obstacles
        .iter()
        .copied()
        .filter(|&body| !contains(body, anchor))
        .chain(notes.iter().copied());
    let body_obstacles = bodies.clone().chain(shafts.iter().copied());
    let clear = |bounds| {
        let pointer = NotePointer::new(anchor, side, bounds);
        earliest.is_none_or(|limit| axis(bounds) >= limit)
            && !body_obstacles.clone().any(|body| overlaps(body, bounds))
            && !bodies.clone().any(|body| pointer.crosses(body))
    };
    if clear(ideal) {
        return ideal;
    }

    // Try nearby rows or columns before accepting crossings in a crowded graph.
    let baseline = slide_past_obstacles(ideal, vertical, body_obstacles.clone());
    let mut best = clear(baseline).then_some((axis(baseline) - axis(ideal), baseline));
    for step in 1..=12 {
        let distance = f64::from(step) * 8.0;
        if best.is_some_and(|(cost, _)| cost <= distance) {
            break;
        }
        for shift in [-distance, distance] {
            let candidate = Rect {
                origin: ideal.origin.offset(if vertical {
                    Point { x: 0.0, y: shift }
                } else {
                    Point { x: shift, y: 0.0 }
                }),
                ..ideal
            };
            if clear(candidate) {
                best = Some((distance, candidate));
                break;
            }
        }
    }
    best.map_or(baseline, |(_, bounds)| bounds)
}

/// Height to reserve for one note row when no sprite catalog is supplied.
pub fn note_height<Id>(annotation: &Annotation<Id>, font: &Font) -> f64 {
    AnnotationLabel::measure(annotation, font, &[], None).note_height()
}

/// Like `annotate_measured` for callers that do not prepare annotation labels separately.
pub fn annotate<Id: Copy>(
    scene: &mut Scene,
    annotations: &[Annotation<Id>],
    font: &Font,
    obstacles: &[Rect],
    target: impl Fn(usize, &Annotation<Id>, Id) -> Option<NoteTarget>,
) {
    let labels: Vec<_> = annotations
        .iter()
        .map(|annotation| AnnotationLabel::measure(annotation, font, &[], None))
        .collect();
    annotate_measured(scene, annotations, &labels, obstacles, target);
}

fn note_bounds_avoiding(
    label: &AnnotationLabel,
    anchor: Rect,
    side: &str,
    obstacles: &[Rect],
    notes: &[Rect],
    shafts: &[Rect],
) -> Rect {
    let baseline = label.note_bounds(anchor, side, obstacles, notes);
    if matches!(side, "over" | "across") || shafts.is_empty() {
        return baseline;
    }
    let desired = label.note_bounds(anchor, side, &[], &[]);
    let displacement =
        (baseline.origin.x - desired.origin.x).abs() + (baseline.origin.y - desired.origin.y).abs();
    let clear = !shafts.iter().any(|&shaft| overlaps(shaft, baseline));
    // When the side is crowded, even a clear body can be pushed so far
    // along the card that its leader becomes hard to trace.
    if clear && displacement < 128.0 {
        return baseline;
    }

    let vertical = !matches!(side, "top" | "bottom");
    let bodies = obstacles
        .iter()
        .copied()
        .filter(|&rect| !contains(rect, anchor))
        .chain(notes.iter().copied());
    let obstacles = bodies.clone().chain(shafts.iter().copied());
    let hits_body = |bounds, obstacle: Rect| {
        note_leader(anchor, side, bounds).windows(2).any(|p| {
            p[0].x.max(p[1].x) > obstacle.origin.x
                && p[0].x.min(p[1].x) < right(obstacle)
                && p[0].y.max(p[1].y) > obstacle.origin.y
                && p[0].y.min(p[1].y) < bottom(obstacle)
        })
    };
    let slide = |rect: Rect| {
        if vertical {
            rect.origin.y
        } else {
            rect.origin.x
        }
    };
    let end = |rect: Rect| if vertical { bottom(rect) } else { right(rect) };
    let cross_overlap = |a: Rect, b: Rect| {
        if vertical {
            a.origin.x < right(b) && b.origin.x < right(a)
        } else {
            a.origin.y < bottom(b) && b.origin.y < bottom(a)
        }
    };
    let outward = match side {
        "left" | "top" => -1.0,
        _ => 1.0,
    };
    let mut best = clear.then_some((displacement, baseline));
    for gap in [0.0, 16.0, 32.0, 64.0, 128.0, 192.0, 256.0, 384.0] {
        let mut candidate = desired;
        if vertical {
            candidate.origin.x += outward * gap;
        } else {
            candidate.origin.y += outward * gap;
        }
        let along = slide(candidate);
        let length = end(candidate) - along;
        let mut blocked: Vec<_> = obstacles
            .clone()
            .filter(|&obstacle| cross_overlap(obstacle, candidate))
            .map(|obstacle| (slide(obstacle) - length - 5.0, end(obstacle) + 5.0))
            .collect();
        blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
        let shift = nearest_free_offset(along, &blocked);
        if vertical {
            candidate.origin.y += shift;
        } else {
            candidate.origin.x += shift;
        }
        let cost = gap + shift.abs();
        let extends_search = clear || gap > 128.0;
        if best.is_none_or(|(known, _)| cost < known) {
            let previous = best.map_or(baseline, |(_, bounds)| bounds);
            if !extends_search
                || !bodies
                    .clone()
                    .any(|body| hits_body(candidate, body) && !hits_body(previous, body))
            {
                best = Some((cost, candidate));
            }
        }
    }
    best.map_or(baseline, |(_, bounds)| bounds)
}

fn nearest_free_offset(position: f64, blocked: &[(f64, f64)]) -> f64 {
    let mut merged = None::<(f64, f64)>;
    for &(start, end) in blocked {
        match merged {
            Some((lower, upper)) if start <= upper => {
                merged = Some((lower, upper.max(end)));
            }
            Some((lower, upper)) if lower < position && position < upper => {
                return nearest_edge(position, lower, upper);
            }
            _ => merged = Some((start, end)),
        }
    }
    merged.map_or(0.0, |(lower, upper)| nearest_edge(position, lower, upper))
}

fn nearest_edge(position: f64, lower: f64, upper: f64) -> f64 {
    if position <= lower || position >= upper {
        return 0.0;
    }
    let before = lower - position;
    let after = upper - position;
    if before.abs() < after {
        before
    } else {
        after
    }
}

/// Place targeted notes in the scene, then reserve document annotation bands.
pub fn annotate_measured<Id: Copy>(
    scene: &mut Scene,
    annotations: &[Annotation<Id>],
    measured: &[AnnotationLabel],
    obstacles: &[Rect],
    target: impl Fn(usize, &Annotation<Id>, Id) -> Option<NoteTarget>,
) {
    annotate_measured_avoiding(scene, annotations, measured, obstacles, &[], target);
}

/// Place notes beside their authored targets and keep note bodies clear of
/// connector strokes when an alternative position on the same side exists.
pub fn annotate_measured_avoiding<Id: Copy>(
    scene: &mut Scene,
    annotations: &[Annotation<Id>],
    measured: &[AnnotationLabel],
    obstacles: &[Rect],
    shafts: &[Rect],
    target: impl Fn(usize, &Annotation<Id>, Id) -> Option<NoteTarget>,
) {
    annotate_with_placed_notes(
        scene,
        annotations,
        measured,
        obstacles,
        shafts,
        |_| None,
        target,
    );
}

/// Consume backend note placements when available, retaining scene placement
/// for annotation kinds a layout engine does not handle.
pub fn annotate_with_placed_notes<'a, Id: Copy>(
    scene: &mut Scene,
    annotations: &[Annotation<Id>],
    measured: &[AnnotationLabel],
    obstacles: &[Rect],
    shafts: &[Rect],
    placed: impl Fn(usize) -> Option<&'a PlacedNote>,
    target: impl Fn(usize, &Annotation<Id>, Id) -> Option<NoteTarget>,
) {
    annotate_with_note_anchors(
        scene,
        annotations,
        measured,
        obstacles,
        shafts,
        placed,
        |index, annotation| {
            NoteTarget::from_targets(annotation, |id| target(index, annotation, id))
        },
    );
}

/// Resolve a note to its placed anchor. Outer None denotes a free note.
/// Inner None denotes an attached note whose target is unavailable.
pub fn annotate_with_note_anchors<'a, Id, A: Into<NoteAnchor>>(
    scene: &mut Scene,
    annotations: &[Annotation<Id>],
    measured: &[AnnotationLabel],
    obstacles: &[Rect],
    shafts: &[Rect],
    placed: impl Fn(usize) -> Option<&'a PlacedNote>,
    anchor: impl Fn(usize, &Annotation<Id>) -> Option<Option<A>>,
) {
    if annotations.is_empty() {
        return;
    }
    let mut notes: Vec<_> = (0..annotations.len())
        .filter_map(|index| placed(index).map(|note| note.bounds))
        .collect();
    let mut previous_callouts = std::collections::HashMap::new();
    let mut above = Vec::new();
    let mut below = Vec::new();
    let mut extent = Rect {
        origin: Point::default(),
        size: scene.size,
    };
    let mut latest = std::collections::HashMap::new();
    for (index, annotation) in annotations.iter().enumerate() {
        if annotation.kind != AnnotationKind::Note
            && (annotation.kind != AnnotationKind::Title || !annotation.text.trim().is_empty())
        {
            latest.insert(annotation.kind, index);
        }
    }
    for (index, (annotation, label)) in annotations.iter().zip(measured).enumerate() {
        if annotation.suppressed
            || annotation.kind != AnnotationKind::Note
                && latest.get(&annotation.kind) != Some(&index)
        {
            continue;
        }
        let note_target = (annotation.kind == AnnotationKind::Note)
            .then(|| anchor(index, annotation))
            .flatten();
        if let Some(target) = note_target {
            let Some(target) = target else {
                continue;
            };
            let NoteAnchor {
                primary: first,
                additional,
                tapered,
                dashed,
                leader_tip,
            } = target.into();
            let style = NotePaint::new(&annotation.style, NOTE_FILL, annotation.note_shape);
            let side = annotation.placement.as_str();
            let with_leader = !annotation.without_leader && !matches!(side, "over" | "across");
            let tapered = tapered
                && with_leader
                && matches!(style.shape, NoteShape::Default | NoteShape::Folded);
            let mut leader_style = style;
            let geometry = placed(index);
            if dashed || annotation.note_alias.is_some() && geometry.is_none() {
                leader_style.dash = Some(diagrs_core::DashPattern::DASHED);
            }
            if let Some(geometry) = geometry {
                let pointer = geometry.leader.first().filter(|_| tapered).map(|&tip| {
                    let mut pointer = NotePointer::new(first.bounds, side, geometry.bounds);
                    pointer.points[1] = tip;
                    pointer
                });
                if with_leader && pointer.is_none() {
                    paint_leader(
                        scene,
                        first.occurrence,
                        &geometry.leader,
                        leader_style,
                        !dashed,
                    );
                }
                paint_note_body_with_tip(
                    scene,
                    first.occurrence,
                    label.clone(),
                    style,
                    geometry.bounds,
                    pointer,
                );
                continue;
            }
            let anchor = first.bounds;
            let (bounds, pointer) = if tapered {
                let side = match side {
                    "left" | "top" | "bottom" => side,
                    _ => "right",
                };
                let key = (first.occurrence, side);
                let bounds = callout_bounds(
                    label,
                    anchor,
                    side,
                    obstacles,
                    shafts,
                    &notes,
                    previous_callouts.get(&key).copied(),
                );
                previous_callouts.insert(key, bounds);
                (bounds, Some(NotePointer::new(anchor, side, bounds)))
            } else {
                (
                    note_bounds_avoiding(label, anchor, side, obstacles, &notes, shafts),
                    None,
                )
            };
            if with_leader && pointer.is_none() {
                let mut leader = note_leader(anchor, &annotation.placement, bounds);
                if let Some(tip) = leader_tip {
                    leader[0] = tip;
                }
                paint_leader(scene, first.occurrence, &leader, leader_style, !dashed);
                for target in additional {
                    let side = note_side_towards(target.bounds, bounds);
                    paint_leader(
                        scene,
                        target.occurrence,
                        &note_leader(target.bounds, side, bounds),
                        leader_style,
                        !dashed,
                    );
                }
            }
            paint_note_body_with_tip(
                scene,
                first.occurrence,
                label.clone(),
                style,
                bounds,
                pointer,
            );
            notes.push(bounds);
            extent = envelope(extent, note_extent(bounds));
            continue;
        }
        let label = label.clone();
        if matches!(
            annotation.kind,
            AnnotationKind::Title | AnnotationKind::Header
        ) || annotation.kind == AnnotationKind::Legend
            && annotation
                .placement
                .split_whitespace()
                .next()
                .is_some_and(|side| side.eq_ignore_ascii_case("top"))
        {
            above.push((label, annotation));
        } else {
            below.push((label, annotation));
        }
    }

    scene.size = extent.size;
    translate(
        scene,
        Point {
            x: -extent.origin.x,
            y: -extent.origin.y,
        },
    );
    above.sort_by_key(|(_, annotation)| match annotation.kind {
        AnnotationKind::Header => 0,
        AnnotationKind::Title => 1,
        _ => 2,
    });
    below.sort_by_key(|(_, annotation)| match annotation.kind {
        AnnotationKind::Legend => 1,
        AnnotationKind::Caption => 2,
        AnnotationKind::Footer => 3,
        _ => 0,
    });
    let width = above
        .iter()
        .chain(&below)
        .map(|(label, annotation)| {
            let (padding, margin) = band_insets(annotation);
            let right_inset = if annotation.kind == AnnotationKind::Note
                && annotation.note_shape == NoteShape::Folded
                && !annotation.style.has_transparent_stroke()
            {
                let stroke_width = annotation
                    .style
                    .stroke_width
                    .as_ref()
                    .map_or(1.0, |v| v.value);
                INSET.max(FOLDED_NOTE_RIGHT_INSET + stroke_width / 2.0)
            } else {
                INSET
            };
            label.size.width
                + padding.left
                + padding.right
                + margin.left
                + margin.right
                + (INSET + right_inset)
        })
        .fold(scene.size.width, f64::max);
    let mut y = 0.0;
    let mut bands = Vec::new();
    for (items, above_diagram) in [(above, true), (below, false)] {
        if !above_diagram {
            y += scene.size.height;
        }
        for (label, annotation) in items {
            let (padding, margin) = band_insets(annotation);
            if styled_band(annotation) {
                let outer =
                    label.size.width + padding.left + padding.right + margin.left + margin.right;
                let origin = Point {
                    x: band_x(annotation, width, outer) + margin.left,
                    y: y + INSET + margin.top,
                };
                let bounds = Rect {
                    origin,
                    size: Size {
                        width: label.size.width + padding.left + padding.right,
                        height: label.size.height + padding.top + padding.bottom,
                    },
                };
                if let Some(frame) = band_frame(annotation, bounds) {
                    bands.push(frame);
                }
                bands.push(label.place(
                    origin.offset(Point {
                        x: padding.left,
                        y: padding.top,
                    }),
                    None,
                ));
                y += bounds.size.height + margin.top + margin.bottom + 2.0 * INSET;
                continue;
            }
            let origin = Point {
                x: band_x(annotation, width, label.size.width),
                y: y + INSET,
            };
            y += label.size.height + 2.0 * INSET;
            if matches!(
                annotation.kind,
                AnnotationKind::Note | AnnotationKind::Legend
            ) {
                let bounds = Rect {
                    origin: origin.offset(Point { x: -5.0, y: -4.0 }),
                    size: Size {
                        width: label.size.width + 10.0,
                        height: label.size.height + 8.0,
                    },
                };
                if annotation.kind == AnnotationKind::Legend {
                    let style = &annotation.style;
                    bands.push(Item {
                        occurrence: None,
                        paint: Paint::frame(
                            bounds,
                            style
                                .corner_radius
                                .as_ref()
                                .map_or(7.5, |value| value.value),
                            style.fill.as_ref().map(|value| value.value.into()),
                            style
                                .stroke
                                .as_ref()
                                .map_or(Color::BLACK, |value| value.value.into()),
                        ),
                    });
                } else {
                    let folded = annotation.note_shape == NoteShape::Folded;
                    let mut bounds = bounds;
                    let default_fill = if folded {
                        // Keep the text origin and reserve room to its right for the seam.
                        bounds.size.width += FOLDED_NOTE_RIGHT_INSET - 5.0;
                        NOTE_FILL
                    } else {
                        LightTheme::GROUP
                    };
                    let paint =
                        NotePaint::new(&annotation.style, default_fill, annotation.note_shape);
                    if paint.folded || annotation.note_shape != NoteShape::Default {
                        paint.draw(&mut bands, None, bounds);
                    } else {
                        bands.push(box_item(None, bounds, LightTheme::GROUP, LightTheme::GROUP));
                    }
                }
            } else if let Some(fill) = &annotation.style.fill {
                let fill = fill.value.into();
                let bounds = Rect {
                    origin,
                    size: label.size,
                };
                bands.push(match annotation.style.fill_end {
                    Some(end) => Item {
                        occurrence: None,
                        paint: Paint::gradient_box(
                            bounds,
                            fill,
                            end,
                            Some(
                                annotation
                                    .style
                                    .stroke
                                    .as_ref()
                                    .map_or(fill, |value| value.value.into()),
                            ),
                        ),
                    },
                    None => box_item(None, bounds, fill, fill),
                });
            }
            bands.push(label.place(origin, None));
        }
        if above_diagram {
            translate(scene, Point { x: 0.0, y });
        }
    }
    scene.items.extend(bands);
    scene.size = Size { width, height: y };
}

fn styled_band<Id>(annotation: &Annotation<Id>) -> bool {
    let style = &annotation.style;
    matches!(
        annotation.kind,
        AnnotationKind::Title | AnnotationKind::Caption | AnnotationKind::Legend
    ) && (style.padding.is_some()
        || style.margin.is_some()
        || style.corner_radius.is_some()
        || style.stroke.is_some()
        || style.has_transparent_stroke()
        || style.stroke_width.is_some()
        || style.dash.is_some()
        || style.fill_opacity.is_some())
}

fn band_insets<Id>(annotation: &Annotation<Id>) -> (Insets, Insets) {
    if !styled_band(annotation) {
        return (Insets::default(), Insets::default());
    }
    let style = &annotation.style;
    let padding = style.padding.as_ref().map_or_else(
        || {
            if annotation.kind == AnnotationKind::Legend {
                Insets {
                    top: 4.0,
                    right: 5.0,
                    bottom: 4.0,
                    left: 5.0,
                }
            } else {
                Insets::default()
            }
        },
        |v| v.value,
    );
    (
        padding,
        style.margin.as_ref().map_or(Insets::default(), |v| v.value),
    )
}

fn band_frame<Id>(annotation: &Annotation<Id>, bounds: Rect) -> Option<Item> {
    let style = &annotation.style;
    let fill = style.fill.as_ref().map(|v| v.value.into());
    let stroke = if style.has_transparent_stroke() {
        None
    } else {
        style
            .stroke
            .as_ref()
            .map(|v| v.value.into())
            .or_else(|| (annotation.kind == AnnotationKind::Legend).then_some(Color::BLACK))
    };
    if fill.is_none() && stroke.is_none() {
        return None;
    }
    let Paint::Path { commands, .. } = Paint::frame(
        bounds,
        style.corner_radius.as_ref().map_or(0.0, |v| v.value),
        fill,
        stroke.unwrap_or(Color::BLACK),
    ) else {
        unreachable!("annotation frame")
    };
    Some(Item {
        occurrence: None,
        paint: Paint::patterned_path(
            commands,
            fill,
            style.fill_end,
            stroke,
            style.stroke_width.as_ref().map_or(1.0, |v| v.value),
            style.dash.as_ref().and_then(|v| v.value),
        )
        .with_stroke_opacity(style.stroke_alpha())
        .with_fill_opacity(style.fill_opacity.as_ref().map(|opacity| opacity.value)),
    })
}

fn band_x<Id>(annotation: &Annotation<Id>, width: f64, text_width: f64) -> f64 {
    if annotation.kind == AnnotationKind::Note {
        return INSET;
    }
    let alignment = annotation
        .placement
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .find(|token| matches!(token.as_str(), "left" | "center" | "right"));
    match alignment.as_deref() {
        Some("left") => INSET,
        Some("right") => width - INSET - text_width,
        _ => {
            use diagrs_core::rich_text::TextAlign;
            let alignment = annotation
                .style
                .horizontal_alignment
                .as_ref()
                .map(|value| value.value);
            match alignment {
                Some(TextAlign::Left) => INSET,
                Some(TextAlign::Right) => width - INSET - text_width,
                None if annotation.kind == AnnotationKind::Header => width - INSET - text_width,
                _ => (width - text_width) / 2.0,
            }
        }
    }
}

fn note_side_towards(anchor: Rect, body: Rect) -> &'static str {
    let dx = body.origin.x + body.size.width / 2.0 - anchor.origin.x - anchor.size.width / 2.0;
    let dy = body.origin.y + body.size.height / 2.0 - anchor.origin.y - anchor.size.height / 2.0;
    if dx.abs() >= dy.abs() {
        if dx < 0.0 {
            "left"
        } else {
            "right"
        }
    } else if dy < 0.0 {
        "top"
    } else {
        "bottom"
    }
}

fn note_leader(anchor: Rect, side: &str, bounds: Rect) -> [Point; 4] {
    let size = bounds.size;
    let center = anchor.origin.offset(Point {
        x: anchor.size.width / 2.0,
        y: anchor.size.height / 2.0,
    });
    let vertical = !matches!(side, "top" | "bottom");
    let (start, end) = match side {
        "left" => (
            Point {
                x: anchor.origin.x,
                y: center.y,
            },
            Point {
                x: right(bounds),
                y: bounds.origin.y + size.height / 2.0,
            },
        ),
        "top" => (
            Point {
                x: center.x,
                y: anchor.origin.y,
            },
            Point {
                x: bounds.origin.x + size.width / 2.0,
                y: bottom(bounds),
            },
        ),
        "bottom" => (
            Point {
                x: center.x,
                y: bottom(anchor),
            },
            Point {
                x: bounds.origin.x + size.width / 2.0,
                y: bounds.origin.y,
            },
        ),
        _ => (
            Point {
                x: right(anchor),
                y: center.y,
            },
            Point {
                x: bounds.origin.x,
                y: bounds.origin.y + size.height / 2.0,
            },
        ),
    };
    let corner = if vertical {
        Point {
            x: (start.x + end.x) / 2.0,
            y: start.y,
        }
    } else {
        Point {
            x: start.x,
            y: (start.y + end.y) / 2.0,
        }
    };
    let bend = if vertical {
        Point {
            x: corner.x,
            y: end.y,
        }
    } else {
        Point {
            x: end.x,
            y: corner.y,
        }
    };
    [start, corner, bend, end]
}

fn paint_leader(
    scene: &mut Scene,
    id: OccurrenceId,
    route: &[Point],
    style: NotePaint,
    mark_target: bool,
) {
    let Some(border) = style.border else {
        return;
    };
    let Some((&start, rest)) = route.split_first() else {
        return;
    };
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::patterned_path(
            std::iter::once(PathCommand::Move(start))
                .chain(rest.iter().copied().map(PathCommand::Line))
                .collect(),
            None,
            None,
            Some(border),
            style.stroke_width,
            style.dash,
        )
        .with_stroke_opacity(style.stroke_opacity),
    });
    if !mark_target {
        return;
    }
    let marker = box_item(
        Some(id),
        Rect {
            origin: start.offset(Point { x: -1.5, y: -1.5 }),
            size: Size {
                width: 3.0,
                height: 3.0,
            },
        },
        border,
        border,
    );
    scene.items.push(Item {
        paint: marker
            .paint
            .with_stroke_opacity(style.stroke_opacity)
            .with_fill_opacity(style.stroke_opacity),
        ..marker
    });
}

fn paint_note_body_with_tip(
    scene: &mut Scene,
    id: OccurrenceId,
    label: AnnotationLabel,
    appearance: NotePaint,
    bounds: Rect,
    pointer: Option<NotePointer>,
) {
    appearance.draw_with_tip(&mut scene.items, Some(id), bounds, pointer);
    let left_inset = if appearance.shape == NoteShape::Folded {
        // Use the existing horizontal padding to clear the fold seam without
        // changing note bounds or the geometry of the attachment.
        let min_left = 2.0 * NOTE_SIDE_INSET - FOLDED_NOTE_RIGHT_INSET;
        (bounds.size.width - label.size.width - FOLDED_NOTE_RIGHT_INSET)
            .clamp(min_left, NOTE_SIDE_INSET)
    } else {
        NOTE_SIDE_INSET
    };
    scene.items.push(label.place(
        bounds.origin.offset(Point {
            x: left_inset,
            y: 6.0,
        }),
        Some(id),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relationship_note_midpoint_skips_unpainted_gaps() {
        let left = [Point { x: 0.0, y: 0.0 }, Point { x: 10.0, y: 0.0 }];
        let right = [Point { x: 90.0, y: 0.0 }, Point { x: 110.0, y: 0.0 }];
        let target = NoteTarget::relationship_paths(
            OccurrenceId(7),
            [left.as_slice(), right.as_slice()].into_iter(),
            None,
        )
        .unwrap();
        assert_eq!(target.bounds.origin, Point { x: 95.0, y: 0.0 });
    }

    #[test]
    fn attached_note_uses_nearest_clear_position_on_its_authored_side() {
        let label = AnnotationLabel {
            size: Size {
                width: 40.0,
                height: 20.0,
            },
            items: Vec::new(),
        };
        let anchor = Rect {
            origin: Point { x: 30.0, y: 80.0 },
            size: Size {
                width: 25.0,
                height: 40.0,
            },
        };
        let desired = label.note_bounds(anchor, "right", &[], &[]);
        let shaft = Rect {
            origin: Point {
                x: desired.origin.x,
                y: bottom(desired) - 3.0,
            },
            size: Size {
                width: 250.0,
                height: 2.0,
            },
        };
        let moved = note_bounds_avoiding(&label, anchor, "right", &[], &[], &[shaft]);
        assert_eq!(moved.origin.x, desired.origin.x);
        assert!(moved.origin.y < desired.origin.y);
        assert!(!overlaps(moved, shaft));
        assert_eq!(
            note_bounds_avoiding(&label, anchor, "over", &[], &[], &[shaft]),
            label.note_bounds(anchor, "over", &[], &[])
        );
    }

    #[test]
    fn crowded_note_side_keeps_a_clear_leader_around_a_card() {
        let label = AnnotationLabel {
            size: Size {
                width: 40.0,
                height: 20.0,
            },
            items: Vec::new(),
        };
        let anchor = Rect {
            origin: Point { x: 30.0, y: 230.0 },
            size: Size {
                width: 25.0,
                height: 40.0,
            },
        };
        let desired = label.note_bounds(anchor, "right", &[], &[]);
        let wall = Rect {
            origin: Point {
                x: desired.origin.x,
                y: 0.0,
            },
            size: Size {
                width: 175.0,
                height: 500.0,
            },
        };
        let shaft = Rect {
            origin: Point {
                x: desired.origin.x,
                y: 700.0,
            },
            size: Size {
                width: 500.0,
                height: 2.0,
            },
        };
        let baseline = label.note_bounds(anchor, "right", &[wall], &[]);
        assert!(baseline.origin.y - desired.origin.y > 200.0);
        let moved = note_bounds_avoiding(&label, anchor, "right", &[wall], &[], &[shaft]);
        assert_eq!(moved.origin.x, baseline.origin.x);

        let corridor = [
            Rect {
                size: Size {
                    height: 242.0,
                    ..wall.size
                },
                ..wall
            },
            Rect {
                origin: Point {
                    y: 258.0,
                    ..wall.origin
                },
                size: Size {
                    height: 242.0,
                    ..wall.size
                },
            },
        ];
        let moved = note_bounds_avoiding(&label, anchor, "right", &corridor, &[], &[shaft]);
        assert_eq!(moved.origin.y, desired.origin.y);
        assert!(moved.origin.x > right(wall));
    }
}
