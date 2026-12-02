//! Activity-specific measurements and root-space geometry for replaceable layouts.

use std::collections::BTreeMap;

use diagrs_core::{
    rich_text::{RichDocument, TextStyle},
    Block, Insets, Origin,
};
use diagrs_graphics::{
    Color, Font, Item, LightTheme, MeasuredText, OccurrenceId, Paint, PathCommand, Point,
    Presenter, Rect, Scene, Size,
};

use super::{Activity, Flow, Model, Node, NodeId, NodeKind, Presentation};

#[derive(Clone, Debug)]
pub struct View {
    pub model: Model,
    pub styles: Presentation,
}

impl View {
    pub fn node_occurrence(&self, id: NodeId) -> OccurrenceId {
        OccurrenceId(id.0)
    }

    pub fn flow_occurrence(&self, index: usize) -> OccurrenceId {
        OccurrenceId(self.model.nodes.len() + index)
    }

    pub fn node(&self, occurrence: OccurrenceId) -> Option<(NodeId, &Node)> {
        Some((NodeId(occurrence.0), self.model.nodes.get(occurrence.0)?))
    }

    pub fn flow(&self, occurrence: OccurrenceId) -> Option<(usize, &Flow)> {
        let index = occurrence.0.checked_sub(self.model.nodes.len())?;
        Some((index, self.model.flows.get(index)?))
    }

    pub fn origin(&self, occurrence: OccurrenceId) -> Option<&Origin> {
        self.node(occurrence)
            .map(|(_, node)| &node.origin)
            .or_else(|| self.flow(occurrence).map(|(_, flow)| &flow.origin))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Glyph {
    Initial,
    Action,
    Decision,
    Merge,
    Final,
}

pub struct MeasuredNode {
    pub id: OccurrenceId,
    pub glyph: Glyph,
    pub size: Size,
    pub label: Option<MeasuredText>,
    pub label_offset_y: f64,
    label_alignment: diagrs_core::rich_text::TextAlign,
    label_padding: Insets,
}

impl MeasuredNode {
    pub fn label_x(&self, center: f64, width: f64) -> f64 {
        use diagrs_core::rich_text::TextAlign;
        match self.label_alignment {
            TextAlign::Left => center - self.size.width / 2.0 + self.label_padding.left,
            TextAlign::Right => center + self.size.width / 2.0 - width - self.label_padding.right,
            TextAlign::Center => center - width / 2.0,
        }
    }
}

pub struct MeasuredFlow {
    pub id: OccurrenceId,
    pub from: NodeId,
    pub to: NodeId,
    pub label: Option<MeasuredText>,
}

pub struct Measured {
    /// Node IDs index this inventory. Flows retain authored order.
    pub nodes: Vec<MeasuredNode>,
    pub flows: Vec<MeasuredFlow>,
}

#[derive(Clone, Copy, Debug)]
pub struct PlacedNode {
    pub bounds: Rect,
    /// Top-left of the measured label when the node has text.
    pub label: Point,
}

#[derive(Clone, Debug)]
pub struct PlacedFlow {
    /// First and last points touch the glyph boundaries. The last leg defines the arrowhead.
    pub route: Vec<Point>,
    /// Top-left of the measured guard.
    pub label: Option<Point>,
}

#[derive(Default)]
pub struct Placement {
    pub size: Size,
    pub nodes: BTreeMap<OccurrenceId, PlacedNode>,
    pub flows: BTreeMap<OccurrenceId, PlacedFlow>,
}

pub struct ActivityPresenter {
    font: Font,
}

impl ActivityPresenter {
    pub fn new(font: Font) -> Self {
        Self { font }
    }
}

impl Presenter for ActivityPresenter {
    type Family = Activity;
    type View = View;
    type Measured = Measured;
    type Placement = Placement;

    fn view(&self, model: &Model) -> View {
        View {
            model: model.clone(),
            styles: Presentation::default(),
        }
    }

    fn view_with_source(&self, model: &Model, block: &Block) -> View {
        View {
            model: model.clone(),
            styles: block.presentation().cloned().unwrap_or_default(),
        }
    }

    fn measure(&self, view: &View) -> Measured {
        self.measure_with_widths(view, &BTreeMap::new())
    }

    fn measure_with_widths(&self, view: &View, widths: &BTreeMap<OccurrenceId, f64>) -> Measured {
        let label = |id,
                     text: &str,
                     rich: Option<&RichDocument>,
                     size,
                     style: &diagrs_core::ElementStyle| {
            let width = widths
                .get(&id)
                .copied()
                .or_else(|| style.wrap_width.as_ref().map(|v| v.value))
                .unwrap_or(f64::INFINITY);
            let name = style.font_name.as_ref().map(|v| v.value.as_str());
            let (bold, italic) = style
                .font_emphasis
                .as_ref()
                .map_or((false, false), |v| v.value);
            let alignment = style.line_alignment().unwrap_or_default();
            match rich {
                Some(doc) => self.font.measure_rich_aligned(
                    doc,
                    size,
                    width,
                    &TextStyle {
                        font: name.map(str::to_owned),
                        hyperlink: style.hyperlink_paint(),
                        bold: Some(bold),
                        italic: Some(italic),
                        ..Default::default()
                    },
                    &[],
                    alignment,
                ),
                None => {
                    let mut measured = self
                        .font
                        .for_run(name, text)
                        .measure_styled(text, size, width, bold, italic);
                    measured.align_lines(alignment);
                    measured
                }
            }
        };
        let nodes = view
            .model
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let id = NodeId(index);
                let (glyph, text, base, padding) = match &node.kind {
                    NodeKind::Start => (Glyph::Initial, None, (20.0_f64, 20.0_f64), (0.0, 0.0)),
                    NodeKind::Action(text) => {
                        (Glyph::Action, Some(text), (36.0, 34.0), (20.0, 14.0))
                    }
                    NodeKind::Decision(text) => {
                        (Glyph::Decision, Some(text), (32.0, 24.0), (28.0, 8.0))
                    }
                    NodeKind::Merge => (Glyph::Merge, None, (24.0, 24.0), (0.0, 0.0)),
                    NodeKind::End => {
                        let diameter = if view.styles.crossed_markers.contains(&id) {
                            20.0
                        } else {
                            22.0
                        };
                        (Glyph::Final, None, (diameter, diameter), (0.0, 0.0))
                    }
                };
                let label = text.map(|text| {
                    let style = match glyph {
                        Glyph::Action => &view.styles.action,
                        _ => &view.styles.diamond,
                    };
                    let default_size = if glyph == Glyph::Action { 12.0 } else { 11.0 };
                    label(
                        view.node_occurrence(id),
                        text,
                        view.styles.rich_nodes.get(&id),
                        style
                            .font_size
                            .as_ref()
                            .map_or(default_size, |size| size.value),
                        style,
                    )
                });
                let action = (glyph == Glyph::Action).then_some(&view.styles.action);
                let authored = action
                    .and_then(|style| style.padding.as_ref())
                    .map(|v| v.value);
                use diagrs_core::rich_text::TextAlign;
                let label_alignment = action
                    .and_then(|style| style.horizontal_alignment.as_ref())
                    .map_or(TextAlign::Center, |v| v.value);
                let label_padding = authored.unwrap_or(Insets {
                    top: padding.1 / 2.0,
                    bottom: padding.1 / 2.0,
                    left: padding.0 / 2.0,
                    right: padding.0 / 2.0,
                });
                let padding = authored.map_or(padding, |v| (v.left + v.right, v.top + v.bottom));
                let min_width = action
                    .and_then(|style| style.minimum_width.as_ref())
                    .map_or(base.0, |v| v.value);
                let content = label.as_ref().map_or(Size::default(), |label| label.size);
                MeasuredNode {
                    id: view.node_occurrence(id),
                    glyph,
                    size: Size {
                        width: min_width.max(content.width + padding.0),
                        height: authored
                            .map_or(base.1, |_| 1.0)
                            .max(content.height + padding.1),
                    },
                    label,
                    label_offset_y: authored.map_or(0.0, |v| match label_alignment {
                        TextAlign::Left => (v.top - v.bottom) / 2.0,
                        _ => (v.bottom - v.top) / 2.0,
                    }),
                    label_alignment,
                    label_padding,
                }
            })
            .collect();
        let flows = view
            .model
            .flows
            .iter()
            .enumerate()
            .map(|(index, flow)| MeasuredFlow {
                id: view.flow_occurrence(index),
                from: flow.from,
                to: flow.to,
                label: flow.label.as_ref().map(|text| {
                    label(
                        view.flow_occurrence(index),
                        text,
                        view.styles.rich_flows.get(&index),
                        view.styles
                            .arrow
                            .font_size
                            .as_ref()
                            .map_or(11.0, |size| size.value),
                        &view.styles.arrow,
                    )
                }),
            })
            .collect();
        Measured { nodes, flows }
    }

    fn paint(&self, view: &View, placed: &Placement) -> Scene {
        self.paint_with_measurements(view, &self.measure(view), placed)
    }

    fn paint_with_measurements(
        &self,
        view: &View,
        measured: &Measured,
        placed: &Placement,
    ) -> Scene {
        let mut scene = Scene {
            size: placed.size,
            ..Scene::default()
        };
        let canvas = view
            .styles
            .canvas
            .as_ref()
            .map_or(LightTheme::CANVAS, |v| v.value.into());

        let mut viewport = [
            Point::default(),
            Point {
                x: placed.size.width,
                y: placed.size.height,
            },
        ];
        let arrow = &view.styles.arrow;
        for (index, flow) in measured.flows.iter().enumerate() {
            let Some(geometry) = placed.flows.get(&flow.id) else {
                continue;
            };
            let style = view.styles.flows.get(&index).unwrap_or(arrow);
            if !style.hidden.as_ref().is_some_and(|value| value.value) {
                paint_flow(&mut scene, flow.id, &geometry.route, style, &mut viewport);
            }
        }

        for node in &measured.nodes {
            let Some(geometry) = placed.nodes.get(&node.id) else {
                continue;
            };
            paint_node(&mut scene, view, node, geometry);
        }

        for flow in &measured.flows {
            if let (Some(text), Some(origin)) = (
                &flow.label,
                placed.flows.get(&flow.id).and_then(|flow| flow.label),
            ) {
                item(
                    &mut scene,
                    flow.id,
                    Paint::Text {
                        origin,
                        text: text.clone(),
                        fill: arrow
                            .text
                            .as_ref()
                            .map_or(LightTheme::INK, |value| value.value.into()),
                    },
                );
            }
        }
        let [min, max] = viewport;
        scene.include_bounds(Rect {
            origin: min,
            size: Size {
                width: max.x - min.x,
                height: max.y - min.y,
            },
        });
        LightTheme::styled_canvas(&mut scene, canvas, &view.styles.canvas_decoration);
        scene
    }
}

fn paint_node(scene: &mut Scene, view: &View, node: &MeasuredNode, placed: &PlacedNode) {
    let Rect { origin, size } = placed.bounds;
    let at = |x, y| origin.offset(Point { x, y });
    let center = at(size.width / 2.0, size.height / 2.0);
    let style = match node.glyph {
        Glyph::Initial | Glyph::Final => {
            let radius = size.width.min(size.height) / 2.0;
            let ink = LightTheme::INK;
            if node.glyph == Glyph::Final {
                let terminal = NodeId(node.id.0);
                let style = if view.styles.stop_markers.contains(&terminal) {
                    &view.styles.stop
                } else {
                    &view.styles.end
                };
                let line = (!style.transparent_stroke.as_ref().is_some_and(|v| v.value))
                    .then(|| style.stroke.as_ref().map_or(ink, |v| v.value.into()));
                let Paint::Path { commands, .. } = circle(center, radius, None, line) else {
                    unreachable!("terminal circle")
                };
                scene.items.push(
                    Item {
                        occurrence: Some(node.id),
                        paint: Paint::patterned_path(
                            commands,
                            None,
                            None,
                            line,
                            style.stroke_width.as_ref().map_or(1.0, |v| v.value),
                            style.dash.as_ref().and_then(|v| v.value),
                        ),
                    }
                    .with_shadow(style.shadow.as_ref().map_or(0.0, |v| v.value)),
                );
                if view.styles.crossed_markers.contains(&terminal) {
                    let inset = radius * 0.62;
                    let at = |x, y| center.offset(Point { x, y });
                    item(
                        scene,
                        node.id,
                        Paint::styled_path(
                            vec![
                                PathCommand::Move(at(-inset, -inset)),
                                PathCommand::Line(at(inset, inset)),
                                PathCommand::Move(at(-inset, inset)),
                                PathCommand::Line(at(inset, -inset)),
                            ],
                            None,
                            None,
                            line,
                            2.5,
                        ),
                    );
                } else {
                    let fill = (!style.transparent_fill.as_ref().is_some_and(|v| v.value))
                        .then(|| style.fill.as_ref().map_or(ink, |v| v.value.into()));
                    let stroke = line.filter(|_| {
                        style.stroke.is_some()
                            || style.fill.is_some()
                            || style.transparent_fill.is_some()
                    });
                    item(
                        scene,
                        node.id,
                        circle(center, radius * 0.55, fill, stroke).with_fill_opacity(
                            style.fill_opacity.as_ref().map(|opacity| opacity.value),
                        ),
                    );
                }
            } else {
                let style = &view.styles.initial;
                let fill = (!style.transparent_fill.as_ref().is_some_and(|v| v.value))
                    .then(|| style.fill.as_ref().map_or(ink, |v| v.value.into()));
                let styled = style.fill.is_some()
                    || style.transparent_fill.is_some()
                    || style.stroke.is_some()
                    || style.stroke_width.is_some()
                    || style.dash.is_some();
                let stroke = (styled
                    && !style.transparent_stroke.as_ref().is_some_and(|v| v.value))
                .then(|| style.stroke.as_ref().map_or(ink, |v| v.value.into()));
                let Paint::Path { commands, .. } = circle(center, radius, fill, stroke) else {
                    unreachable!("terminal circle")
                };
                let paint = Paint::patterned_path(
                    commands,
                    fill,
                    style.fill_end,
                    stroke,
                    style.stroke_width.as_ref().map_or(1.0, |v| v.value),
                    style.dash.as_ref().and_then(|v| v.value),
                )
                .with_fill_opacity(style.fill_opacity.as_ref().map(|opacity| opacity.value));
                scene.items.push(
                    Item {
                        occurrence: Some(node.id),
                        paint,
                    }
                    .with_shadow(style.shadow.as_ref().map_or(0.0, |v| v.value)),
                );
            }
            return;
        }
        Glyph::Action => &view.styles.action,
        Glyph::Decision | Glyph::Merge => &view.styles.diamond,
    };
    let fill = (!style
        .transparent_fill
        .as_ref()
        .is_some_and(|fill| fill.value))
    .then(|| {
        style
            .fill
            .as_ref()
            .map_or(LightTheme::ELEMENT, |value| value.value.into())
    });
    let stroke = style
        .stroke
        .as_ref()
        .map_or(LightTheme::LINE, |value| value.value.into());
    let outline = match node.glyph {
        Glyph::Action => Paint::frame(
            placed.bounds,
            style
                .corner_radius
                .as_ref()
                .map_or(10.0, |radius| radius.value),
            fill,
            stroke,
        ),
        Glyph::Decision | Glyph::Merge => {
            // Decisions have a flat middle wide enough for their label.
            let inset = if node.glyph == Glyph::Decision {
                12.0
            } else {
                size.width / 2.0
            };
            polygon(
                &[
                    at(0.0, size.height / 2.0),
                    at(inset, 0.0),
                    at(size.width - inset, 0.0),
                    at(size.width, size.height / 2.0),
                    at(size.width - inset, size.height),
                    at(inset, size.height),
                ],
                fill,
                Some(stroke),
            )
        }
        _ => unreachable!("terminal glyphs already painted"),
    };
    let Paint::Path {
        commands,
        fill,
        stroke,
    } = outline
    else {
        unreachable!("activity outline")
    };
    scene.items.push(
        Item {
            occurrence: Some(node.id),
            paint: Paint::patterned_path(
                commands,
                fill,
                style.fill_end,
                stroke,
                style.stroke_width.as_ref().map_or(1.0, |value| value.value),
                style.dash.as_ref().and_then(|value| value.value),
            )
            .with_fill_opacity(style.fill_opacity.as_ref().map(|opacity| opacity.value)),
        }
        .with_shadow(style.shadow.as_ref().map_or(0.0, |v| v.value)),
    );
    if let Some(text) = &node.label {
        item(
            scene,
            node.id,
            Paint::Text {
                origin: placed.label,
                text: text.clone(),
                fill: style
                    .text
                    .as_ref()
                    .map_or(LightTheme::INK, |value| value.value.into()),
            },
        );
    }
}

fn paint_flow(
    scene: &mut Scene,
    id: OccurrenceId,
    route: &[Point],
    style: &diagrs_core::ElementStyle,
    viewport: &mut [Point; 2],
) {
    let color = style
        .stroke
        .as_ref()
        .map_or(LightTheme::LINE, |value| value.value.into());
    let width = style.stroke_width.as_ref().map_or(1.0, |value| value.value);
    let dash = style.dash.as_ref().and_then(|value| value.value);
    let head_color = (!style
        .transparent_head
        .as_ref()
        .is_some_and(|fill| fill.value))
    .then(|| {
        style
            .head_color
            .as_ref()
            .map_or(color, |value| value.value.into())
    });
    if let Some(tracks) = style
        .activity_tracks
        .as_ref()
        .filter(|v| !v.value.is_empty())
    {
        let midpoint = ((tracks.value.len() - 1) as f64) / 2.0;
        let gap = style
            .activity_track_gap
            .as_ref()
            .map_or(0.0, |v| f64::from(v.value));
        for (index, track) in tracks.value.iter().enumerate() {
            if track.hidden {
                continue;
            }
            let displacement = (index as f64 - midpoint) * (2.0 + gap);
            let points = parallel_flow(route, displacement);
            let ink = track.color.map_or(color, Into::into);
            let width = if gap > 0.0 && track.dash.flatten().is_some() {
                1.5
            } else {
                track.width.unwrap_or(width)
            };
            let padding = 4.0 + width / 2.0;
            let [min, max] = &mut *viewport;
            for point in &points {
                min.x = min.x.min(point.x - padding);
                min.y = min.y.min(point.y - padding);
                max.x = max.x.max(point.x + padding);
                max.y = max.y.max(point.y + padding);
            }
            paint_flow_track(
                scene,
                id,
                &points,
                ink,
                width,
                track.dash.unwrap_or(dash),
                Some(ink),
            );
        }
    } else {
        paint_flow_track(scene, id, route, color, width, dash, head_color);
    }
}

fn parallel_flow(route: &[Point], displacement: f64) -> Vec<Point> {
    route
        .iter()
        .enumerate()
        .map(|(index, &point)| {
            let next = route.get(index + 1);
            let previous = index.checked_sub(1).and_then(|i| route.get(i));
            let vertical = next.into_iter().chain(previous).any(|p| p.y != point.y);
            let horizontal = next.into_iter().chain(previous).any(|p| p.x != point.x);
            point.offset(Point {
                x: if vertical { displacement } else { 0.0 },
                y: if horizontal { displacement } else { 0.0 },
            })
        })
        .collect()
}

fn paint_flow_track(
    scene: &mut Scene,
    id: OccurrenceId,
    route: &[Point],
    color: Color,
    width: f64,
    dash: Option<diagrs_core::DashPattern>,
    head_color: Option<Color>,
) {
    let [start, rest @ ..] = route else { return };
    let [.., previous, tip] = route else { return };
    let dx = tip.x - previous.x;
    let dy = tip.y - previous.y;
    let length = dx.hypot(dy);
    if length <= f64::EPSILON {
        return;
    }
    let depth = length.min(8.0);
    let base = Point {
        x: tip.x - dx / length * depth,
        y: tip.y - dy / length * depth,
    };
    let wing = Point {
        x: -dy / length * 3.5,
        y: dx / length * 3.5,
    };
    item(
        scene,
        id,
        Paint::patterned_path(
            std::iter::once(PathCommand::Move(*start))
                .chain(rest.iter().copied().map(PathCommand::Line))
                .collect(),
            None,
            None,
            Some(color),
            width,
            dash,
        ),
    );
    if let Some(head_color) = head_color {
        item(
            scene,
            id,
            polygon(
                &[
                    base.offset(wing),
                    *tip,
                    Point {
                        x: base.x - wing.x,
                        y: base.y - wing.y,
                    },
                ],
                Some(head_color),
                None,
            ),
        );
    }
}

fn polygon(points: &[Point], fill: Option<Color>, stroke: Option<Color>) -> Paint {
    let mut commands = vec![PathCommand::Move(points[0])];
    commands.extend(points[1..].iter().copied().map(PathCommand::Line));
    commands.push(PathCommand::Close);
    Paint::Path {
        commands,
        fill,
        stroke,
    }
}

fn circle(center: Point, radius: f64, fill: Option<Color>, stroke: Option<Color>) -> Paint {
    let at = |x, y| center.offset(Point { x, y });
    let tangent = radius * 0.552_284_749_8;
    Paint::Path {
        commands: vec![
            PathCommand::Move(at(radius, 0.0)),
            PathCommand::Cubic(at(radius, tangent), at(tangent, radius), at(0.0, radius)),
            PathCommand::Cubic(at(-tangent, radius), at(-radius, tangent), at(-radius, 0.0)),
            PathCommand::Cubic(
                at(-radius, -tangent),
                at(-tangent, -radius),
                at(0.0, -radius),
            ),
            PathCommand::Cubic(at(tangent, -radius), at(radius, -tangent), at(radius, 0.0)),
            PathCommand::Close,
        ],
        fill,
        stroke,
    }
}

fn item(scene: &mut Scene, id: OccurrenceId, paint: Paint) {
    scene.items.push(Item {
        occurrence: Some(id),
        paint,
    });
}
