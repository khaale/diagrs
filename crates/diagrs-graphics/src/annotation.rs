use diagrs_core::{
    rich_text::{inline_text, Inline, RichBlock, TextStyle},
    Annotation, AnnotationKind, Hyperlink, Sprite,
};

use crate::{
    Color, Font, Item, LightTheme, MeasuredText, OccurrenceId, Paint, PathCommand, Point, Rect,
    Scene, Size,
};

const INSET: f64 = 12.0;
const NOTE_GAP: f64 = 22.0;
const NOTE_PADDING_Y: f64 = 12.0;
const ANNOTATION_WRAP: f64 = 360.0;
const NOTE_FILL: Color = Color(255, 249, 218);
const LINK_INK: Color = Color(0, 76, 158);

/// Bounds in the family's placed coordinate space.
#[derive(Clone, Copy)]
pub struct NoteTarget {
    pub occurrence: OccurrenceId,
    pub bounds: Rect,
}

pub fn paint_link(
    scene: &mut Scene,
    id: OccurrenceId,
    origin: Point,
    text: &MeasuredText,
    link: &Hyperlink,
) {
    scene
        .items
        .push(link_item(Some(id), origin, text.clone(), link));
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
) -> Item {
    let mut items = Vec::new();
    for line in &text.lines {
        let start = origin.offset(Point {
            x: 0.0,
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
        let size = if annotation.kind == AnnotationKind::Title {
            21.0
        } else {
            LightTheme::LABEL_SIZE
        };
        let width = width.unwrap_or(ANNOTATION_WRAP);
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
            if !legacy_link {
                let text = font.measure_rich(document, size, width, &TextStyle::default(), sprites);
                return Self {
                    size: text.size,
                    items: vec![text_item(id, Point::default(), text, LightTheme::INK)],
                };
            }
        }
        let text = font.measure(&annotation.display, size, width);
        if annotation.links.is_empty() || text.lines.is_empty() {
            return Self {
                size: text.size,
                items: vec![text_item(id, Point::default(), text, LightTheme::INK)],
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
            let mut x = 0.0;
            let mut draw = |chunk: &str, link: Option<&Hyperlink>| {
                if chunk.is_empty() {
                    return;
                }
                let measured = font.measure(chunk, size, f64::INFINITY);
                let origin = Point {
                    x,
                    y: row as f64 * advance,
                };
                x += measured.size.width;
                items.push(match link {
                    Some(link) => link_item(id, origin, measured, link),
                    None => text_item(id, origin, measured, LightTheme::INK),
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

fn overlaps(first: Rect, second: Rect) -> bool {
    first.origin.x < right(second) + 4.0
        && right(first) + 4.0 > second.origin.x
        && first.origin.y < bottom(second) + 4.0
        && bottom(first) + 4.0 > second.origin.y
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

/// Place targeted notes in the scene, then reserve document annotation bands.
pub fn annotate_measured<Id: Copy>(
    scene: &mut Scene,
    annotations: &[Annotation<Id>],
    measured: &[AnnotationLabel],
    obstacles: &[Rect],
    target: impl Fn(usize, &Annotation<Id>, Id) -> Option<NoteTarget>,
) {
    if annotations.is_empty() {
        return;
    }
    let mut notes = Vec::new();
    let mut above = Vec::new();
    let mut below = Vec::new();
    let mut extent = Rect {
        origin: Point::default(),
        size: scene.size,
    };
    for (index, (annotation, label)) in annotations.iter().zip(measured).enumerate() {
        if annotation.kind == AnnotationKind::Note && !annotation.targets.is_empty() {
            let mut targets = annotation
                .targets
                .iter()
                .filter_map(|&id| target(index, annotation, id));
            let Some(first) = targets.next() else {
                continue;
            };
            let anchor = if annotation.placement == "over" {
                targets.fold(first.bounds, |span, item| envelope(span, item.bounds))
            } else {
                first.bounds
            };
            let label = label.clone();
            let bounds = paint_note(
                scene,
                first.occurrence,
                anchor,
                &annotation.placement,
                label,
                obstacles
                    .iter()
                    .copied()
                    .filter(|&rect| !contains(rect, anchor))
                    .chain(notes.iter().copied()),
            );
            notes.push(bounds);
            extent = envelope(
                extent,
                Rect {
                    origin: bounds.origin.offset(Point {
                        x: -INSET,
                        y: -INSET,
                    }),
                    size: Size {
                        width: bounds.size.width + 2.0 * INSET,
                        height: bounds.size.height + 2.0 * INSET,
                    },
                },
            );
            continue;
        }
        let label = label.clone();
        if matches!(
            annotation.kind,
            AnnotationKind::Title | AnnotationKind::Header
        ) {
            above.push((label, annotation.kind));
        } else {
            below.push((label, annotation.kind));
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
    let mut width = scene.size.width;
    let mut y = 0.0;
    let mut bands = Vec::new();
    for (items, above_diagram) in [(above, true), (below, false)] {
        if !above_diagram {
            y += scene.size.height;
        }
        for (label, kind) in items {
            let origin = Point {
                x: INSET,
                y: y + INSET,
            };
            width = width.max(label.size.width + 2.0 * INSET);
            y += label.size.height + 2.0 * INSET;
            if matches!(kind, AnnotationKind::Note | AnnotationKind::Legend) {
                bands.push(box_item(
                    None,
                    Rect {
                        origin: origin.offset(Point { x: -5.0, y: -4.0 }),
                        size: Size {
                            width: label.size.width + 10.0,
                            height: label.size.height + 8.0,
                        },
                    },
                    LightTheme::GROUP,
                    LightTheme::GROUP,
                ));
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

fn paint_note(
    scene: &mut Scene,
    id: OccurrenceId,
    anchor: Rect,
    side: &str,
    label: AnnotationLabel,
    obstacles: impl Iterator<Item = Rect> + Clone,
) -> Rect {
    let over = side == "over";
    let size = Size {
        width: (label.size.width + 16.0).max(if over { anchor.size.width + 16.0 } else { 0.0 }),
        height: label.size.height + NOTE_PADDING_Y,
    };
    let center = anchor.origin.offset(Point {
        x: anchor.size.width / 2.0,
        y: anchor.size.height / 2.0,
    });
    let mut bounds = Rect {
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
            "over" => Point {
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
    while let Some(obstacle) = obstacles.clone().find(|&rect| overlaps(rect, bounds)) {
        if vertical {
            bounds.origin.y = bottom(obstacle) + 5.0;
        } else {
            bounds.origin.x = right(obstacle) + 5.0;
        }
    }

    if !over {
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
        scene.items.push(Item {
            occurrence: Some(id),
            paint: Paint::Path {
                commands: vec![
                    PathCommand::Move(start),
                    PathCommand::Line(corner),
                    PathCommand::Line(bend),
                    PathCommand::Line(end),
                ],
                fill: None,
                stroke: Some(LightTheme::LINE),
            },
        });
        scene.items.push(box_item(
            Some(id),
            Rect {
                origin: start.offset(Point { x: -1.5, y: -1.5 }),
                size: Size {
                    width: 3.0,
                    height: 3.0,
                },
            },
            LightTheme::LINE,
            LightTheme::LINE,
        ));
    }
    scene
        .items
        .push(box_item(Some(id), bounds, NOTE_FILL, LightTheme::LINE));
    scene
        .items
        .push(label.place(bounds.origin.offset(Point { x: 8.0, y: 6.0 }), Some(id)));
    bounds
}
