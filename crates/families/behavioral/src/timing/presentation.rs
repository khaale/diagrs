//! Timing placement uses shared, ordered ticks and independent lifeline bands.

use std::collections::{BTreeMap, HashMap};

use diagrs_core::{
    rich_text::{Inline, Located, RichBlock, RichDocument, TextStyle},
    Block, DashPattern, ElementStyle, Origin, UmlNodeKey, UmlPresentation,
};
use diagrs_graphics::{
    annotate_with_note_anchors, AnnotationLabel, Color, Font, Item, LayoutEngine, LayoutIssue,
    LayoutOptions, LayoutOutput, LightTheme as Theme, MeasuredText, NoteTarget, OccurrenceId as Id,
    Paint, PathCommand as Path, Point, Presenter, Rect, Scene, Size,
};

use super::{has_stroke, EventKind, LifelineId, LifelineKind, Model, Presentation, Time, Timing};

const INSET: f64 = 14.0;
const RAIL: f64 = 12.0;
const STATE_HEIGHT: f64 = 24.0;

#[derive(Clone)]
pub struct View {
    model: Model,
    styles: Presentation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimingObject {
    Lifeline(LifelineId),
    Event(usize),
    Timestamp(Time),
}

impl View {
    /// The typed model object associated with a view-local scene occurrence.
    pub fn object(&self, id: Id) -> Option<TimingObject> {
        self.association(id).map(|(object, _)| object)
    }

    pub fn origin(&self, id: Id) -> Option<&Origin> {
        self.association(id).map(|(_, origin)| origin)
    }

    fn event_style(&self, id: Id) -> Option<&ElementStyle> {
        self.origin(id)
            .and_then(|origin| self.styles.uml.styles.get(origin))
    }

    fn association(&self, id: Id) -> Option<(TimingObject, &Origin)> {
        if let Some(lane) = self.model.lifelines.get(id.0) {
            return Some((TimingObject::Lifeline(LifelineId(id.0)), &lane.origin));
        }
        let offset = id.0 - self.model.lifelines.len();
        if let Some(event) = self.model.events.get(offset) {
            return Some((TimingObject::Event(offset), &event.origin));
        }
        self.model
            .events
            .get(offset - self.model.events.len())
            .map(|event| (TimingObject::Timestamp(event.time), &event.time_origin))
    }
}

pub struct TimingPresenter {
    font: Font,
}

impl TimingPresenter {
    pub fn new(font: Font) -> Self {
        Self { font }
    }
}

pub struct Lane {
    pub id: Id,
    pub kind: LifelineKind,
    pub title: MeasuredText,
    pub levels: Vec<(Id, MeasuredText)>,
    pub level_height: f64,
}

impl Lane {
    fn row_height(&self) -> f64 {
        let level = self.level_height;
        match self.kind {
            LifelineKind::Robust => self.levels.len().max(1) as f64 * level,
            LifelineKind::Concise => level,
        }
    }

    fn level_y(&self, top: f64, level: usize) -> f64 {
        let index = if self.kind == LifelineKind::Robust {
            level
        } else {
            0
        };
        top + self.title.size.height + INSET + (index as f64 + 0.5) * self.level_height
    }
}

pub struct Tick {
    pub id: Id,
    pub time: Time,
    pub label: MeasuredText,
    pub events: Vec<TimedEvent>,
}

pub struct TimedEvent {
    pub id: Id,
    pub kind: Mark,
    pub label: Option<MeasuredText>,
}

pub enum Mark {
    Change { lane: usize, level: usize },
    Message { from: usize, to: usize },
}

pub struct Measured {
    pub lanes: Vec<Lane>,
    pub ticks: Vec<Tick>,
    pub annotations: Vec<AnnotationLabel>,
    pub lane_note_padding: Vec<[f64; 2]>,
}

/// The layout contract returns indexes in measured order and root coordinates.
pub struct Placement {
    pub size: Size,
    pub lanes: Vec<f64>,
    pub ticks: Vec<f64>,
    pub end: f64,
    pub axis: f64,
    pub messages: BTreeMap<Id, MessagePlacement>,
}

pub struct MessagePlacement {
    pub source: Point,
    pub target: Point,
    pub label: Option<Point>,
}

pub struct TimingLayout;

impl LayoutEngine<Measured, Placement> for TimingLayout {
    fn place(
        &self,
        measured: &Measured,
        _: LayoutOptions,
    ) -> Result<LayoutOutput<Placement>, LayoutIssue> {
        let lanes = &measured.lanes;
        let label_column = lanes
            .iter()
            .map(|lane| {
                lane.title.size.width.max(
                    lane.levels
                        .iter()
                        .map(|(_, level)| level.size.width)
                        .fold(0.0, f64::max),
                )
            })
            .fold(0.0, f64::max);
        let mut y = INSET;
        let lanes: Vec<_> = lanes
            .iter()
            .enumerate()
            .map(|(index, lane)| {
                let [above, below] = measured
                    .lane_note_padding
                    .get(index)
                    .copied()
                    .unwrap_or_default();
                y += above;
                let top = y;
                y += lane.title.size.height + INSET + lane.row_height() + 2.0 * INSET + below;
                top
            })
            .collect();

        let tick_label_width = measured
            .ticks
            .iter()
            .map(|tick| tick.label.size.width)
            .fold(0.0, f64::max);
        let mut x = (label_column + 3.0 * INSET).max(tick_label_width / 2.0 + INSET);
        let mut ticks = Vec::new();
        // Equal time intervals use equal distances. Very short intervals keep
        // enough room for labels even when a time window has a large outlier.
        let min_gap = measured
            .ticks
            .iter()
            .flat_map(|tick| {
                std::iter::once(tick.label.size.width).chain(
                    tick.events
                        .iter()
                        .filter_map(|event| event.label.as_ref().map(|label| label.size.width)),
                )
            })
            .fold(0.0, f64::max)
            + 2.0 * INSET;
        let min_gap = min_gap.max(48.0);
        let max_interval = measured
            .ticks
            .windows(2)
            .map(|pair| pair[1].time.0 as f64 - pair[0].time.0 as f64)
            .fold(1.0, f64::max);
        for (index, tick) in measured.ticks.iter().enumerate() {
            ticks.push(x);
            let distance = measured.ticks.get(index + 1).map_or(0.0, |next| {
                (next.time.0 as f64 - tick.time.0 as f64) / max_interval * min_gap * 1.5
            });
            x += min_gap.max(distance);
        }
        let messages = place_messages(measured, &lanes, &ticks);
        let tick_label_height = measured
            .ticks
            .iter()
            .map(|tick| tick.label.size.height)
            .fold(0.0, f64::max);
        for event in measured.ticks.iter().flat_map(|tick| &tick.events) {
            if let Some((origin, label)) = messages
                .get(&event.id)
                .and_then(|message| message.label)
                .zip(event.label.as_ref())
            {
                y = y.max(origin.y + label.size.height + INSET);
            }
        }
        Ok(LayoutOutput {
            placement: Placement {
                size: Size {
                    width: x + INSET,
                    height: y + (tick_label_height + 8.0 + INSET).max(3.0 * INSET),
                },
                lanes,
                ticks,
                end: x,
                axis: y,
                messages,
            },
            warnings: Vec::new(),
        })
    }
}

fn place_messages(
    measured: &Measured,
    lanes: &[f64],
    ticks: &[f64],
) -> BTreeMap<Id, MessagePlacement> {
    let mut placed = BTreeMap::new();
    let mut current = vec![0; measured.lanes.len()];
    let level_y = |lane: usize, level| measured.lanes[lane].level_y(lanes[lane], level);
    for (tick, &x) in measured.ticks.iter().zip(ticks) {
        // Changes at the shared time establish the levels reached by its messages.
        for event in &tick.events {
            if let Mark::Change { lane, level } = event.kind {
                current[lane] = level;
            }
        }
        let mut next_label = INSET;
        for event in &tick.events {
            let Mark::Message { from, to } = event.kind else {
                continue;
            };
            let source = Point {
                x,
                y: level_y(from, current[from]),
            };
            let target = Point {
                x,
                y: level_y(to, current[to]),
            };
            let label = event.label.as_ref().map(|label| {
                let y = ((source.y + target.y - label.size.height) / 2.0).max(next_label);
                next_label = y + label.size.height + 2.0;
                Point { x: x + 7.0, y }
            });
            placed.insert(
                event.id,
                MessagePlacement {
                    source,
                    target,
                    label,
                },
            );
        }
    }
    placed
}

impl Presenter for TimingPresenter {
    type Family = Timing;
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
        let mut view = self.view(model);
        if let Some(styles) = block.presentation::<Presentation>() {
            view.styles = styles.clone();
        } else if let Some(labels) = block.presentation::<UmlPresentation>() {
            view.styles.uml = labels.clone();
        }
        view
    }

    fn measure(&self, view: &View) -> Measured {
        self.measure_with_widths(view, &BTreeMap::new())
    }

    fn measure_with_widths(&self, view: &View, widths: &BTreeMap<Id, f64>) -> Measured {
        let measure =
            |id, text: &str, origin: Option<&Origin>, size, bold, style: Option<&ElementStyle>| {
                let width = widths.get(&id).copied().unwrap_or(230.0);
                let (bold, italic) = style
                    .and_then(|s| s.font_emphasis.as_ref())
                    .map_or((bold, false), |v| v.value);
                let font_name = style
                    .and_then(|s| s.font_name.as_ref())
                    .map(|v| v.value.as_str());
                let size = style
                    .and_then(|style| style.font_size.as_ref())
                    .map_or(size, |size| size.value);
                let color = style
                    .and_then(|style| style.text.as_ref())
                    .map(|color| color.value);
                let rich = origin.and_then(|origin| view.styles.uml.label(origin, text));
                if rich.is_none() && color.is_none() {
                    return self
                        .font
                        .for_run(font_name, text)
                        .measure_styled(text, size, width, bold, italic);
                }
                let generated;
                let rich = if let Some(rich) = rich {
                    rich
                } else {
                    generated = RichDocument {
                        blocks: vec![Located::generated(RichBlock::Paragraph(vec![
                            Located::generated(Inline::Text(text.to_owned())),
                        ]))],
                    };
                    &generated
                };
                self.font.measure_rich(
                    rich,
                    size,
                    width,
                    &TextStyle {
                        font: font_name.map(str::to_owned),
                        hyperlink: style.and_then(ElementStyle::hyperlink_paint),
                        bold: Some(bold),
                        italic: Some(italic),
                        foreground: color,
                        foreground_opacity: style.and_then(ElementStyle::text_alpha),
                        ..Default::default()
                    },
                    &[],
                )
            };
        let mut lanes: Vec<_> = view
            .model
            .lifelines
            .iter()
            .enumerate()
            .map(|(index, lane)| Lane {
                id: Id(index),
                kind: lane.kind,
                title: measure(
                    Id(index),
                    &lane.name,
                    Some(&lane.origin),
                    Theme::LABEL_SIZE,
                    true,
                    view.styles.uml.styles.get(&lane.origin),
                ),
                levels: Vec::new(),
                level_height: STATE_HEIGHT,
            })
            .collect();
        let mut levels = vec![HashMap::new(); lanes.len()];
        let mut ticks = BTreeMap::new();
        let event_base = lanes.len();
        let tick_base = event_base + view.model.events.len();
        for (index, event) in view.model.events.iter().enumerate() {
            let event_id = Id(event_base + index);
            let style = view.styles.uml.styles.get(&event.origin);
            let (kind, label) = match &event.kind {
                EventKind::Change { lifeline, state } => {
                    let Some(lane) = lanes.get_mut(lifeline.0) else {
                        continue;
                    };
                    let index = *levels[lifeline.0].entry(state).or_insert_with(|| {
                        let level = lane.levels.len();
                        let label = measure(
                            event_id,
                            state,
                            Some(&event.origin),
                            Theme::EDGE_SIZE,
                            false,
                            style,
                        );
                        lane.level_height = lane.level_height.max(label.size.height + 6.0);
                        lane.levels.push((event_id, label));
                        level
                    });
                    (
                        Mark::Change {
                            lane: lifeline.0,
                            level: index,
                        },
                        (lane.kind == LifelineKind::Concise).then(|| {
                            measure(
                                event_id,
                                state,
                                Some(&event.origin),
                                Theme::EDGE_SIZE,
                                false,
                                style,
                            )
                        }),
                    )
                }
                EventKind::Message { from, to, label } => {
                    if from.0 >= lanes.len() || to.0 >= lanes.len() {
                        continue;
                    }
                    (
                        Mark::Message {
                            from: from.0,
                            to: to.0,
                        },
                        label.as_ref().map(|text| {
                            measure(
                                event_id,
                                text,
                                Some(&event.origin),
                                Theme::EDGE_SIZE,
                                false,
                                style,
                            )
                        }),
                    )
                }
            };
            ticks
                .entry(event.time)
                .or_insert_with(|| Tick {
                    id: Id(tick_base + index),
                    time: event.time,
                    label: measure(
                        Id(tick_base + index),
                        &event.time.0.to_string(),
                        None,
                        Theme::EDGE_SIZE,
                        false,
                        Some(&view.styles.timeline),
                    ),
                    events: Vec::new(),
                })
                .events
                .push(TimedEvent {
                    id: event_id,
                    kind,
                    label,
                });
        }
        let timeline = &view.styles.timeline;
        if ticks.is_empty() && !lanes.is_empty() && view.styles.has_frame_or_ruler_style() {
            let time = Time(0);
            let id = Id(tick_base);
            ticks.insert(
                time,
                Tick {
                    id,
                    time,
                    label: measure(id, "0", None, Theme::EDGE_SIZE, false, Some(timeline)),
                    events: Vec::new(),
                },
            );
        }
        let document = &view.styles.uml.document;
        let annotations: Vec<_> = document
            .annotations
            .iter()
            .map(|annotation| {
                AnnotationLabel::measure(annotation, &self.font, &document.sprites, None)
            })
            .collect();
        let mut lane_note_padding = vec![[0.0_f64; 2]; lanes.len()];
        for (&index, &time) in &view.styles.note_times {
            let Some(annotation) = document.annotations.get(index) else {
                continue;
            };
            let [UmlNodeKey::Element(lane)] = annotation.targets.as_slice() else {
                continue;
            };
            let Some(padding) = lane_note_padding.get_mut(*lane) else {
                continue;
            };
            let side = usize::from(annotation.placement == "bottom");
            if lanes[*lane].kind == LifelineKind::Concise {
                padding[side] = padding[side].max(annotations[index].note_height() + 22.0);
            }
            let id = Id(tick_base + view.model.events.len() + index);
            ticks.entry(time).or_insert_with(|| Tick {
                id,
                time,
                label: measure(
                    id,
                    &time.0.to_string(),
                    None,
                    Theme::EDGE_SIZE,
                    false,
                    Some(timeline),
                ),
                events: Vec::new(),
            });
        }
        Measured {
            lanes,
            ticks: ticks.into_values().collect(),
            annotations,
            lane_note_padding,
        }
    }

    fn paint(&self, view: &View, placement: &Placement) -> Scene {
        self.paint_with_measurements(view, &self.measure(view), placement)
    }

    fn paint_with_measurements(
        &self,
        view: &View,
        measured: &Measured,
        placement: &Placement,
    ) -> Scene {
        let mut scene = Scene {
            size: placement.size,
            ..Scene::default()
        };
        let canvas = view
            .styles
            .uml
            .canvas
            .as_ref()
            .map_or(Theme::CANVAS, |color| color.value.into());
        let Some(&start) = placement.ticks.first() else {
            for (lane, &top) in measured.lanes.iter().zip(&placement.lanes) {
                text(&mut scene, lane.id, INSET, top, &lane.title);
            }
            paint_annotations(&mut scene, view, measured, placement);
            Theme::styled_canvas(&mut scene, canvas, &view.styles.uml.canvas_decoration);
            return scene;
        };

        let frame = &view.styles.frame;
        if has_stroke(frame) {
            let left = INSET / 2.0;
            let right = placement.end + left;
            let bottom = placement.axis;
            let mut contour = path(&[(left, bottom), (left, left), (right, left), (right, bottom)]);
            for &top in placement.lanes.iter().skip(1) {
                let y = top - left;
                contour.extend(path(&[(left, y), (right, y)]));
            }
            let (color, width, dash) = outline(Some(frame), Theme::LINE);
            scene.items.push(Item {
                occurrence: None,
                paint: Paint::patterned_path(contour, None, None, color, width, dash)
                    .with_stroke_opacity(frame.stroke_alpha()),
            });
        }
        let split_grid = has_stroke(&view.styles.timeline)
            || view.styles.timegrid.stroke.is_some()
            || view.styles.timegrid.has_transparent_stroke();
        let grid = &view.styles.timegrid;
        let timeline = &view.styles.timeline;
        for (tick, &x) in measured.ticks.iter().zip(&placement.ticks) {
            if split_grid {
                let grid_color = grid
                    .stroke
                    .as_ref()
                    .map_or(Theme::GROUP, |v| v.value.into());
                scene.items.push(Item {
                    occurrence: Some(tick.id),
                    paint: Paint::patterned_path(
                        path(&[(x, INSET), (x, placement.axis)]),
                        None,
                        None,
                        (!grid.has_transparent_stroke()).then_some(grid_color),
                        0.5,
                        Some(DashPattern { ink: 3.0, gap: 5.0 }),
                    )
                    .with_stroke_opacity(grid.stroke_alpha()),
                });
                styled_line(
                    &mut scene,
                    tick.id,
                    &[(x, placement.axis), (x, placement.axis + 5.0)],
                    Theme::LINE,
                    Some(timeline),
                );
            } else {
                line(
                    &mut scene,
                    tick.id,
                    &[(x, INSET), (x, placement.axis + 5.0)],
                    Theme::GROUP,
                );
            }
            text(
                &mut scene,
                tick.id,
                x - tick.label.size.width / 2.0,
                placement.axis + 8.0,
                &tick.label,
            );
        }

        let mut changes = vec![Vec::new(); measured.lanes.len()];
        for (index, tick) in measured.ticks.iter().enumerate() {
            for event in &tick.events {
                if let Mark::Change { lane, level } = event.kind {
                    changes[lane].push((index, level, event));
                }
            }
        }
        let y_at =
            |lane: usize, level: usize| measured.lanes[lane].level_y(placement.lanes[lane], level);
        for (index, lane) in measured.lanes.iter().enumerate() {
            text(
                &mut scene,
                lane.id,
                INSET,
                placement.lanes[index],
                &lane.title,
            );
            if lane.kind == LifelineKind::Robust {
                for (level, (id, label)) in lane.levels.iter().enumerate() {
                    let y = y_at(index, level);
                    text(&mut scene, *id, INSET, y - label.size.height / 2.0, label);
                    line(
                        &mut scene,
                        lane.id,
                        &[(start, y), (placement.end, y)],
                        Theme::GROUP,
                    );
                }
            }
            for (change_index, &(tick, level, event)) in changes[index].iter().enumerate() {
                let x = placement.ticks[tick];
                let end = changes[index]
                    .get(change_index + 1)
                    .map_or(placement.end, |(tick, _, _)| placement.ticks[*tick]);
                let y = y_at(index, level);
                let style = view.event_style(event.id);
                if lane.kind == LifelineKind::Robust {
                    if change_index > 0 {
                        let previous = y_at(index, changes[index][change_index - 1].1);
                        styled_line(
                            &mut scene,
                            event.id,
                            &[(x, previous), (x, y)],
                            Theme::LINE,
                            style,
                        );
                    }
                    styled_line(
                        &mut scene,
                        event.id,
                        &[(x, y), (end, y)],
                        Theme::LINE,
                        style,
                    );
                } else if end > x {
                    let bevel = ((end - x) / 2.0).min(5.0);
                    let half = lane.level_height / 2.0;
                    polygon(
                        &mut scene,
                        event.id,
                        &[
                            (x, y),
                            (x + bevel, y - half),
                            (end - bevel, y - half),
                            (end, y),
                            (end - bevel, y + half),
                            (x + bevel, y + half),
                        ],
                        Theme::GROUP,
                        style,
                    );
                    if let Some(label) = &event.label {
                        text(
                            &mut scene,
                            event.id,
                            x + bevel + 3.0,
                            y - label.size.height / 2.0,
                            label,
                        );
                    }
                }
            }
        }

        for event in measured.ticks.iter().flat_map(|tick| &tick.events) {
            let Some(geometry) = placement.messages.get(&event.id) else {
                continue;
            };
            let Mark::Message { from, to } = event.kind else {
                continue;
            };
            let style = view.event_style(event.id);
            if !style.is_some_and(ElementStyle::has_transparent_stroke) {
                let first = scene.items.len();
                let color = style
                    .and_then(|style| style.stroke.as_ref())
                    .map_or(diagrs_graphics::Color(0, 0, 139), |stroke| {
                        stroke.value.into()
                    });
                let width = style
                    .and_then(|style| style.stroke_width.as_ref())
                    .map_or(1.5, |width| width.value);
                let dash = style.and_then(|style| style.dash.as_ref()?.value);
                let mut shaft = |points: &[(f64, f64)]| {
                    scene.items.push(Item {
                        occurrence: Some(event.id),
                        paint: Paint::patterned_path(
                            path(points),
                            None,
                            None,
                            Some(color),
                            width,
                            dash,
                        ),
                    });
                };
                let Point { x, y: source } = geometry.source;
                let target = geometry.target;
                if from == to {
                    let back = (x - 9.0, source - RAIL);
                    shaft(&[
                        (x, source),
                        (x + 12.0, source - RAIL),
                        back,
                        (target.x, target.y),
                    ]);
                    stroke(
                        &mut scene,
                        event.id,
                        &[
                            (target.x - 7.0, target.y - 2.0),
                            (target.x, target.y),
                            (target.x - 2.0, target.y - 7.0),
                        ],
                        color,
                        width,
                    );
                } else {
                    shaft(&[(x, source), (target.x, target.y)]);
                    let back = target.y - (target.y - source).signum() * 7.0;
                    stroke(
                        &mut scene,
                        event.id,
                        &[
                            (target.x - 4.0, back),
                            (target.x, target.y),
                            (target.x + 4.0, back),
                        ],
                        color,
                        width,
                    );
                }
                if let Some(opacity) = style.and_then(ElementStyle::stroke_alpha) {
                    for item in &mut scene.items[first..] {
                        item.paint.set_stroke_opacity(opacity);
                    }
                }
            }
            if let (Some(origin), Some(label)) = (geometry.label, &event.label) {
                Theme::label_backing(&mut scene, event.id, origin, label, canvas);
                text(&mut scene, event.id, origin.x, origin.y, label);
            }
        }
        styled_line(
            &mut scene,
            measured.ticks[0].id,
            &[(start, placement.axis), (placement.end, placement.axis)],
            Theme::LINE,
            Some(timeline),
        );
        paint_annotations(&mut scene, view, measured, placement);
        Theme::styled_canvas(&mut scene, canvas, &view.styles.uml.canvas_decoration);
        scene
    }
}

fn paint_annotations(scene: &mut Scene, view: &View, measured: &Measured, placement: &Placement) {
    annotate_with_note_anchors(
        scene,
        &view.styles.uml.document.annotations,
        &measured.annotations,
        &[],
        &[],
        |_| None,
        |index, annotation| {
            let time = view.styles.note_times.get(&index)?;
            Some((|| {
                let [UmlNodeKey::Element(lane)] = annotation.targets.as_slice() else {
                    return None;
                };
                let x = *placement.ticks.get(
                    measured
                        .ticks
                        .binary_search_by_key(time, |tick| tick.time)
                        .ok()?,
                )?;
                let top = *placement.lanes.get(*lane)?;
                let lane = measured.lanes.get(*lane)?;
                if lane.kind != LifelineKind::Concise {
                    return None;
                }
                let x = x + measured.annotations.get(index)?.note_size().width / 2.0;
                let y = if annotation.placement == "top" {
                    top
                } else {
                    top + lane.title.size.height + INSET + lane.row_height()
                };
                Some(NoteTarget {
                    occurrence: lane.id,
                    bounds: Rect {
                        origin: Point { x, y },
                        size: Size::default(),
                    },
                })
            })())
        },
    );
}

fn text(scene: &mut Scene, id: Id, x: f64, y: f64, text: &MeasuredText) {
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::Text {
            origin: Point { x, y },
            text: text.clone(),
            fill: Theme::INK,
        },
    });
}

fn line(scene: &mut Scene, id: Id, points: &[(f64, f64)], color: diagrs_graphics::Color) {
    stroke(scene, id, points, color, 1.0);
}

fn stroke(
    scene: &mut Scene,
    id: Id,
    points: &[(f64, f64)],
    color: diagrs_graphics::Color,
    width: f64,
) {
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::styled_path(path(points), None, None, Some(color), width),
    });
}

fn outline(
    style: Option<&ElementStyle>,
    default: Color,
) -> (Option<Color>, f64, Option<DashPattern>) {
    style.map_or((Some(default), 1.0, None), |style| {
        (
            (!style.has_transparent_stroke())
                .then(|| style.stroke.as_ref().map_or(default, |v| v.value.into())),
            style.stroke_width.as_ref().map_or(1.0, |v| v.value),
            style.dash.as_ref().and_then(|v| v.value),
        )
    })
}

fn styled_line(
    scene: &mut Scene,
    id: Id,
    points: &[(f64, f64)],
    color: Color,
    style: Option<&ElementStyle>,
) {
    let (color, width, dash) = outline(style, color);
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::patterned_path(path(points), None, None, color, width, dash)
            .with_stroke_opacity(style.and_then(ElementStyle::stroke_alpha)),
    });
}

fn polygon(
    scene: &mut Scene,
    id: Id,
    points: &[(f64, f64)],
    fill: Color,
    style: Option<&ElementStyle>,
) {
    let mut commands = path(points);
    commands.push(Path::Close);
    let (stroke, width, dash) = outline(style, Theme::LINE);
    let mut color = Some(fill);
    if let Some(style) = style {
        if style.transparent_fill.as_ref().is_some_and(|v| v.value) {
            color = None;
        } else if let Some(fill) = &style.fill {
            color = Some(fill.value.into());
        }
    }
    scene.items.push(Item {
        occurrence: Some(id),
        paint: Paint::patterned_path(
            commands,
            color,
            style.and_then(|v| v.fill_end),
            stroke,
            width,
            dash,
        )
        .with_stroke_opacity(style.and_then(ElementStyle::stroke_alpha))
        .with_fill_opacity(style.and_then(|v| v.fill_opacity.as_ref()).map(|v| v.value)),
    });
}

fn path(points: &[(f64, f64)]) -> Vec<Path> {
    points
        .iter()
        .enumerate()
        .map(|(index, &(x, y))| {
            if index == 0 {
                Path::Move(Point { x, y })
            } else {
                Path::Line(Point { x, y })
            }
        })
        .collect()
}
