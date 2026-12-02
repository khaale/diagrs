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
    VerticalGradient { top: Color, bottom: Color },
}

#[derive(Clone, Debug)]
pub enum Paint {
    Box {
        bounds: Rect,
        fill: Color,
        stroke: Color,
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
        dash: Option<diagrs_core::DashPattern>,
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
        fill_end: Option<Color>,
        stroke: Option<Color>,
        stroke_width: f64,
    ) -> Self {
        Self::patterned_path(commands, fill, fill_end, stroke, stroke_width, None)
    }

    pub fn patterned_path(
        commands: Vec<PathCommand>,
        fill: Option<Color>,
        fill_end: Option<Color>,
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
            fill_end.map_or(PathFill::Solid(top), |bottom| PathFill::VerticalGradient {
                top,
                bottom,
            })
        });
        Self::StyledPath {
            commands,
            fill,
            stroke: stroke.map(|color| (color, stroke_width)),
            dash,
        }
    }

    /// A rectangular surface with a two-stop vertical gradient.
    pub fn gradient_box(bounds: Rect, top: Color, bottom: Color, stroke: Color) -> Self {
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
            Some(stroke),
            1.0,
        )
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

#[derive(Default)]
pub struct Scene {
    pub size: Size,
    /// Painted in order, followed by legacy line primitives.
    pub items: Vec<Item>,
    pub lines: Vec<Line>,
}
