use crate::{Color, Item, MeasuredText, OccurrenceId, Paint, Point, Rect, Scene, Size};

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

    pub fn styled_canvas(scene: &mut Scene, color: Color, style: &diagrs_core::CanvasDecoration) {
        scene.fit_shadows();
        if style.transparent.as_ref().is_some_and(|value| value.value) {
            return;
        }
        if let Some(end) = style.gradient {
            let paint = Paint::gradient_box(
                Rect {
                    origin: Point::default(),
                    size: scene.size,
                },
                color,
                end,
                None,
            )
            .with_fill_opacity(style.opacity.as_ref().map(|opacity| opacity.value));
            scene.items.insert(
                0,
                Item {
                    occurrence: None,
                    paint,
                },
            );
            return;
        }
        if let Some(opacity) = style
            .opacity
            .as_ref()
            .filter(|opacity| opacity.value < u8::MAX)
        {
            scene.items.insert(
                0,
                Item {
                    occurrence: None,
                    paint: Paint::TranslucentBox {
                        bounds: Rect {
                            origin: Point::default(),
                            size: scene.size,
                        },
                        fill: color,
                        opacity: opacity.value,
                    },
                },
            );
            return;
        }
        Self::canvas(scene, color);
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
