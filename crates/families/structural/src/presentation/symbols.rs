use diagrs_core::PackageShape;
use diagrs_graphics::{Item, Paint, PathCommand as Path, Point, Rect, Scene, Size};

use crate::Symbol;

use super::{ViewNode, ACTOR_ARM_LEVEL, LABEL_INSET};

const CAP: f64 = 7.0;
const FOLDER_TAB: f64 = 8.0;
const KAPPA: f64 = 0.5522847498307936;

pub(super) fn padding(symbol: Symbol, size: &mut Size) {
    use Symbol::*;
    match symbol {
        Database => size.height += 2.0 * CAP,
        Queue => size.width += 2.0 * CAP,
        Folder | Node => size.height += FOLDER_TAB,
        Collections => {
            size.width += 4.0;
            size.height += 4.0;
        }
        Action | Process | File => size.width += 20.0,
        Stack => size.width += 30.0,
        Artifact => size.height += 16.0,
        Frame => size.height += 12.0,
        Person => {
            size.width = size.width.max(48.0);
            size.height += 28.0;
        }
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
            Symbol::Folder | Symbol::Node => FOLDER_TAB,
            Symbol::Artifact => 14.0,
            Symbol::Frame => 12.0,
            Symbol::Person => 26.0,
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
    if symbol == Symbol::Collections {
        let inset = 4.0;
        let width = bounds.size.width - inset;
        let height = bounds.size.height - inset;
        let size = Size { width, height };
        for origin in [
            bounds.origin.offset(Point { x: inset, y: inset }),
            bounds.origin,
        ] {
            scene.items.push(Item {
                occurrence: Some(node.id),
                paint: Paint::frame(
                    Rect { origin, size },
                    2.5,
                    node.style.surface_fill(),
                    node.style.stroke,
                )
                .with_fill_opacity(node.style.fill_opacity),
            });
        }
        // The contour is the union of the two sheets rather than the
        // internal line where they overlap.
        return polygon(
            bounds,
            &[
                (0.0, 0.0),
                (width, 0.0),
                (width, inset),
                (width + inset, inset),
                (width + inset, height + inset),
                (inset, height + inset),
                (inset, height),
                (0.0, height),
            ],
        );
    }
    let (outline, details) = geometry(symbol, bounds);
    if !outline.is_empty() {
        scene.items.push(
            Item {
                occurrence: Some(node.id),
                paint: Paint::patterned_path(
                    outline.clone(),
                    node.style.surface_fill(),
                    node.style.fill_end,
                    (symbol != Symbol::Stack).then_some(node.style.stroke),
                    node.style.stroke_width,
                    node.style.dash,
                )
                .with_fill_opacity(node.style.fill_opacity),
            }
            .with_shadow(node.style.shadow),
        );
    }
    if !details.is_empty() {
        scene.items.push(Item {
            occurrence: Some(node.id),
            paint: Paint::patterned_path(
                details,
                None,
                None,
                Some(node.style.stroke),
                node.style.stroke_width,
                node.style.dash,
            ),
        });
    }
    outline
}

fn package_symbol(shape: Option<PackageShape>) -> Option<Symbol> {
    match shape {
        Some(PackageShape::Node) => Some(Symbol::Node),
        Some(PackageShape::Cloud) => Some(Symbol::Cloud),
        Some(PackageShape::Database) => Some(Symbol::Database),
        _ => None,
    }
}

pub(super) fn package_padding(shape: Option<PackageShape>, size: &mut Size) {
    if let Some(symbol) = package_symbol(shape) {
        padding(symbol, size);
    } else if shape.is_some_and(PackageShape::has_tab) {
        size.width += 8.0;
    }
}

pub(super) fn package_label_offset(shape: Option<PackageShape>, size: Size) -> Point {
    package_symbol(shape).map_or_else(Point::default, |symbol| label_offset(symbol, size))
}

pub(super) fn paint_package(
    scene: &mut Scene,
    node: &ViewNode,
    bounds: Rect,
    label: Size,
) -> Vec<Path> {
    let shape = node.style.package_shape.unwrap_or(PackageShape::Folder);
    if let Some(symbol) = package_symbol(Some(shape)) {
        return paint(scene, node, symbol, bounds);
    }
    let point = |x, y| bounds.origin.offset(Point { x, y });
    let Size { width, height } = bounds.size;
    let tab_inset = if shape == PackageShape::Folder
        && matches!(
            node.kind,
            crate::ElementKind::Package | crate::ElementKind::Symbol(Symbol::Folder)
        ) {
        LABEL_INSET
    } else {
        LABEL_INSET - 2.0
    };
    let tab_height = (label.height + tab_inset).min(height);
    let tab_width = (label.width + 2.0 * LABEL_INSET).min(width - 8.0);
    if matches!(
        shape,
        PackageShape::Frame | PackageShape::Rectangle | PackageShape::Card
    ) {
        let radius = node.style.corner_radius.unwrap_or(2.5);
        let frame = if shape == PackageShape::Rectangle && node.style.diagonal_corner > 0.0 {
            Paint::chamfered_frame(bounds, node.style.diagonal_corner, None, node.style.stroke)
        } else {
            Paint::frame(bounds, radius, None, node.style.stroke)
        };
        let Paint::Path { commands, .. } = frame else {
            unreachable!("frame path")
        };
        scene.items.push(
            Item {
                occurrence: Some(node.id),
                paint: Paint::patterned_path(
                    commands.clone(),
                    node.style.surface_fill(),
                    node.style.fill_end,
                    Some(node.style.stroke),
                    node.style.stroke_width,
                    node.style.dash,
                )
                .with_fill_opacity(node.style.fill_opacity),
            }
            .with_shadow(node.style.shadow),
        );
        let heading = match shape {
            PackageShape::Frame => vec![
                Path::Move(point(tab_width + 7.0, 0.0)),
                Path::Line(point(tab_width + 7.0, (tab_height - 10.0).max(0.0))),
                Path::Line(point(tab_width, tab_height)),
                Path::Line(point(0.0, tab_height)),
            ],
            PackageShape::Card => vec![
                Path::Move(point(0.0, tab_height)),
                Path::Line(point(width, tab_height)),
            ],
            _ => Vec::new(),
        };
        if !heading.is_empty() {
            scene.items.push(Item {
                occurrence: Some(node.id),
                paint: Paint::patterned_path(
                    heading,
                    None,
                    None,
                    Some(node.style.stroke),
                    node.style.stroke_width,
                    node.style.dash,
                ),
            });
        }
        return commands;
    }
    let outline = polygon(
        bounds,
        &[
            (0.0, 0.0),
            (tab_width, 0.0),
            (tab_width + 7.0, tab_height),
            (width, tab_height),
            (width, height),
            (0.0, height),
        ],
    );
    scene.items.push(
        Item {
            occurrence: Some(node.id),
            paint: Paint::patterned_path(
                outline.clone(),
                node.style.surface_fill(),
                node.style.fill_end,
                Some(node.style.stroke),
                node.style.stroke_width,
                node.style.dash,
            )
            .with_fill_opacity(node.style.fill_opacity),
        }
        .with_shadow(node.style.shadow),
    );
    scene.items.push(Item {
        occurrence: Some(node.id),
        paint: Paint::patterned_path(
            vec![
                Path::Move(point(0.0, tab_height)),
                Path::Line(point(tab_width + 7.0, tab_height)),
            ],
            None,
            None,
            Some(node.style.stroke),
            node.style.stroke_width,
            node.style.dash,
        ),
    });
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
            let unit = height / 58.0;
            let radius = 8.0 * unit;
            let head = Rect {
                origin: point(x - radius, 0.0),
                size: Size {
                    width: 2.0 * radius,
                    height: 2.0 * radius,
                },
            };
            let mut details = vec![
                Path::Move(point(x, 16.0 * unit)),
                Path::Line(point(x, 43.0 * unit)),
                Path::Move(point(0.0, 24.0 * unit)),
                Path::Line(point(width, 24.0 * unit)),
                Path::Move(point(0.0, height)),
                Path::Line(point(x, 43.0 * unit)),
                Path::Line(point(width, height)),
            ];
            if symbol == ActorBusiness {
                details.extend([
                    Path::Move(point(x + 2.0 * unit, 0.0)),
                    Path::Line(point(x + 7.0 * unit, 13.0 * unit)),
                ]);
            }
            (ellipse(head), details)
        }
        Circle | Boundary | Control | Entity => {
            let mut shape = bounds;
            let details = match symbol {
                Boundary => {
                    let inset = width - height;
                    shape.origin.x += inset;
                    shape.size.width -= inset;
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
        Artifact | Frame => {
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
                _ => unreachable!("artifact or frame"),
            };
            (rounded_box(bounds, 2.5), details)
        }
        Stack => {
            let inset = 15.0;
            let body = Rect {
                origin: point(inset, 0.0),
                size: Size {
                    width: width - 2.0 * inset,
                    height,
                },
            };
            (
                rounded_box(body, 2.5),
                vec![
                    Path::Move(point(0.0, 0.0)),
                    Path::Line(point(inset - 2.5, 0.0)),
                    Path::Quad(point(inset, 0.0), point(inset, 2.5)),
                    Path::Line(point(inset, height - 2.5)),
                    Path::Quad(point(inset, height), point(inset + 2.5, height)),
                    Path::Line(point(width - inset - 2.5, height)),
                    Path::Quad(
                        point(width - inset, height),
                        point(width - inset, height - 2.5),
                    ),
                    Path::Line(point(width - inset, 2.5)),
                    Path::Quad(point(width - inset, 0.0), point(width - inset + 2.5, 0.0)),
                    Path::Line(point(width, 0.0)),
                ],
            )
        }
        Collections => unreachable!("collections paint two offset sheets"),
        Cloud => (cloud(bounds), Vec::new()),
        Storage => (rounded_box(bounds, height / 2.0), Vec::new()),
        Person => {
            let mid = width / 2.0;
            let shoulder = 24.0;
            let radius = 13.5_f64.min((height - shoulder) / 2.0);
            // Join the head directly to the shoulders. Both use the same fill
            // and expose one continuous contour for relation attachments.
            let outline = vec![
                Path::Move(point(mid - 8.0, shoulder)),
                Path::Cubic(
                    point(mid - 12.0, 21.0),
                    point(mid - 14.0, 17.0),
                    point(mid - 14.0, 13.5),
                ),
                Path::Cubic(
                    point(mid - 14.0, 6.0),
                    point(mid - 8.0, 0.0),
                    point(mid, 0.0),
                ),
                Path::Cubic(
                    point(mid + 8.0, 0.0),
                    point(mid + 14.0, 6.0),
                    point(mid + 14.0, 13.5),
                ),
                Path::Cubic(
                    point(mid + 14.0, 17.0),
                    point(mid + 12.0, 21.0),
                    point(mid + 8.0, shoulder),
                ),
                Path::Line(point(width - radius, shoulder)),
                Path::Quad(point(width, shoulder), point(width, shoulder + radius)),
                Path::Line(point(width, height - radius)),
                Path::Quad(point(width, height), point(width - radius, height)),
                Path::Line(point(radius, height)),
                Path::Quad(point(0.0, height), point(0.0, height - radius)),
                Path::Line(point(0.0, shoulder + radius)),
                Path::Quad(point(0.0, shoulder), point(radius, shoulder)),
                Path::Close,
            ];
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
    let r = 9.0_f64.min(w.min(h) / 6.0);
    let p = |x, y| bounds.origin.offset(Point { x, y });
    let mut outline = vec![Path::Move(p(2.0 * r, r))];
    for (span, coordinates) in [
        (w, (2.0 * r, r, 1.0, 0.0, 0.0, -r)),
        (h, (w - r, 2.0 * r, 0.0, 1.0, r, 0.0)),
        (w, (w - 2.0 * r, h - r, -1.0, 0.0, 0.0, r)),
        (h, (r, h - 2.0 * r, 0.0, -1.0, -r, 0.0)),
    ] {
        let (x, y, dx, dy, nx, ny) = coordinates;
        let length = span - 4.0 * r;
        // Scale the count along each edge but bound every lobe's depth in
        // physical units, even for long, narrow layout containers.
        let count = (length / 26.0).round().clamp(2.0, 20.0) as u32;
        let step = length / f64::from(count);
        for index in 0..count {
            let middle = (f64::from(index) + 0.5) * step;
            let end = (f64::from(index) + 1.0) * step;
            outline.push(Path::Quad(
                p(x + dx * middle + nx, y + dy * middle + ny),
                p(x + dx * end, y + dy * end),
            ));
        }
        let end = p(x + dx * length, y + dy * length);
        let turn = Point {
            x: dx * r,
            y: dy * r,
        };
        let next = Point {
            x: -dy * r,
            y: dx * r,
        };
        outline.push(Path::Quad(end.offset(turn), end.offset(turn).offset(next)));
    }
    outline.push(Path::Close);
    outline
}

pub(super) fn ellipse(bounds: Rect) -> Vec<Path> {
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
            (if before { 0.0 } else { width }, height * ACTOR_ARM_LEVEL)
        }
        Symbol::Actor | Symbol::ActorBusiness if before => (width / 2.0, 0.0),
        Symbol::Actor | Symbol::ActorBusiness => {
            (if x < width / 2.0 { 0.0 } else { width }, height)
        }
        Symbol::Boundary if horizontal && before => (0.0, y),
        Symbol::Circle => return tip,
        _ => return outline_intersection(outline, tip, adjacent).unwrap_or(tip),
    };
    bounds.origin.offset(Point { x, y })
}

pub(super) fn note_anchor(
    symbol: Option<Symbol>,
    bounds: Rect,
    outline: &[Path],
    side: &str,
) -> Rect {
    let Some((tip, adjacent)) = note_ray(bounds, side) else {
        return bounds;
    };
    let edge = symbol.map_or_else(
        || outline_intersection(outline, tip, adjacent).unwrap_or(tip),
        |symbol| attachment(symbol, bounds, outline, tip, adjacent),
    );
    Rect {
        origin: bounds.origin.offset(Point {
            x: edge.x - tip.x,
            y: edge.y - tip.y,
        }),
        size: bounds.size,
    }
}

pub(super) fn note_ray(bounds: Rect, side: &str) -> Option<(Point, Point)> {
    let Size { width, height } = bounds.size;
    let (x, y, dx, dy) = match side {
        "left" => (0.0, height / 2.0, -1.0, 0.0),
        "right" => (width, height / 2.0, 1.0, 0.0),
        "top" => (width / 2.0, 0.0, 0.0, -1.0),
        "bottom" => (width / 2.0, height, 0.0, 1.0),
        _ => return None,
    };
    let tip = bounds.origin.offset(Point { x, y });
    let adjacent = tip.offset(Point {
        x: 16.0 * dx,
        y: 16.0 * dy,
    });
    Some((tip, adjacent))
}

// Rectangular placement can meet a clipped corner or an inset cap. Sample
// curved segments in local scene coordinates for a sub-pixel intersection.
pub(super) fn outline_intersection(outline: &[Path], tip: Point, adjacent: Point) -> Option<Point> {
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
            assert_eq!(
                note_anchor(Some(symbol), bounds, &outline, placement),
                bounds
            );
        }
    }
}

#[cfg(test)]
mod contour_tests {
    use super::*;

    #[test]
    fn cloud_control_points_remain_in_bounds_for_long_and_tall_containers() {
        for size in [
            Size {
                width: 218.0,
                height: 605.0,
            },
            Size {
                width: 640.0,
                height: 105.0,
            },
            Size {
                width: 20.0,
                height: 20.0,
            },
        ] {
            let bounds = Rect {
                origin: Point { x: 23.0, y: 29.0 },
                size,
            };
            let outline = cloud(bounds);
            let mut radius = 0.0_f64;
            for command in outline {
                let check = |point: Point| {
                    let x = point.x - bounds.origin.x;
                    let y = point.y - bounds.origin.y;
                    assert!((-1e-8..=size.width + 1e-8).contains(&x), "{point:?}");
                    assert!((-1e-8..=size.height + 1e-8).contains(&y), "{point:?}");
                };
                match command {
                    Path::Move(point) => check(point),
                    Path::Quad(control, point) => {
                        check(control);
                        check(point);
                        let depth = (control.x - bounds.origin.x)
                            .min(bounds.origin.x + size.width - control.x)
                            .min(control.y - bounds.origin.y)
                            .min(bounds.origin.y + size.height - control.y);
                        radius = radius.max(depth);
                    }
                    Path::Close => {}
                    _ => unreachable!("quadratic contour"),
                }
            }
            assert!(radius <= 9.0 + 1e-8);
        }
    }
}
