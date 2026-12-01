use diagrs_core::{Annotation, AnnotationKind};

use crate::{Color, Font, Item, MeasuredText, OccurrenceId, Paint, Point, Rect, Scene, Size};

/// Visual roles shared by the default family presenters.
pub struct LightTheme;

impl LightTheme {
    pub const CANVAS: Color = Color(255, 255, 255);
    pub const ELEMENT: Color = Color(247, 250, 252);
    pub const GROUP: Color = Color(231, 240, 249);
    pub const ACCENT: Color = Color(174, 218, 227);
    pub const INK: Color = Color(30, 42, 57);
    pub const LINE: Color = Color(70, 91, 115);
    pub const MUTED_LINE: Color = Color(121, 142, 164);
    pub const LABEL_SIZE: f64 = 14.0;
    pub const GROUP_SIZE: f64 = 16.0;
    pub const EDGE_SIZE: f64 = 13.0;
    pub const LABEL_BACKING_PADDING: Size = Size {
        width: 3.0,
        height: 1.0,
    };

    pub fn canvas(scene: &mut Scene, color: Color) {
        scene.items.insert(
            0,
            solid(
                None,
                Rect {
                    origin: Point::default(),
                    size: scene.size,
                },
                color,
            ),
        );
    }

    pub fn label_backing(
        scene: &mut Scene,
        id: OccurrenceId,
        origin: Point,
        label: &MeasuredText,
        fill: Color,
    ) {
        let padding = Self::LABEL_BACKING_PADDING;
        scene.items.push(solid(
            Some(id),
            Rect {
                origin: origin.offset(Point {
                    x: -padding.width,
                    y: -padding.height,
                }),
                size: Size {
                    width: label.size.width + 2.0 * padding.width,
                    height: label.size.height + 2.0 * padding.height,
                },
            },
            fill,
        ));
    }
}

fn solid(occurrence: Option<OccurrenceId>, bounds: Rect, color: Color) -> Item {
    Item {
        occurrence,
        paint: Paint::Box {
            bounds,
            fill: color,
            stroke: color,
        },
    }
}

/// Arrange document text around the placed view using the caller's font.
pub fn annotate<Id: Copy>(
    scene: &mut Scene,
    annotations: &[Annotation<Id>],
    font: &Font,
    target: impl Fn(Id) -> Option<OccurrenceId>,
) {
    if annotations.is_empty() {
        return;
    }
    const INSET: f64 = 12.0;
    let mut above = Vec::new();
    let mut below = Vec::new();
    for annotation in annotations {
        let heading = matches!(annotation.kind, AnnotationKind::Title);
        let text = font.measure(
            &annotation.display,
            if heading {
                21.0
            } else {
                LightTheme::LABEL_SIZE
            },
            360.0,
        );
        let occurrence = annotation.targets.first().and_then(|&id| target(id));
        if matches!(
            annotation.kind,
            AnnotationKind::Title | AnnotationKind::Header
        ) {
            above.push((occurrence, text, annotation.kind));
        } else {
            below.push((occurrence, text, annotation.kind));
        }
    }
    let mut y = 0.0;
    let mut width = scene.size.width;
    let mut after = Vec::new();
    for (items, diagram_gap) in [(above, 0.0), (below, scene.size.height)] {
        y += diagram_gap;
        for (occurrence, text, kind) in items {
            let origin = Point {
                x: INSET,
                y: y + INSET,
            };
            width = width.max(text.size.width + 2.0 * INSET);
            y += text.size.height + 2.0 * INSET;
            if matches!(kind, AnnotationKind::Note | AnnotationKind::Legend) {
                after.push(solid(
                    occurrence,
                    Rect {
                        origin: origin.offset(Point { x: -5.0, y: -4.0 }),
                        size: Size {
                            width: text.size.width + 10.0,
                            height: text.size.height + 8.0,
                        },
                    },
                    LightTheme::GROUP,
                ));
            }
            after.push(Item {
                occurrence,
                paint: Paint::Text {
                    origin,
                    text,
                    fill: LightTheme::INK,
                },
            });
        }
        if diagram_gap == 0.0 && y > 0.0 {
            let items = std::mem::take(&mut scene.items);
            scene.items.push(Item {
                occurrence: None,
                paint: Paint::Group {
                    offset: Point { x: 0.0, y },
                    clip: None,
                    items,
                },
            });
        }
    }
    scene.items.extend(after);
    scene.size = Size { width, height: y };
}
