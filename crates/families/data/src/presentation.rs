//! Measured outline views for file trees and structured data.

use std::collections::BTreeMap;

use diagrs_core::{Family, Origin};
use diagrs_graphics::{
    Color, Font, Item, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, MeasuredText,
    OccurrenceId, Paint, PathCommand, Point, Presenter, Rect, Scene, Size,
};

use crate::{Data, EntryId, EntryKind, FileTree, Files, StructuredData, ValueId, ValueKind};

const MARGIN: f64 = 12.0;
const INDENT: f64 = 22.0;
const PAD: f64 = 8.0;
const INK: Color = Color(34, 49, 65);
const BORDER: Color = Color(173, 186, 200);

pub struct OutlinePresenter<F: Family> {
    font: Font,
    build: fn(&F::Model) -> Outline,
}

impl OutlinePresenter<Files> {
    pub fn files(font: Font) -> Self {
        Self {
            font,
            build: file_outline,
        }
    }
}

impl OutlinePresenter<StructuredData> {
    pub fn structured_data(font: Font) -> Self {
        Self {
            font,
            build: data_outline,
        }
    }
}

#[derive(Default)]
pub struct Outline {
    rows: Vec<Row>,
    occurrences: Vec<OutlineOccurrence>,
}

/// Semantic target of an outline occurrence within its block.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutlineElement {
    FileEntry(EntryId),
    DataValue(ValueId),
    ObjectKey { object: ValueId, index: usize },
    ArrayIndex { array: ValueId, index: usize },
}

pub struct OutlineOccurrence {
    pub element: OutlineElement,
    pub origin: Origin,
}

impl Outline {
    pub fn occurrence(&self, id: OccurrenceId) -> Option<&OutlineOccurrence> {
        self.occurrences.get(id.0)
    }

    fn item(&mut self, element: OutlineElement, origin: &Origin) -> OccurrenceId {
        let id = OccurrenceId(self.occurrences.len());
        self.occurrences.push(OutlineOccurrence {
            element,
            origin: origin.clone(),
        });
        id
    }
}

struct Row {
    parent: Option<usize>,
    depth: usize,
    label: Option<(String, OccurrenceId)>,
    value: String,
    occurrence: OccurrenceId,
    kind: RowKind,
}

#[derive(Clone, Copy)]
enum RowKind {
    Directory,
    File,
    Container,
    String,
    Number,
    Literal,
}

fn file_outline(model: &FileTree) -> Outline {
    let mut outline = Outline::default();
    let mut children = vec![Vec::new(); model.entries.len()];
    let mut roots = Vec::new();
    for (index, entry) in model.entries.iter().enumerate() {
        match entry.parent {
            Some(parent) if parent.0 < index => children[parent.0].push(index),
            _ => roots.push(index),
        }
    }

    let mut stack: Vec<_> = roots.into_iter().rev().map(|id| (id, None, 0)).collect();
    while let Some((id, parent, depth)) = stack.pop() {
        let entry = &model.entries[id];
        let row = outline.rows.len();
        let occurrence = outline.item(OutlineElement::FileEntry(EntryId(id)), &entry.origin);
        outline.rows.push(Row {
            parent,
            depth,
            label: None,
            value: display_key(&entry.name),
            occurrence,
            kind: match entry.kind {
                EntryKind::Directory => RowKind::Directory,
                EntryKind::File => RowKind::File,
            },
        });
        stack.extend(
            children[id]
                .iter()
                .rev()
                .map(|&child| (child, Some(row), depth + 1)),
        );
    }
    outline
}

struct DataLabel<'a> {
    text: String,
    element: OutlineElement,
    origin: &'a Origin,
}

type DataRow<'a> = (ValueId, Option<usize>, usize, Option<DataLabel<'a>>);

fn data_outline(model: &Data) -> Outline {
    let mut outline = Outline::default();
    let mut stack: Vec<DataRow<'_>> = vec![(model.root, None, 0, None)];
    while let Some((id, parent, depth, label)) = stack.pop() {
        let Some(value) = model.values.get(id.0) else {
            continue;
        };
        let row = outline.rows.len();
        // Values are stored after their children. Invalid or cyclic references
        // in a caller-supplied model cannot enter the traversal.
        let (text, kind) = match &value.kind {
            ValueKind::Object(members) => {
                stack.extend(
                    members
                        .iter()
                        .enumerate()
                        .rev()
                        .filter(|(_, member)| member.value.0 < id.0)
                        .map(|(index, member)| {
                            (
                                member.value,
                                Some(row),
                                depth + 1,
                                Some(DataLabel {
                                    text: display_key(&member.key),
                                    element: OutlineElement::ObjectKey { object: id, index },
                                    origin: &member.key_origin,
                                }),
                            )
                        }),
                );
                (
                    if members.is_empty() { "{}" } else { "object" }.to_owned(),
                    RowKind::Container,
                )
            }
            ValueKind::Array(items) => {
                stack.extend(
                    items
                        .iter()
                        .enumerate()
                        .rev()
                        .filter(|(_, item)| item.0 < id.0)
                        .map(|(index, &item)| {
                            (
                                item,
                                Some(row),
                                depth + 1,
                                Some(DataLabel {
                                    text: format!("[{index}]"),
                                    element: OutlineElement::ArrayIndex { array: id, index },
                                    origin: &model.values[item.0].origin,
                                }),
                            )
                        }),
                );
                (
                    if items.is_empty() { "[]" } else { "array" }.to_owned(),
                    RowKind::Container,
                )
            }
            ValueKind::String(text) => (quoted(text), RowKind::String),
            ValueKind::Number(token) => (token.clone(), RowKind::Number),
            ValueKind::Boolean(flag) => (flag.to_string(), RowKind::Literal),
            ValueKind::Null => ("null".to_owned(), RowKind::Literal),
        };
        let label = label.map(|label| (label.text, outline.item(label.element, label.origin)));
        let occurrence = outline.item(OutlineElement::DataValue(id), &value.origin);
        outline.rows.push(Row {
            parent,
            depth,
            label,
            value: text,
            occurrence,
            kind,
        });
    }
    outline
}

fn quoted(text: &str) -> String {
    serde_json::to_string(text)
        .expect("string serializes to JSON")
        .replace('\u{fffe}', "\\ufffe")
        .replace('\u{ffff}', "\\uffff")
}

fn display_key(key: &str) -> String {
    if key.is_empty()
        || key.trim() != key
        || key
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '\u{fffe}' | '\u{ffff}'))
    {
        quoted(key)
    } else {
        key.to_owned()
    }
}

pub struct MeasuredOutline {
    /// Rows in visible tree order, with an occurrence for each row.
    pub rows: Vec<MeasuredRow>,
}

pub struct MeasuredRow {
    pub occurrence: OccurrenceId,
    pub parent: Option<OccurrenceId>,
    pub depth: usize,
    pub label: Option<MeasuredText>,
    pub value: MeasuredText,
}

pub struct PlacedOutline {
    pub rows: BTreeMap<OccurrenceId, PlacedRow>,
    pub size: Size,
}

pub struct PlacedRow {
    pub bounds: Rect,
    /// Left edge of the value column in scene coordinates.
    pub value_x: f64,
}

pub struct OutlineLayout;

impl LayoutEngine<MeasuredOutline, PlacedOutline> for OutlineLayout {
    fn place(
        &self,
        measured: &MeasuredOutline,
        _options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedOutline>, LayoutIssue> {
        let mut columns = Vec::<f64>::new();
        for row in &measured.rows {
            if columns.len() <= row.depth {
                columns.resize(row.depth + 1, 0.0);
            }
            if let Some(label) = &row.label {
                columns[row.depth] = columns[row.depth].max(label.size.width + PAD * 2.0);
            }
        }
        let mut y = MARGIN;
        let mut right: f64 = 120.0;
        let rows = measured
            .rows
            .iter()
            .map(|row| {
                let x = MARGIN + row.depth as f64 * INDENT;
                let value_x = x + PAD + columns[row.depth];
                let height = row
                    .value
                    .size
                    .height
                    .max(row.label.as_ref().map_or(0.0, |label| label.size.height))
                    + PAD;
                let width = value_x - x + row.value.size.width + PAD + INDENT;
                right = right.max(x + width);
                let bounds = Rect {
                    origin: Point { x, y },
                    size: Size { width, height },
                };
                y += height + 4.0;
                (row.occurrence, PlacedRow { bounds, value_x })
            })
            .collect();
        Ok(LayoutOutput {
            placement: PlacedOutline {
                rows,
                size: Size {
                    width: right + MARGIN,
                    height: y + MARGIN,
                },
            },
            warnings: Vec::new(),
        })
    }
}

impl<F: Family> Presenter for OutlinePresenter<F> {
    type Family = F;
    type View = Outline;
    type Measured = MeasuredOutline;
    type Placement = PlacedOutline;

    fn view(&self, model: &F::Model) -> Outline {
        (self.build)(model)
    }

    fn measure(&self, view: &Outline) -> MeasuredOutline {
        MeasuredOutline {
            rows: view
                .rows
                .iter()
                .map(|row| MeasuredRow {
                    occurrence: row.occurrence,
                    parent: row.parent.map(|parent| view.rows[parent].occurrence),
                    depth: row.depth,
                    label: row
                        .label
                        .as_ref()
                        .map(|(text, _)| self.font.measure(text, 13.0, 320.0)),
                    value: self.font.measure_styled(
                        &row.value,
                        13.0,
                        420.0,
                        matches!(row.kind, RowKind::Directory | RowKind::Container),
                        false,
                    ),
                })
                .collect(),
        }
    }

    fn paint(&self, view: &Outline, placement: &PlacedOutline) -> Scene {
        self.paint_with_measurements(view, &self.measure(view), placement)
    }

    fn paint_with_measurements(
        &self,
        view: &Outline,
        measured: &MeasuredOutline,
        placement: &PlacedOutline,
    ) -> Scene {
        let mut scene = Scene {
            size: placement.size,
            ..Scene::default()
        };
        for row in &measured.rows {
            if let (Some(placed), Some(parent)) = (
                placement.rows.get(&row.occurrence),
                row.parent.and_then(|parent| placement.rows.get(&parent)),
            ) {
                let parent = &parent.bounds;
                let x = parent.origin.x + PAD;
                let y = placed.bounds.origin.y + placed.bounds.size.height / 2.0;
                scene.items.push(Item {
                    occurrence: Some(row.occurrence),
                    paint: Paint::Path {
                        commands: vec![
                            PathCommand::Move(Point {
                                x,
                                y: parent.origin.y + parent.size.height,
                            }),
                            PathCommand::Line(Point { x, y }),
                            PathCommand::Line(Point {
                                x: placed.bounds.origin.x,
                                y,
                            }),
                        ],
                        fill: None,
                        stroke: Some(BORDER),
                    },
                });
            }
        }
        for (row, measured) in view.rows.iter().zip(&measured.rows) {
            let Some(placed) = placement.rows.get(&row.occurrence) else {
                continue;
            };
            let bounds = placed.bounds;
            let fill = match row.kind {
                RowKind::Directory | RowKind::Container => Color(231, 240, 249),
                _ => Color(248, 250, 253),
            };
            scene.items.push(Item {
                occurrence: Some(row.occurrence),
                paint: Paint::frame(bounds, 4.0, Some(fill), BORDER),
            });
            if let (Some((_, id)), Some(label)) = (&row.label, &measured.label) {
                scene
                    .items
                    .push(text_item(*id, bounds, bounds.origin.x + PAD, label, INK));
            }
            let mut x = placed.value_x;
            if matches!(row.kind, RowKind::Directory | RowKind::File) {
                scene.items.push(file_icon(
                    row,
                    x,
                    bounds.origin.y + bounds.size.height / 2.0 - 6.0,
                ));
                x += INDENT;
            }
            let color = match row.kind {
                RowKind::String => Color(26, 100, 79),
                RowKind::Number => Color(35, 83, 163),
                RowKind::Literal => Color(110, 63, 135),
                _ => INK,
            };
            scene
                .items
                .push(text_item(row.occurrence, bounds, x, &measured.value, color));
        }
        scene
    }
}

fn text_item(id: OccurrenceId, bounds: Rect, x: f64, text: &MeasuredText, fill: Color) -> Item {
    Item {
        occurrence: Some(id),
        paint: Paint::Text {
            origin: Point {
                x,
                y: bounds.origin.y + (bounds.size.height - text.size.height) / 2.0,
            },
            text: text.clone(),
            fill,
        },
    }
}

fn file_icon(row: &Row, x: f64, y: f64) -> Item {
    let (outline, fill): (&[(f64, f64)], Color) = match row.kind {
        RowKind::Directory => (
            &[
                (0., 12.),
                (0., 1.),
                (5., 1.),
                (7., 4.),
                (15., 4.),
                (15., 12.),
            ],
            Color(255, 219, 143),
        ),
        _ => (
            &[(2., 13.), (2., 0.), (9., 0.), (13., 4.), (13., 13.)],
            Color::WHITE,
        ),
    };
    let point = |(dx, dy)| Point {
        x: x + dx,
        y: y + dy,
    };
    let mut commands = vec![PathCommand::Move(point(outline[0]))];
    commands.extend(outline[1..].iter().map(|&p| PathCommand::Line(point(p))));
    commands.push(PathCommand::Close);
    Item {
        occurrence: Some(row.occurrence),
        paint: Paint::Path {
            commands,
            fill: Some(fill),
            stroke: Some(INK),
        },
    }
}
