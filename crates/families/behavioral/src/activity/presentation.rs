//! Activity-specific measurements and root-space geometry for replaceable layouts.

use std::collections::BTreeMap;

use diagrs_core::{
    rich_text::{RichDocument, TextStyle},
    AnnotationKind, Block, Insets, Origin,
};
use diagrs_graphics::{
    annotate_with_note_anchors, AnnotationLabel, Color, Font, Item, LightTheme, MeasuredText,
    NoteTarget, OccurrenceId, Paint, PathCommand, Point, Presenter, Rect, Scene, Size,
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

    fn annotation_occurrence(&self, index: usize) -> OccurrenceId {
        OccurrenceId(self.model.nodes.len() + self.model.flows.len() + index)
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
            .or_else(|| {
                let index = occurrence.0.checked_sub(self.annotation_occurrence(0).0)?;
                Some(&self.styles.document.annotations.get(index)?.origin)
            })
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
    pub annotations: Vec<AnnotationLabel>,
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
                    &view.styles.document.sprites,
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
            .with_foreground_opacity(style.text_alpha())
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
                    .map_or(base.0, |v| v.value.max(base.0));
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
        let document = &view.styles.document;
        let annotations = document
            .annotations
            .iter()
            .map(|annotation| {
                AnnotationLabel::measure(annotation, &self.font, &document.sprites, None)
            })
            .collect();
        Measured {
            nodes,
            flows,
            annotations,
        }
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
        let mut flow_labels = BTreeMap::new();
        for (index, flow) in measured.flows.iter().enumerate() {
            let Some(geometry) = placed.flows.get(&flow.id) else {
                continue;
            };
            let style = view.styles.flows.get(&index).unwrap_or(arrow);
            let mut label = geometry
                .label
                .zip(flow.label.as_ref())
                .map(|(origin, text)| Rect {
                    origin,
                    size: text.size,
                });
            if !style.hidden.as_ref().is_some_and(|value| value.value) {
                paint_flow(
                    &mut scene,
                    flow.id,
                    &geometry.route,
                    style,
                    &mut viewport,
                    &mut label,
                );
            }
            if let Some(label) = label {
                flow_labels.insert(flow.id, label);
            }
        }

        for node in &measured.nodes {
            let Some(geometry) = placed.nodes.get(&node.id) else {
                continue;
            };
            paint_node(&mut scene, view, node, geometry);
        }

        for flow in &measured.flows {
            if let (Some(text), Some(label)) = (&flow.label, flow_labels.get(&flow.id)) {
                item(
                    &mut scene,
                    flow.id,
                    Paint::Text {
                        origin: label.origin,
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
        let document = &view.styles.document;
        if !measured.annotations.is_empty() {
            let shift = Point {
                x: (-min.x).max(0.0),
                y: (-min.y).max(0.0),
            };
            let shift_bounds = |bounds: Rect| Rect {
                origin: bounds.origin.offset(shift),
                ..bounds
            };
            let obstacles: Vec<_> = placed
                .nodes
                .values()
                .map(|node| node.bounds)
                .chain(flow_labels.values().copied())
                .map(shift_bounds)
                .collect();
            let mut annotations = std::borrow::Cow::Borrowed(document.annotations.as_slice());
            let leading = document.annotations.iter().position(|note| {
                note.kind == AnnotationKind::Note
                    && note.targets.is_empty()
                    && note.without_leader
                    && !note.suppressed
            });
            if let Some(index) = leading {
                annotations.to_mut()[index].placement = "top".to_owned();
            }
            annotate_with_note_anchors(
                &mut scene,
                &annotations,
                &measured.annotations,
                &obstacles,
                &[],
                |_| None,
                |index, annotation| {
                    if leading == Some(index) {
                        return Some(placed.nodes.get(&view.node_occurrence(NodeId(0))).map(
                            |first| {
                                NoteTarget {
                                    occurrence: view.annotation_occurrence(index),
                                    bounds: shift_bounds(first.bounds),
                                }
                                .into()
                            },
                        ));
                    }
                    if let Some(&relation) = document.relationship_notes.get(&index) {
                        let occurrence = view.flow_occurrence(relation);
                        return Some(placed.flows.get(&occurrence).and_then(|flow| {
                            let mut target = NoteTarget::relationship(
                                occurrence,
                                &flow.route,
                                flow_labels.get(&occurrence).copied(),
                            )?;
                            target.bounds = shift_bounds(target.bounds);
                            Some(target.into())
                        }));
                    }
                    NoteTarget::from_targets(annotation, |id| {
                        let occurrence = view.node_occurrence(id);
                        let mut bounds = shift_bounds(placed.nodes.get(&occurrence)?.bounds);
                        if annotation.without_leader {
                            let side = &annotation.placement;
                            let label = &measured.annotations[index];
                            // Keep a floating note on its action's row when the
                            // neighboring branch occupies its preferred position.
                            let mut body = label.note_bounds(bounds, side, &[], &[]);
                            while let Some(obstacle) = obstacles.iter().find(|obstacle| {
                                obstacle.origin.x < body.origin.x + body.size.width
                                    && body.origin.x < obstacle.origin.x + obstacle.size.width
                                    && obstacle.origin.y < body.origin.y + body.size.height
                                    && body.origin.y < obstacle.origin.y + obstacle.size.height
                            }) {
                                let offset = if side == "left" {
                                    obstacle.origin.x - body.origin.x - body.size.width - 5.0
                                } else {
                                    obstacle.origin.x + obstacle.size.width - body.origin.x + 5.0
                                };
                                bounds.origin.x += offset;
                                body.origin.x += offset;
                            }
                        }
                        Some(NoteTarget { occurrence, bounds })
                    })
                },
            );
        }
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
                let line = (!style.has_transparent_stroke())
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
                        )
                        .with_stroke_opacity(style.stroke_alpha()),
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
                        )
                        .with_stroke_opacity(style.stroke_alpha()),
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
                        circle(center, radius * 0.55, fill, stroke)
                            .with_stroke_opacity(style.stroke_alpha())
                            .with_fill_opacity(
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
                let stroke = (styled && !style.has_transparent_stroke())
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
                .with_stroke_opacity(style.stroke_alpha())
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
    } = outline.with_transparent_stroke(style.has_transparent_stroke())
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
            .with_stroke_opacity(style.stroke_alpha())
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
    label: &mut Option<Rect>,
) {
    let color = style
        .stroke
        .as_ref()
        .map_or(LightTheme::LINE, |value| value.value.into());
    let width = style.stroke_width.as_ref().map_or(1.0, |value| value.value);
    let dash = style.dash.as_ref().and_then(|value| value.value);
    let shaft = (!style.has_transparent_stroke()).then_some((color, style.stroke_alpha()));
    let head_color = if style.has_transparent_head() {
        None
    } else {
        style
            .head_color
            .as_ref()
            .map(|value| (value.value.into(), style.head_alpha()))
            .or(shaft)
    };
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
        let route = track_route(route);
        let offsets = track_offsets(&route);
        let reversed = offsets.first().is_some_and(|point| point.x < 0.0);
        let spacing = (2.0 + gap).min(track_spacing_limit(&route, &offsets, midpoint));
        let mut ink_range = None::<(f64, f64)>;
        for index in 0..tracks.value.len() {
            let color_index = if reversed {
                tracks.value.len() - 1 - index
            } else {
                index
            };
            let track = tracks.value[color_index];
            if track.hidden {
                continue;
            }
            let displacement = (index as f64 - midpoint) * spacing;
            let points: Vec<_> = route
                .iter()
                .zip(&offsets)
                .map(|(&point, offset)| {
                    point.offset(Point {
                        x: offset.x * displacement,
                        y: offset.y * displacement,
                    })
                })
                .collect();
            let opacity = style
                .activity_track_opacities
                .as_ref()
                .and_then(|values| values.value.get(color_index))
                .copied()
                .flatten();
            let ink = track.color.map_or(shaft, |color| {
                (opacity != Some(0)).then_some((color.into(), opacity))
            });
            let head = ink;
            let width = track.width.unwrap_or_else(|| {
                if track.dash.flatten().is_none() {
                    width
                } else if gap > 0.0 {
                    1.5
                } else if index + 1 == tracks.value.len() {
                    2.0
                } else {
                    3.0
                }
            });
            let padding = 4.0 + width / 2.0;
            let [min, max] = &mut *viewport;
            for point in &points {
                min.x = min.x.min(point.x - padding);
                min.y = min.y.min(point.y - padding);
                max.x = max.x.max(point.x + padding);
                max.y = max.y.max(point.y + padding);
            }
            if let Some(bounds) = label {
                if let Some((left, right)) = label_ink_range(&points, *bounds, padding) {
                    ink_range = Some(ink_range.map_or((left, right), |(before, after)| {
                        (before.min(left), after.max(right))
                    }));
                }
            }
            paint_flow_track(
                scene,
                id,
                &points,
                ink,
                width,
                track.dash.unwrap_or(dash),
                head,
            );
        }
        if let (Some(label), Some((left, right))) = (label, ink_range) {
            let origin = label.origin.x;
            let end = origin + label.size.width;
            if origin < right && end > left {
                let base = label_ink_range(&route, *label, 4.0).unwrap_or((left, right));
                let on_left = origin + end < base.0 + base.1;
                label.origin.x = if on_left {
                    left - label.size.width
                } else {
                    right
                };
                viewport[0].x = viewport[0].x.min(label.origin.x);
                viewport[1].x = viewport[1].x.max(label.origin.x + label.size.width);
            }
        }
    } else {
        paint_flow_track(scene, id, route, shaft, width, dash, head_color);
    }
}

// A straight run may cross several layout rows. Keep only its two ends when
// finding the shortest bend, without changing the route returned by layout.
fn track_route(route: &[Point]) -> Vec<Point> {
    let between = |a: f64, b: f64, c: f64| (a < b && b < c) || (c < b && b < a);
    let mut result: Vec<Point> = Vec::with_capacity(route.len());
    for &point in route {
        match result.as_mut_slice() {
            [.., previous] if *previous == point => {}
            [.., start, previous]
                if (start.x == previous.x
                    && previous.x == point.x
                    && between(start.y, previous.y, point.y))
                    || (start.y == previous.y
                        && previous.y == point.y
                        && between(start.x, previous.x, point.x)) =>
            {
                *previous = point;
            }
            _ => result.push(point),
        }
    }
    result
}

fn label_ink_range(route: &[Point], label: Rect, padding: f64) -> Option<(f64, f64)> {
    let top = label.origin.y - padding;
    let bottom = label.origin.y + label.size.height + padding;
    route
        .windows(2)
        .filter_map(|segment| {
            let [a, b] = [segment[0], segment[1]];
            let start = a.y.min(b.y).max(top);
            let end = a.y.max(b.y).min(bottom);
            if start > end {
                return None;
            }
            if a.y == b.y {
                return Some((a.x.min(b.x) - padding, a.x.max(b.x) + padding));
            }
            let x_at = |y| a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
            let (x1, x2) = (x_at(start), x_at(end));
            Some((x1.min(x2) - padding, x1.max(x2) + padding))
        })
        .reduce(|(left, right), (a, b)| (left.min(a), right.max(b)))
}

fn normal(a: Point, b: Point) -> (Point, f64) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx.hypot(dy);
    (
        Point {
            x: dy / len,
            y: -dx / len,
        },
        len,
    )
}

fn dot(a: Point, b: Point) -> f64 {
    a.x * b.x + a.y * b.y
}

/// Unit offsets for parallel tracks, including polylines from custom layouts.
fn track_offsets(route: &[Point]) -> Vec<Point> {
    let normals: Vec<_> = route.windows(2).map(|p| normal(p[0], p[1]).0).collect();
    let Some(&first) = normals.first() else {
        return Vec::new();
    };
    let sign = if normals.iter().all(|n| n.x == 0.0 || n.y == 0.0) {
        let bend = normals.iter().find(|n| (n.x == 0.0) != (first.x == 0.0));
        // Pinned track order depends on the first turn and on color reversal
        // when that turn begins with a negative horizontal offset.
        match bend {
            Some(next) if first.x == 0.0 => -first.y * next.x,
            Some(next) => first.x * next.y,
            None => first.x + first.y,
        }
    } else if first.x.abs() > first.y.abs() {
        first.x.signum()
    } else {
        first.y.signum()
    };
    route
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let before = normals[index.saturating_sub(1)];
            let after = normals[index.min(normals.len() - 1)];
            let join = 1.0 + dot(before, after);
            if join > 0.125 {
                // Intersect the two translated segments. Very sharp and reversed
                // joins use the outgoing normal instead of a long miter.
                Point {
                    x: (before.x + after.x) * sign / join,
                    y: (before.y + after.y) * sign / join,
                }
            } else {
                Point {
                    x: after.x * sign,
                    y: after.y * sign,
                }
            }
        })
        .collect()
}

// Keep the inner track from doubling back when a large gap reaches a short bend.
fn track_spacing_limit(route: &[Point], offsets: &[Point], midpoint: f64) -> f64 {
    route
        .windows(2)
        .zip(offsets.windows(2))
        .filter_map(|(segment, normals)| {
            let (perpendicular, length) = normal(segment[0], segment[1]);
            let along = Point {
                x: -perpendicular.y,
                y: perpendicular.x,
            };
            let shrink = (dot(normals[1], along) - dot(normals[0], along)).abs() * midpoint;
            (shrink > f64::EPSILON).then(|| (length - 1.0).max(0.0) / shrink)
        })
        .fold(f64::INFINITY, f64::min)
}

fn paint_flow_track(
    scene: &mut Scene,
    id: OccurrenceId,
    route: &[Point],
    color: Option<(Color, Option<u8>)>,
    width: f64,
    dash: Option<diagrs_core::DashPattern>,
    head_color: Option<(Color, Option<u8>)>,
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
    if let Some((color, opacity)) = color {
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
            )
            .with_stroke_opacity(opacity),
        );
    }
    if let Some((head_color, opacity)) = head_color {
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
            )
            .with_fill_opacity(opacity),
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

#[cfg(test)]
mod tests {
    use super::*;
    use diagrs_core::{ConnectorTrack, DashPattern, ElementStyle, SourceFile, Styled};

    #[test]
    fn styled_tracks_on_a_custom_diagonal_route_are_separated() {
        let start = Point { x: 0.0, y: 0.0 };
        let end = Point { x: 1.0, y: 100.0 };
        let source = SourceFile::new("activity.puml", "tracks");
        let track = ConnectorTrack {
            color: Some([10, 20, 30]),
            dash: Some(Some(DashPattern::DASHED)),
            width: Some(7.0),
            hidden: false,
        };
        let style = ElementStyle {
            activity_tracks: Some(Styled {
                value: vec![track; 3],
                origin: Origin::direct(source.full_span()),
            }),
            ..ElementStyle::default()
        };
        let mut scene = Scene::default();
        paint_flow(
            &mut scene,
            OccurrenceId(0),
            &[start, end],
            &style,
            &mut [start, end],
            &mut None,
        );
        let mut starts = Vec::new();
        let perpendicular = normal(start, end).0;
        for item in scene.items {
            if let Paint::StyledPath {
                commands,
                stroke: Some((_, width)),
                ..
            } = item.paint
            {
                assert_eq!(width, 7.0);
                if let PathCommand::Move(point) = commands[0] {
                    starts.push(dot(point, perpendicular));
                }
            }
        }
        assert_eq!(starts.len(), 3);
        assert!(starts
            .windows(2)
            .all(|pair| ((pair[1] - pair[0]).abs() - 2.0).abs() < 1e-6));
    }
}
