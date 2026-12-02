use diagrs_core::{GradientDirection, GradientStop};

use crate::{MeasuredText, OccurrenceId};

/// Logical pixel coordinates, with x increasing rightwards and y downwards.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn offset(self, by: Self) -> Self {
        Self {
            x: self.x + by.x,
            y: self.y + by.y,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8);

impl From<[u8; 3]> for Color {
    fn from([r, g, b]: [u8; 3]) -> Self {
        Self(r, g, b)
    }
}

impl Color {
    pub const BLACK: Self = Self(0, 0, 0);
    pub const WHITE: Self = Self(255, 255, 255);
}

#[derive(Clone, Debug)]
pub struct Line {
    pub start: Point,
    pub end: Point,
    pub occurrence: Option<OccurrenceId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathCommand {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathFill {
    Solid(Color),
    SolidAlpha {
        color: Color,
        opacity: u8,
    },
    Gradient {
        start: Color,
        end: Color,
        direction: GradientDirection,
        start_opacity: Option<u8>,
        end_opacity: Option<u8>,
    },
}

#[derive(Clone, Debug)]
pub enum Paint {
    Box {
        bounds: Rect,
        fill: Color,
        stroke: Color,
    },
    TranslucentBox {
        bounds: Rect,
        fill: Color,
        opacity: u8,
    },
    Path {
        commands: Vec<PathCommand>,
        fill: Option<Color>,
        stroke: Option<Color>,
    },
    StyledPath {
        commands: Vec<PathCommand>,
        fill: Option<PathFill>,
        stroke: Option<(Color, f64)>,
        stroke_opacity: Option<u8>,
        dash: Option<diagrs_core::DashPattern>,
    },
    /// A translucent shadow behind a surface, expressed as a logical pixel offset.
    Shadowed {
        offset: f64,
        bounds: Rect,
        items: Vec<Item>,
    },
    /// Paint child items in order. The clip and children use group-local coordinates.
    Group {
        offset: Point,
        clip: Option<Rect>,
        items: Vec<Item>,
    },
    /// Navigation only. Child items render normally in a raster export.
    Link {
        destination: String,
        label: Option<String>,
        items: Vec<Item>,
    },
    Text {
        origin: Point,
        text: MeasuredText,
        fill: Color,
    },
}

impl Paint {
    /// Draw a path using the existing solid primitive when it carries no additional styling.
    pub fn styled_path(
        commands: Vec<PathCommand>,
        fill: Option<Color>,
        fill_end: Option<GradientStop>,
        stroke: Option<Color>,
        stroke_width: f64,
    ) -> Self {
        Self::patterned_path(commands, fill, fill_end, stroke, stroke_width, None)
    }

    pub fn patterned_path(
        commands: Vec<PathCommand>,
        fill: Option<Color>,
        fill_end: Option<GradientStop>,
        stroke: Option<Color>,
        stroke_width: f64,
        dash: Option<diagrs_core::DashPattern>,
    ) -> Self {
        if fill_end.is_none() && stroke_width == 1.0 && dash.is_none() {
            return Self::Path {
                commands,
                fill,
                stroke,
            };
        }
        let fill = fill.map(|top| {
            fill_end.map_or(PathFill::Solid(top), |end| PathFill::Gradient {
                start: top,
                end: end.color.into(),
                direction: end.direction,
                start_opacity: None,
                end_opacity: end.opacity,
            })
        });
        Self::StyledPath {
            commands,
            fill,
            stroke: stroke.map(|color| (color, stroke_width)),
            stroke_opacity: None,
            dash,
        }
    }

    /// Suppress strokes in a surface without removing its fill or shadow.
    pub fn clear_stroke(&mut self) {
        match self {
            Self::Box { bounds, fill, .. } => {
                *self = Self::TranslucentBox {
                    bounds: *bounds,
                    fill: *fill,
                    opacity: u8::MAX,
                };
            }
            Self::Path { stroke, .. } => *stroke = None,
            Self::StyledPath { stroke, .. } => *stroke = None,
            Self::Shadowed { items, .. } | Self::Group { items, .. } | Self::Link { items, .. } => {
                for item in items {
                    item.paint.clear_stroke();
                }
            }
            Self::TranslucentBox { .. } | Self::Text { .. } => {}
        }
    }

    pub fn with_transparent_stroke(mut self, transparent: bool) -> Self {
        if transparent {
            self.clear_stroke();
        }
        self
    }

    /// Change the opacity of a stroke independently of its fill.
    pub fn with_stroke_opacity(mut self, opacity: Option<u8>) -> Self {
        if let Some(opacity) = opacity {
            self.set_stroke_opacity(opacity);
        }
        self
    }

    pub fn set_stroke_opacity(&mut self, opacity: u8) {
        let alpha = (opacity < u8::MAX).then_some(opacity);
        match self {
            Self::Box {
                bounds,
                fill,
                stroke,
            } if alpha.is_some() => {
                *self = Self::frame(*bounds, 0.0, Some(*fill), *stroke).with_stroke_opacity(alpha);
            }
            Self::Path {
                commands,
                fill,
                stroke: Some(stroke),
            } if alpha.is_some() => {
                *self = Self::StyledPath {
                    commands: std::mem::take(commands),
                    fill: fill.map(PathFill::Solid),
                    stroke: Some((*stroke, 1.0)),
                    stroke_opacity: alpha,
                    dash: None,
                };
            }
            Self::StyledPath { stroke_opacity, .. } => *stroke_opacity = alpha,
            Self::Shadowed { items, .. } | Self::Group { items, .. } | Self::Link { items, .. } => {
                for item in items {
                    item.paint.set_stroke_opacity(opacity);
                }
            }
            _ => {}
        }
    }

    /// Change the opacity of a fill independently of its outline.
    pub fn with_fill_opacity(self, opacity: Option<u8>) -> Self {
        let Some(opacity) = opacity else {
            return self;
        };
        let partial = opacity < u8::MAX;
        let update = |fill| match fill {
            PathFill::Solid(color) | PathFill::SolidAlpha { color, .. } if !partial => {
                PathFill::Solid(color)
            }
            PathFill::Solid(color) | PathFill::SolidAlpha { color, .. } => {
                PathFill::SolidAlpha { color, opacity }
            }
            PathFill::Gradient {
                start,
                end,
                direction,
                end_opacity,
                ..
            } => PathFill::Gradient {
                start,
                end,
                direction,
                start_opacity: partial.then_some(opacity),
                end_opacity,
            },
        };
        match self {
            Self::TranslucentBox { bounds, fill, .. } => Self::TranslucentBox {
                bounds,
                fill,
                opacity,
            },
            Self::Box {
                bounds,
                fill,
                stroke,
            } if partial => {
                Self::frame(bounds, 0.0, Some(fill), stroke).with_fill_opacity(Some(opacity))
            }
            Self::Path {
                commands,
                fill: Some(color),
                stroke,
            } if partial => Self::StyledPath {
                commands,
                fill: Some(update(PathFill::Solid(color))),
                stroke: stroke.map(|color| (color, 1.0)),
                stroke_opacity: None,
                dash: None,
            },
            Self::StyledPath {
                commands,
                fill,
                stroke,
                stroke_opacity,
                dash,
            } => Self::StyledPath {
                commands,
                fill: fill.map(update),
                stroke,
                stroke_opacity,
                dash,
            },
            paint => paint,
        }
    }

    /// A rectangular surface with a two-stop gradient.
    pub fn gradient_box(
        bounds: Rect,
        top: Color,
        bottom: GradientStop,
        stroke: Option<Color>,
    ) -> Self {
        let Point { x, y } = bounds.origin;
        let right = x + bounds.size.width;
        let bottom_y = y + bounds.size.height;
        Self::styled_path(
            vec![
                PathCommand::Move(bounds.origin),
                PathCommand::Line(Point { x: right, y }),
                PathCommand::Line(Point {
                    x: right,
                    y: bottom_y,
                }),
                PathCommand::Line(Point { x, y: bottom_y }),
                PathCommand::Close,
            ],
            Some(top),
            Some(bottom),
            stroke,
            1.0,
        )
    }

    /// A frame with straight cuts at each corner.
    pub fn chamfered_frame(bounds: Rect, corner: f64, fill: Option<Color>, stroke: Color) -> Self {
        let c = corner
            .min(bounds.size.width / 2.0)
            .min(bounds.size.height / 2.0);
        let Size {
            width: w,
            height: h,
        } = bounds.size;
        let mut points = [
            (c, 0.0),
            (w - c, 0.0),
            (w, c),
            (w, h - c),
            (w - c, h),
            (c, h),
            (0.0, h - c),
            (0.0, c),
        ]
        .map(|(x, y)| bounds.origin.offset(Point { x, y }))
        .into_iter();
        let start = points.next().unwrap();
        Self::Path {
            commands: std::iter::once(PathCommand::Move(start))
                .chain(points.map(PathCommand::Line))
                .chain(std::iter::once(PathCommand::Close))
                .collect(),
            fill,
            stroke: Some(stroke),
        }
    }

    /// A frame with an optional fill and rounded corners.
    pub fn frame(bounds: Rect, radius: f64, fill: Option<Color>, stroke: Color) -> Self {
        let radius = radius
            .min(bounds.size.width / 2.0)
            .min(bounds.size.height / 2.0);
        let point = |x, y| bounds.origin.offset(Point { x, y });
        let Size { width, height } = bounds.size;
        let commands = vec![
            PathCommand::Move(point(radius, 0.0)),
            PathCommand::Line(point(width - radius, 0.0)),
            PathCommand::Quad(point(width, 0.0), point(width, radius)),
            PathCommand::Line(point(width, height - radius)),
            PathCommand::Quad(point(width, height), point(width - radius, height)),
            PathCommand::Line(point(radius, height)),
            PathCommand::Quad(point(0.0, height), point(0.0, height - radius)),
            PathCommand::Line(point(0.0, radius)),
            PathCommand::Quad(point(0.0, 0.0), point(radius, 0.0)),
            PathCommand::Close,
        ];
        Self::Path {
            commands,
            fill,
            stroke: Some(stroke),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub occurrence: Option<OccurrenceId>,
    pub paint: Paint,
}

impl Item {
    /// Apply a shadow to the surface alone, leaving decorations and labels crisp.
    pub fn with_shadow(self, depth: f64) -> Self {
        if depth <= 0.0 {
            return self;
        }
        let offset = depth * (2.0 / 3.0);
        let Some(bounds) = surface_bounds(&self.paint) else {
            return self;
        };
        let blur = 6.0;
        let bounds = Rect {
            origin: bounds.origin.offset(Point { x: -blur, y: -blur }),
            size: Size {
                width: bounds.size.width + offset + 2.0 * blur,
                height: bounds.size.height + offset + 2.0 * blur,
            },
        };
        Self {
            occurrence: self.occurrence,
            paint: Paint::Shadowed {
                offset,
                bounds,
                items: vec![self],
            },
        }
    }
}

fn surface_bounds(paint: &Paint) -> Option<Rect> {
    let commands = match paint {
        Paint::Box { bounds, .. } => return Some(*bounds),
        Paint::Path { commands, .. } | Paint::StyledPath { commands, .. } => commands,
        _ => return None,
    };
    let mut lower = Point {
        x: f64::INFINITY,
        y: f64::INFINITY,
    };
    let mut upper = Point {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
    };
    let mut include = |at: Point| {
        lower.x = lower.x.min(at.x);
        lower.y = lower.y.min(at.y);
        upper.x = upper.x.max(at.x);
        upper.y = upper.y.max(at.y);
    };
    for command in commands {
        match *command {
            PathCommand::Move(a) | PathCommand::Line(a) => include(a),
            PathCommand::Quad(a, b) => {
                include(a);
                include(b);
            }
            PathCommand::Cubic(a, b, c) => {
                include(a);
                include(b);
                include(c);
            }
            PathCommand::Close => {}
        }
    }
    lower.x.is_finite().then_some(Rect {
        origin: lower,
        size: Size {
            width: upper.x - lower.x,
            height: upper.y - lower.y,
        },
    })
}

#[derive(Default)]
pub struct Scene {
    pub size: Size,
    /// Painted in order, followed by legacy line primitives.
    pub items: Vec<Item>,
    pub lines: Vec<Line>,
}

impl Scene {
    /// Expand the canvas to contain additional paint without changing relative positions.
    pub fn include_bounds(&mut self, bounds: Rect) {
        let offset = Point {
            x: (-bounds.origin.x).max(0.0),
            y: (-bounds.origin.y).max(0.0),
        };
        self.size = Size {
            width: self.size.width.max(bounds.origin.x + bounds.size.width) + offset.x,
            height: self.size.height.max(bounds.origin.y + bounds.size.height) + offset.y,
        };
        if offset == Point::default() {
            return;
        }
        let items = std::mem::take(&mut self.items);
        self.items.push(Item {
            occurrence: None,
            paint: Paint::Group {
                offset,
                clip: None,
                items,
            },
        });
        for line in &mut self.lines {
            line.start = line.start.offset(offset);
            line.end = line.end.offset(offset);
        }
    }

    /// Include the painted region of each authored shadow in the viewport.
    pub(crate) fn fit_shadows(&mut self) {
        fn include(items: &[Item], offset: Point, view: &mut Size) {
            for item in items {
                match &item.paint {
                    Paint::Shadowed { bounds, .. } => {
                        view.width = view
                            .width
                            .max(offset.x + bounds.origin.x + bounds.size.width);
                        view.height = view
                            .height
                            .max(offset.y + bounds.origin.y + bounds.size.height);
                    }
                    Paint::Group {
                        offset: shift,
                        items,
                        ..
                    } => {
                        include(items, offset.offset(*shift), view);
                    }
                    Paint::Link { items, .. } => include(items, offset, view),
                    _ => {}
                }
            }
        }
        include(&self.items, Point::default(), &mut self.size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_opacity_can_restore_an_opaque_box() {
        let paint = Paint::TranslucentBox {
            bounds: Rect::default(),
            fill: Color::WHITE,
            opacity: 128,
        };
        assert!(matches!(
            paint.with_fill_opacity(Some(255)),
            Paint::TranslucentBox { opacity: 255, .. }
        ));
    }
}
