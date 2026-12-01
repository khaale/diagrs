use diagrs_graphics::{Item, Paint, PathCommand as Path, Point, Rect, Scene, Size};

use crate::Symbol;

use super::ViewNode;

const CAP: f64 = 7.0;
const FOLDER_TAB: f64 = 8.0;
const KAPPA: f64 = 0.5522847498307936;

pub(super) fn padding(symbol: Symbol, size: &mut Size) {
    use Symbol::*;
    match symbol {
        Database => size.height += 2.0 * CAP,
        Queue => size.width += 2.0 * CAP,
        Folder | Node | Collections => size.height += FOLDER_TAB,
        Action | Process | File | Stack => size.width += 20.0,
        Artifact => size.height += 16.0,
        Frame => size.height += 12.0,
        Person => size.height += 26.0,
        Cloud | Hexagon | Storage | UseCase | UseCaseBusiness => {
            size.width *= 1.35;
            size.height *= 1.25;
        }
        _ => {}
    }
}

pub(super) fn label_offset(symbol: Symbol, size: Size) -> Point {
    Point {
        x: 0.0,
        y: match symbol {
            Symbol::Database => CAP,
            Symbol::Folder | Symbol::Node | Symbol::Collections => FOLDER_TAB,
            Symbol::Artifact => 14.0,
            Symbol::Frame => 12.0,
            Symbol::Person => 24.0,
            Symbol::Cloud
            | Symbol::Hexagon
            | Symbol::Storage
            | Symbol::UseCase
            | Symbol::UseCaseBusiness => size.height / 10.0,
            _ => 0.0,
        },
    }
}

pub(super) fn paint(scene: &mut Scene, node: &ViewNode, symbol: Symbol, bounds: Rect) -> Vec<Path> {
    let (outline, details) = geometry(symbol, bounds);
    if !outline.is_empty() {
        scene.items.push(Item {
            occurrence: Some(node.id),
            paint: Paint::Path {
                commands: outline.clone(),
                fill: Some(node.style.fill),
                stroke: Some(node.style.stroke),
            },
        });
    }
    if !details.is_empty() {
        scene.items.push(Item {
            occurrence: Some(node.id),
            paint: Paint::Path {
                commands: details,
                fill: None,
                stroke: Some(node.style.stroke),
            },
        });
    }
    outline
}

fn geometry(symbol: Symbol, bounds: Rect) -> (Vec<Path>, Vec<Path>) {
    use Symbol::*;

    let point = |x, y| bounds.origin.offset(Point { x, y });
    let Size { width, height } = bounds.size;
    match symbol {
        Symbol::Database | Symbol::Queue => {
            let rotate = symbol == Symbol::Queue;
            let (w, h) = if rotate {
                (height, width)
            } else {
                (width, height)
            };
            let p = |u, v| {
                if rotate {
                    point(width - v, u)
                } else {
                    point(u, v)
                }
            };
            let middle = w / 2.0;
            let arc_x = KAPPA * middle;
            let arc_y = KAPPA * CAP;
            let bottom = h - CAP;
            (
                vec![
                    Path::Move(p(0.0, CAP)),
                    Path::Cubic(p(0.0, CAP - arc_y), p(middle - arc_x, 0.0), p(middle, 0.0)),
                    Path::Cubic(p(middle + arc_x, 0.0), p(w, CAP - arc_y), p(w, CAP)),
                    Path::Line(p(w, bottom)),
                    Path::Cubic(p(w, bottom + arc_y), p(middle + arc_x, h), p(middle, h)),
                    Path::Cubic(p(middle - arc_x, h), p(0.0, bottom + arc_y), p(0.0, bottom)),
                    Path::Close,
                ],
                vec![
                    Path::Move(p(0.0, CAP)),
                    Path::Cubic(
                        p(0.0, CAP + arc_y),
                        p(middle - arc_x, 2.0 * CAP),
                        p(middle, 2.0 * CAP),
                    ),
                    Path::Cubic(p(middle + arc_x, 2.0 * CAP), p(w, CAP + arc_y), p(w, CAP)),
                ],
            )
        }
        Symbol::Folder => (
            vec![
                Path::Move(point(0.0, 0.0)),
                Path::Line(point(width * 0.55, 0.0)),
                Path::Line(point(width * 0.65, FOLDER_TAB)),
                Path::Line(point(width, FOLDER_TAB)),
                Path::Line(point(width, height)),
                Path::Line(point(0.0, height)),
                Path::Close,
            ],
            vec![
                Path::Move(point(0.0, FOLDER_TAB)),
                Path::Line(point(width, FOLDER_TAB)),
            ],
        ),
        UseCase | UseCaseBusiness => {
            let details = if symbol == UseCaseBusiness {
                let x = width * 0.79;
                vec![
                    Path::Move(point(x, height * 0.10)),
                    Path::Line(point(x + width * 0.09, height * 0.74)),
                ]
            } else {
                Vec::new()
            };
            (ellipse(bounds), details)
        }
        Actor | ActorBusiness => {
            let x = width / 2.0;
            let head = Rect {
                origin: point(x - 6.0, 0.0),
                size: Size {
                    width: 12.0,
                    height: 12.0,
                },
            };
            let mut details = vec![
                Path::Move(point(x, 12.0)),
                Path::Line(point(x, height * 0.65)),
                Path::Move(point(0.0, height / 2.0)),
                Path::Line(point(width, height / 2.0)),
                Path::Move(point(x - 12.0, height)),
                Path::Line(point(x, height * 0.65)),
                Path::Line(point(x + 12.0, height)),
            ];
            if symbol == ActorBusiness {
                details.extend([
                    Path::Move(point(x + 2.0, 0.0)),
                    Path::Line(point(x + 6.0, 10.0)),
                ]);
            }
            (ellipse(head), details)
        }
        Circle | Boundary | Control | Entity => {
            let mut shape = bounds;
            let details = match symbol {
                Boundary => {
                    let inset = width / 4.0;
                    shape.origin.x += inset;
                    shape.size.width -= inset;
                    shape.origin.y += inset / 2.0;
                    shape.size.height -= inset;
                    vec![
                        Path::Move(point(0.0, 0.0)),
                        Path::Line(point(0.0, height)),
                        Path::Move(point(0.0, height / 2.0)),
                        Path::Line(point(inset, height / 2.0)),
                    ]
                }
                Control => vec![
                    Path::Move(point(width * 0.49, 0.0)),
                    Path::Line(point(width * 0.66, height * 0.13)),
                    Path::Move(point(width * 0.66, 0.0)),
                    Path::Line(point(width * 0.49, 0.0)),
                    Path::Line(point(width * 0.66, height * 0.23)),
                ],
                Entity => vec![
                    Path::Move(point(width * 0.15, height)),
                    Path::Line(point(width * 0.85, height)),
                ],
                _ => Vec::new(),
            };
            (ellipse(shape), details)
        }
        Action | Process | Hexagon => {
            let inset = (width / 5.0).min(14.0);
            let mut points = vec![
                (0.0, 0.0),
                (width - inset, 0.0),
                (width, height / 2.0),
                (width - inset, height),
                (0.0, height),
            ];
            match symbol {
                Process => points.push((inset, height / 2.0)),
                Hexagon => {
                    points[0].0 = inset;
                    points[4].0 = inset;
                    points.push((0.0, height / 2.0));
                }
                _ => {}
            }
            (polygon(bounds, &points), Vec::new())
        }
        File => (
            polygon(
                bounds,
                &[
                    (0.0, 0.0),
                    (width - 10.0, 0.0),
                    (width, 10.0),
                    (width, height),
                    (0.0, height),
                ],
            ),
            vec![
                Path::Move(point(width - 10.0, 0.0)),
                Path::Line(point(width - 10.0, 10.0)),
                Path::Line(point(width, 10.0)),
            ],
        ),
        Node => (
            polygon(
                bounds,
                &[
                    (0.0, 8.0),
                    (8.0, 0.0),
                    (width, 0.0),
                    (width, height - 8.0),
                    (width - 8.0, height),
                    (0.0, height),
                ],
            ),
            vec![
                Path::Move(point(0.0, 8.0)),
                Path::Line(point(width - 8.0, 8.0)),
                Path::Line(point(width, 0.0)),
                Path::Move(point(width - 8.0, 8.0)),
                Path::Line(point(width - 8.0, height)),
            ],
        ),
        Artifact | Frame | Stack | Collections => {
            let details = match symbol {
                Artifact => {
                    let x = width - 18.0;
                    vec![
                        Path::Move(point(x, 4.0)),
                        Path::Line(point(x + 6.0, 4.0)),
                        Path::Line(point(x + 11.0, 9.0)),
                        Path::Line(point(x + 11.0, 17.0)),
                        Path::Line(point(x, 17.0)),
                        Path::Close,
                        Path::Move(point(x + 6.0, 4.0)),
                        Path::Line(point(x + 6.0, 9.0)),
                        Path::Line(point(x + 11.0, 9.0)),
                    ]
                }
                Frame => vec![
                    Path::Move(point(width * 0.45, 0.0)),
                    Path::Line(point(width * 0.45, 5.0)),
                    Path::Line(point(width * 0.37, 12.0)),
                    Path::Line(point(0.0, 12.0)),
                ],
                Stack => vec![
                    Path::Move(point(width - 12.0, 0.0)),
                    Path::Line(point(width - 12.0, height)),
                    Path::Move(point(width - 8.0, 5.0)),
                    Path::Line(point(width, 5.0)),
                    Path::Move(point(width - 8.0, height - 5.0)),
                    Path::Line(point(width, height - 5.0)),
                ],
                _ => vec![
                    Path::Move(point(8.0, height)),
                    Path::Line(point(8.0, 8.0)),
                    Path::Line(point(width, 8.0)),
                ],
            };
            (rounded_box(bounds, 2.5), details)
        }
        Cloud => (cloud(bounds), Vec::new()),
        Storage => (rounded_box(bounds, height / 2.0), Vec::new()),
        Person => {
            let head = Rect {
                origin: point(width / 2.0 - 10.0, 0.0),
                size: Size {
                    width: 20.0,
                    height: 20.0,
                },
            };
            let body = Rect {
                origin: point(0.0, 20.0),
                size: Size {
                    width,
                    height: height - 20.0,
                },
            };
            let mut outline = ellipse(head);
            outline.extend(rounded_box(body, 10.0));
            (outline, Vec::new())
        }
        Agent | Card => (rounded_box(bounds, 2.5), Vec::new()),
        Label => (Vec::new(), Vec::new()),
    }
}

fn polygon(bounds: Rect, points: &[(f64, f64)]) -> Vec<Path> {
    let p = |&(x, y)| bounds.origin.offset(Point { x, y });
    std::iter::once(Path::Move(p(&points[0])))
        .chain(points[1..].iter().map(|point| Path::Line(p(point))))
        .chain(std::iter::once(Path::Close))
        .collect()
}

fn rounded_box(bounds: Rect, radius: f64) -> Vec<Path> {
    let Size {
        width: w,
        height: h,
    } = bounds.size;
    let r = radius.min(w / 2.0).min(h / 2.0);
    let p = |x, y| bounds.origin.offset(Point { x, y });
    vec![
        Path::Move(p(r, 0.0)),
        Path::Line(p(w - r, 0.0)),
        Path::Quad(p(w, 0.0), p(w, r)),
        Path::Line(p(w, h - r)),
        Path::Quad(p(w, h), p(w - r, h)),
        Path::Line(p(r, h)),
        Path::Quad(p(0.0, h), p(0.0, h - r)),
        Path::Line(p(0.0, r)),
        Path::Quad(p(0.0, 0.0), p(r, 0.0)),
        Path::Close,
    ]
}

fn cloud(bounds: Rect) -> Vec<Path> {
    let Size {
        width: w,
        height: h,
    } = bounds.size;
    let p = |x, y| bounds.origin.offset(Point { x: x * w, y: y * h });
    let mut outline = vec![Path::Move(p(0.10, 0.20))];
    for index in 0..5 {
        let start = 0.10 + 0.16 * f64::from(index);
        outline.push(Path::Quad(p(start + 0.08, -0.22), p(start + 0.16, 0.20)));
    }
    outline.push(Path::Quad(p(1.09, 0.23), p(0.94, 0.52)));
    outline.push(Path::Quad(p(1.09, 0.84), p(0.90, 0.80)));
    for index in 0..5 {
        let start = 0.90 - 0.16 * f64::from(index);
        outline.push(Path::Quad(p(start - 0.08, 1.22), p(start - 0.16, 0.80)));
    }
    outline.push(Path::Quad(p(-0.09, 0.84), p(0.06, 0.52)));
    outline.push(Path::Quad(p(-0.09, 0.23), p(0.10, 0.20)));
    outline.push(Path::Close);
    outline
}

fn ellipse(bounds: Rect) -> Vec<Path> {
    let rx = bounds.size.width / 2.0;
    let ry = bounds.size.height / 2.0;
    let p = |x, y| {
        bounds.origin.offset(Point {
            x: rx * (1.0 + x),
            y: ry * (1.0 + y),
        })
    };
    vec![
        Path::Move(p(1.0, 0.0)),
        Path::Cubic(p(1.0, KAPPA), p(KAPPA, 1.0), p(0.0, 1.0)),
        Path::Cubic(p(-KAPPA, 1.0), p(-1.0, KAPPA), p(-1.0, 0.0)),
        Path::Cubic(p(-1.0, -KAPPA), p(-KAPPA, -1.0), p(0.0, -1.0)),
        Path::Cubic(p(KAPPA, -1.0), p(1.0, -KAPPA), p(1.0, 0.0)),
        Path::Close,
    ]
}

// Project only the terminal point, using the side of the incoming segment.
// Layout engines still own the route and all of its intermediate bends.
pub(super) fn attachment(
    symbol: Symbol,
    bounds: Rect,
    outline: &[Path],
    tip: Point,
    adjacent: Point,
) -> Point {
    let Size { width, height } = bounds.size;
    let x = (tip.x - bounds.origin.x).clamp(0.0, width);
    let y = (tip.y - bounds.origin.y).clamp(0.0, height);
    let horizontal = (adjacent.x - tip.x).abs() >= (adjacent.y - tip.y).abs();
    let before = if horizontal {
        adjacent.x < tip.x
    } else {
        adjacent.y < tip.y
    };
    let sqrt = |value: f64| (1.0 - value * value).max(0.0).sqrt();
    let cylinder = |along: bool, u: f64, v: f64, w: f64, h: f64, before: bool| {
        if along {
            let inset = w / 2.0 * (1.0 - sqrt((CAP - v.min(h - v)).max(0.0) / CAP));
            (if before { inset } else { w - inset }, v)
        } else {
            let inset = CAP * (1.0 - sqrt(2.0 * u / w - 1.0));
            (u, if before { inset } else { h - inset })
        }
    };
    let (x, y) = match symbol {
        Symbol::Database => cylinder(horizontal, x, y, width, height, before),
        Symbol::Queue => {
            let (u, v) = cylinder(
                !horizontal,
                y,
                width - x,
                height,
                width,
                before ^ horizontal,
            );
            (width - v, u)
        }
        Symbol::UseCase | Symbol::UseCaseBusiness => {
            if horizontal {
                let radius = width / 2.0 * sqrt(2.0 * y / height - 1.0);
                (width / 2.0 + if before { -radius } else { radius }, y)
            } else {
                let radius = height / 2.0 * sqrt(2.0 * x / width - 1.0);
                (x, height / 2.0 + if before { -radius } else { radius })
            }
        }
        Symbol::Folder if !horizontal && before => {
            let inset = ((x / width - 0.55) / 0.10).clamp(0.0, 1.0) * FOLDER_TAB;
            (x, inset)
        }
        Symbol::Folder if horizontal && !before && y < FOLDER_TAB => {
            (width * (0.55 + 0.10 * y / FOLDER_TAB), y)
        }
        Symbol::Actor | Symbol::ActorBusiness if horizontal => {
            (if before { 0.0 } else { width }, height / 2.0)
        }
        Symbol::Actor | Symbol::ActorBusiness if before => (width / 2.0, 0.0),
        Symbol::Actor | Symbol::ActorBusiness => (
            width / 2.0 + if x < width / 2.0 { -12.0 } else { 12.0 },
            height,
        ),
        Symbol::Circle => return tip,
        _ => return outline_intersection(outline, tip, adjacent).unwrap_or(tip),
    };
    bounds.origin.offset(Point { x, y })
}

pub(super) fn note_anchor(symbol: Symbol, bounds: Rect, outline: &[Path], side: &str) -> Rect {
    let Size { width, height } = bounds.size;
    let (x, y, dx, dy) = match side {
        "left" => (0.0, height / 2.0, -1.0, 0.0),
        "right" => (width, height / 2.0, 1.0, 0.0),
        "top" => (width / 2.0, 0.0, 0.0, -1.0),
        "bottom" => (width / 2.0, height, 0.0, 1.0),
        _ => return bounds,
    };
    let tip = bounds.origin.offset(Point { x, y });
    let edge = attachment(
        symbol,
        bounds,
        outline,
        tip,
        tip.offset(Point { x: dx, y: dy }),
    );
    Rect {
        origin: bounds.origin.offset(Point {
            x: edge.x - tip.x,
            y: edge.y - tip.y,
        }),
        size: bounds.size,
    }
}

// Rectangular placement can meet a clipped corner or an inset cap. Sample
// curved segments in local scene coordinates for a sub-pixel intersection.
fn outline_intersection(outline: &[Path], tip: Point, adjacent: Point) -> Option<Point> {
    let ray = Point {
        x: tip.x - adjacent.x,
        y: tip.y - adjacent.y,
    };
    let cross = |a: Point, b: Point| a.x * b.y - a.y * b.x;
    let difference = |a: Point, b: Point| Point {
        x: a.x - b.x,
        y: a.y - b.y,
    };
    let interpolate = |a: Point, b: Point, t: f64| Point {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
    };
    let mut hit = None::<f64>;
    let mut test = |start, end| {
        let segment = difference(end, start);
        let denominator = cross(ray, segment);
        if denominator.abs() < 1e-8 {
            return;
        }
        let offset = difference(start, adjacent);
        let t = cross(offset, segment) / denominator;
        let u = cross(offset, ray) / denominator;
        if t >= 0.0
            && (-1e-8..=1.0 + 1e-8).contains(&u)
            && hit.is_none_or(|previous| (t - 1.0).abs() < (previous - 1.0).abs())
        {
            hit = Some(t);
        }
    };
    let mut cursor = Point::default();
    let mut start = cursor;
    for command in outline {
        match *command {
            Path::Move(point) => {
                cursor = point;
                start = point;
            }
            Path::Line(point) => {
                test(cursor, point);
                cursor = point;
            }
            Path::Close => {
                test(cursor, start);
                cursor = start;
            }
            Path::Quad(control, end) => {
                let origin = cursor;
                for i in 1..=16 {
                    let t = f64::from(i) / 16.0;
                    let point = interpolate(
                        interpolate(origin, control, t),
                        interpolate(control, end, t),
                        t,
                    );
                    test(cursor, point);
                    cursor = point;
                }
            }
            Path::Cubic(first, second, end) => {
                let origin = cursor;
                for i in 1..=16 {
                    let t = f64::from(i) / 16.0;
                    let middle = interpolate(first, second, t);
                    let point = interpolate(
                        interpolate(interpolate(origin, first, t), middle, t),
                        interpolate(middle, interpolate(second, end, t), t),
                        t,
                    );
                    test(cursor, point);
                    cursor = point;
                }
            }
        }
    }
    hit.map(|t| interpolate(adjacent, tip, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_and_queue_project_routes_and_notes_to_the_cap() {
        let bounds = Rect {
            origin: Point { x: 10.0, y: 20.0 },
            size: Size {
                width: 100.0,
                height: 60.0,
            },
        };
        let inset = CAP * (1.0 - 0.75_f64.sqrt());
        for (symbol, tip, adjacent, expected, placement) in [
            (
                Symbol::Database,
                Point { x: 35.0, y: 20.0 },
                Point { x: 35.0, y: 2.0 },
                Point {
                    x: 35.0,
                    y: 20.0 + inset,
                },
                "bottom",
            ),
            (
                Symbol::Queue,
                Point { x: 110.0, y: 35.0 },
                Point { x: 130.0, y: 35.0 },
                Point {
                    x: 110.0 - inset,
                    y: 35.0,
                },
                "right",
            ),
        ] {
            let outline = geometry(symbol, bounds).0;
            let endpoint = attachment(symbol, bounds, &outline, tip, adjacent);
            assert!((endpoint.x - expected.x).abs() < 1e-8);
            assert!((endpoint.y - expected.y).abs() < 1e-8);
            // The authored notes attach on each cap's midpoint, which touches
            // the corresponding edge of the layout's bounding rectangle.
            assert_eq!(note_anchor(symbol, bounds, &outline, placement), bounds);
        }
    }
}
