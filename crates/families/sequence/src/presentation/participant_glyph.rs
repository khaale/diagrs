use diagrs_graphics::{Color, Item, OccurrenceId, Paint, PathCommand, Point, Rect, Scene, Size};

use crate::ParticipantKind;

const STACK_OFFSET: f64 = 4.0;
const SYMBOL_INSET: f64 = 1.0;
const SYMBOL_GAP: f64 = 3.0;

fn icon_size(kind: ParticipantKind) -> Option<Size> {
    use ParticipantKind::*;
    let (width, height) = match kind {
        Actor => (26.0, 58.0),
        Boundary => (41.0, 24.0),
        Control => (24.0, 29.0),
        Entity => (24.0, 26.0),
        Database => (36.0, 46.0),
        Participant | Collections | Queue => return None,
    };
    Some(Size { width, height })
}

pub(super) fn head_size(kind: ParticipantKind, label: Size, padding: Size, min_width: f64) -> Size {
    if let Some(icon) = icon_size(kind) {
        return Size {
            width: (label.width + padding.width).max(icon.width + 2.0 * SYMBOL_INSET),
            height: label.height + icon.height + SYMBOL_GAP + 2.0 * SYMBOL_INSET,
        };
    }
    let width = (label.width + 2.0 * padding.width).max(min_width);
    let height = label.height + 2.0 * padding.height;
    match kind {
        ParticipantKind::Collections => Size {
            width: width + STACK_OFFSET,
            height: height + STACK_OFFSET,
        },
        ParticipantKind::Queue => Size {
            width: width + 6.0,
            height,
        },
        _ => Size { width, height },
    }
}

pub(super) fn label_origin(
    kind: ParticipantKind,
    bounds: Rect,
    label: Size,
    center_x: f64,
) -> Point {
    let center = Point {
        x: center_x - label.width / 2.0,
        y: bounds.origin.y + (bounds.size.height - label.height) / 2.0,
    };
    if icon_size(kind).is_some() {
        return Point {
            x: center.x,
            y: bounds.origin.y + bounds.size.height - label.height - SYMBOL_INSET,
        };
    }
    match kind {
        ParticipantKind::Collections => center.offset(Point {
            x: -STACK_OFFSET / 2.0,
            y: STACK_OFFSET / 2.0,
        }),
        ParticipantKind::Queue => center.offset(Point { x: -3.0, y: 0.0 }),
        _ => center,
    }
}

pub(super) fn footbox_label(
    kind: ParticipantKind,
    label: Point,
    label_height: f64,
    header: Rect,
    footbox: Rect,
) -> Point {
    let mut at = label.offset(Point {
        x: footbox.origin.x - header.origin.x,
        y: footbox.origin.y - header.origin.y,
    });
    if icon_size(kind).is_some() {
        let below_label = header.origin.y + header.size.height - label.y - label_height;
        at.y = footbox.origin.y + below_label;
    }
    at
}

pub(super) fn paint(
    scene: &mut Scene,
    id: OccurrenceId,
    kind: ParticipantKind,
    bounds: Rect,
    footbox: bool,
    fill: Color,
    stroke: Color,
    style: Option<&diagrs_core::ElementStyle>,
) {
    use ParticipantKind::*;
    let radius = style
        .and_then(|s| s.corner_radius.as_ref())
        .map_or(0.0, |v| v.value);
    let corner = style
        .and_then(|s| s.diagonal_corner.as_ref())
        .map_or(0.0, |v| v.value);
    let shadow = style
        .and_then(|s| s.shadow.as_ref())
        .map_or(0.0, |v| v.value);
    let width = style
        .and_then(|s| s.stroke_width.as_ref())
        .map_or(1.0, |v| v.value);
    let dash = style.and_then(|s| s.dash.as_ref()?.value);
    let fill_end = style.and_then(|s| s.fill_end);
    let opacity = style.and_then(|s| s.fill_opacity.as_ref()).map(|v| v.value);
    let transparent =
        style.is_some_and(|s| s.transparent_fill.as_ref().is_some_and(|fill| fill.value));
    let mut push = |paint| {
        let paint = match paint {
            Paint::Box {
                bounds,
                fill,
                stroke,
            } if transparent
                || radius > 0.0
                || corner > 0.0
                || width != 1.0
                || dash.is_some()
                || fill_end.is_some() =>
            {
                let frame = if corner > 0.0 {
                    Paint::chamfered_frame(bounds, corner, None, stroke)
                } else {
                    Paint::frame(bounds, radius, None, stroke)
                };
                let Paint::Path { commands, .. } = frame else {
                    unreachable!("participant frame")
                };
                Paint::patterned_path(
                    commands,
                    (!transparent).then_some(fill),
                    fill_end,
                    Some(stroke),
                    width,
                    dash,
                )
            }
            Paint::Path {
                commands,
                fill,
                stroke,
            } => Paint::patterned_path(
                commands,
                fill.filter(|_| !transparent),
                fill_end,
                stroke,
                width,
                dash,
            ),
            paint => paint,
        };
        scene.items.push(
            Item {
                occurrence: Some(id),
                paint: paint
                    .with_transparent_stroke(style.is_some_and(|s| s.has_transparent_stroke()))
                    .with_stroke_opacity(style.and_then(diagrs_core::ElementStyle::stroke_alpha))
                    .with_fill_opacity(opacity),
            }
            .with_shadow(if matches!(kind, Participant | Collections) {
                shadow
            } else {
                0.0
            }),
        )
    };
    match kind {
        Participant => push(Paint::Box {
            bounds,
            fill,
            stroke,
        }),
        Collections => {
            let size = Size {
                width: (bounds.size.width - STACK_OFFSET).max(0.0),
                height: (bounds.size.height - STACK_OFFSET).max(0.0),
            };
            for offset in [
                Point {
                    x: STACK_OFFSET,
                    y: 0.0,
                },
                Point {
                    x: 0.0,
                    y: STACK_OFFSET,
                },
            ] {
                push(Paint::Box {
                    bounds: Rect {
                        origin: bounds.origin.offset(offset),
                        size,
                    },
                    fill,
                    stroke,
                });
            }
        }
        Queue => {
            let Point { x, y } = bounds.origin;
            let Size { width, height } = bounds.size;
            let left = x;
            let right = x + width;
            let r = 5.0_f64.min(width / 4.0);
            let middle = y + height / 2.0;
            let bottom = y + height;
            let p = |x, y| Point { x, y };
            push(Paint::Path {
                commands: vec![
                    PathCommand::Move(p(left + r, y)),
                    PathCommand::Line(p(right - r, y)),
                    PathCommand::Quad(p(right, y), p(right, middle)),
                    PathCommand::Quad(p(right, bottom), p(right - r, bottom)),
                    PathCommand::Line(p(left + r, bottom)),
                    PathCommand::Quad(p(left, bottom), p(left, middle)),
                    PathCommand::Quad(p(left, y), p(left + r, y)),
                    PathCommand::Close,
                ],
                fill: Some(fill),
                stroke: Some(stroke),
            });
            push(Paint::Path {
                commands: vec![
                    PathCommand::Move(p(right - r, y)),
                    PathCommand::Quad(p(right - 2.0 * r, y), p(right - 2.0 * r, middle)),
                    PathCommand::Quad(p(right - 2.0 * r, bottom), p(right - r, bottom)),
                ],
                fill: None,
                stroke: Some(stroke),
            });
        }
        Actor | Boundary | Control | Entity | Database => {
            let size = icon_size(kind).unwrap();
            let origin = bounds.origin.offset(Point {
                x: (bounds.size.width - size.width) / 2.0,
                y: if footbox {
                    bounds.size.height - SYMBOL_INSET - size.height
                } else {
                    SYMBOL_INSET
                },
            });
            let painter = Icon {
                origin,
                fill,
                stroke,
            };
            painter.paint(kind, push);
        }
    }
}

struct Icon {
    origin: Point,
    fill: Color,
    stroke: Color,
}

impl Icon {
    fn paint(&self, kind: ParticipantKind, mut push: impl FnMut(Paint)) {
        use ParticipantKind::*;
        match kind {
            Actor => {
                push(self.circle(13.0, 8.0, 8.0));
                push(self.lines(&[
                    [(13.0, 16.0), (13.0, 43.0)],
                    [(0.0, 24.0), (26.0, 24.0)],
                    [(13.0, 43.0), (0.0, 58.0)],
                    [(13.0, 43.0), (26.0, 58.0)],
                ]));
            }
            Boundary => {
                push(self.lines(&[[(0.0, 0.0), (0.0, 24.0)], [(0.0, 12.0), (17.0, 12.0)]]));
                push(self.circle(29.0, 12.0, 12.0));
            }
            Control => {
                push(self.circle(12.0, 17.0, 12.0));
                push(self.path(
                    vec![
                        PathCommand::Move(self.point(8.0, 5.0)),
                        PathCommand::Line(self.point(14.0, 0.0)),
                        PathCommand::Line(self.point(12.0, 5.0)),
                        PathCommand::Line(self.point(14.0, 10.0)),
                        PathCommand::Close,
                    ],
                    Some(self.stroke),
                ));
            }
            Entity => {
                push(self.circle(12.0, 12.0, 12.0));
                push(self.lines(&[[(0.0, 26.0), (24.0, 26.0)]]));
            }
            Database => {
                let p = |x, y| self.point(x, y);
                push(self.path(
                    vec![
                        PathCommand::Move(p(0.0, 10.0)),
                        PathCommand::Cubic(p(0.0, 4.5), p(8.0, 0.0), p(18.0, 0.0)),
                        PathCommand::Cubic(p(28.0, 0.0), p(36.0, 4.5), p(36.0, 10.0)),
                        PathCommand::Line(p(36.0, 36.0)),
                        PathCommand::Cubic(p(36.0, 41.5), p(28.0, 46.0), p(18.0, 46.0)),
                        PathCommand::Cubic(p(8.0, 46.0), p(0.0, 41.5), p(0.0, 36.0)),
                        PathCommand::Close,
                    ],
                    Some(self.fill),
                ));
                push(self.path(
                    vec![
                        PathCommand::Move(p(0.0, 10.0)),
                        PathCommand::Cubic(p(0.0, 15.5), p(8.0, 20.0), p(18.0, 20.0)),
                        PathCommand::Cubic(p(28.0, 20.0), p(36.0, 15.5), p(36.0, 10.0)),
                    ],
                    None,
                ));
            }
            Participant | Collections | Queue => {
                unreachable!("label-bearing cards are painted separately")
            }
        }
    }

    fn point(&self, x: f64, y: f64) -> Point {
        self.origin.offset(Point { x, y })
    }

    fn path(&self, commands: Vec<PathCommand>, fill: Option<Color>) -> Paint {
        Paint::Path {
            commands,
            fill,
            stroke: Some(self.stroke),
        }
    }

    fn lines(&self, segments: &[[(f64, f64); 2]]) -> Paint {
        let commands = segments
            .iter()
            .flat_map(|&[(x1, y1), (x2, y2)]| {
                [
                    PathCommand::Move(self.point(x1, y1)),
                    PathCommand::Line(self.point(x2, y2)),
                ]
            })
            .collect();
        self.path(commands, None)
    }

    fn circle(&self, x: f64, y: f64, radius: f64) -> Paint {
        let p = |dx, dy| self.point(x + dx, y + dy);
        let r = radius;
        let k = r * 0.552_284_749_8;
        self.path(
            vec![
                PathCommand::Move(p(0.0, -r)),
                PathCommand::Cubic(p(k, -r), p(r, -k), p(r, 0.0)),
                PathCommand::Cubic(p(r, k), p(k, r), p(0.0, r)),
                PathCommand::Cubic(p(-k, r), p(-r, k), p(-r, 0.0)),
                PathCommand::Cubic(p(-r, -k), p(-k, -r), p(0.0, -r)),
                PathCommand::Close,
            ],
            Some(self.fill),
        )
    }
}
