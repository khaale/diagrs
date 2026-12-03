use std::borrow::Cow;

use diagrs_core::{Block, DashPattern, ElementStyle, Origin};
use diagrs_graphics::{
    Color, Font, Item, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, LightTheme,
    MeasuredText, OccurrenceId, Paint, PathCommand, Point, Presenter, Rect, Scene, Size,
};

use super::{fill_color, styled_path, text_color, text_item, OutlineElement, OutlineOccurrence};
use crate::{Data, Presentation, RowInk, StructuredData, ValueId, ValueKind};

const MARGIN: f64 = 10.0;
const COLUMN_GAP: f64 = 40.0;
const TABLE_GAP: f64 = 14.0;
const PAD: f64 = 5.0;
const FONT_SIZE: f64 = 14.0;
const INK: Color = Color(0, 0, 0);
const BACKGROUND: Color = Color(241, 241, 241);

pub struct TablePresenter {
    font: Font,
}

impl TablePresenter {
    pub fn new(font: Font) -> Self {
        Self { font }
    }
}

#[derive(Default)]
pub struct Tables {
    style: Presentation,
    tables: Vec<Table>,
    occurrences: Vec<OutlineOccurrence>,
}

impl Tables {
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

/// The row in the parent table that refers to a child collection.
#[derive(Clone, Copy)]
pub struct ParentRow {
    pub table: usize,
    pub row: usize,
}

struct Table {
    occurrence: OccurrenceId,
    parent: Option<ParentRow>,
    rows: Vec<Row>,
}

struct Row {
    occurrence: OccurrenceId,
    value_id: ValueId,
    key: Option<(String, OccurrenceId)>,
    value: Cell,
}

enum Cell {
    Text(String),
    Boolean(bool),
    Null,
    Child,
}

fn table_view(data: &Data) -> Tables {
    let mut view = Tables::default();
    // Breadth-first traversal preserves source row order within each rank.
    let mut pending = vec![(data.root, None)];
    let mut table_index = 0;
    while let Some(&(id, parent)) = pending.get(table_index) {
        let Some(value) = data.values.get(id.0) else {
            break;
        };
        let occurrence = view.item(OutlineElement::DataValue(id), &value.origin);
        let mut table = Table {
            occurrence,
            parent,
            rows: Vec::new(),
        };
        let mut push = |view: &mut Tables, child: ValueId, key: Option<(String, OccurrenceId)>| {
            let value = &data.values[child.0];
            let occurrence = view.item(OutlineElement::DataValue(child), &value.origin);
            let value = match &value.kind {
                ValueKind::Object(_) | ValueKind::Array(_) => {
                    pending.push((
                        child,
                        Some(ParentRow {
                            table: table_index,
                            row: table.rows.len(),
                        }),
                    ));
                    Cell::Child
                }
                ValueKind::String(text) | ValueKind::Number(text) => Cell::Text(text.clone()),
                ValueKind::Boolean(flag) => Cell::Boolean(*flag),
                ValueKind::Null => Cell::Null,
            };
            table.rows.push(Row {
                occurrence,
                value_id: child,
                key,
                value,
            });
        };
        match &value.kind {
            ValueKind::Object(members) => {
                for (index, member) in members.iter().enumerate().filter(|(_, m)| m.value.0 < id.0)
                {
                    let key = view.item(
                        OutlineElement::ObjectKey { object: id, index },
                        &member.key_origin,
                    );
                    push(&mut view, member.value, Some((member.key.clone(), key)));
                }
            }
            ValueKind::Array(items) => {
                for &child in items.iter().filter(|item| item.0 < id.0) {
                    push(&mut view, child, None);
                }
            }
            _ => push(&mut view, id, None),
        }
        view.tables.push(table);
        table_index += 1;
    }
    view
}

pub struct MeasuredTables {
    pub tables: Vec<MeasuredTable>,
}

pub struct MeasuredTable {
    pub parent: Option<ParentRow>,
    pub rows: Vec<MeasuredRow>,
    pub key_width: f64,
    pub size: Size,
}

pub struct MeasuredRow {
    key: Option<MeasuredText>,
    value: Option<MeasuredText>,
    checkbox: Option<bool>,
    pub height: f64,
}

pub struct PlacedTables {
    pub tables: Vec<PlacedTable>,
    pub size: Size,
}

pub struct PlacedTable {
    pub bounds: Rect,
    pub row_tops: Vec<f64>,
    pub connector: Option<Connector>,
}

pub struct Connector {
    pub start: Point,
    pub exit: Point,
    pub end: Point,
}

pub struct TableLayout;

impl LayoutEngine<MeasuredTables, PlacedTables> for TableLayout {
    fn place(
        &self,
        measured: &MeasuredTables,
        _options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedTables>, LayoutIssue> {
        if measured.tables.is_empty() {
            return Err(LayoutIssue::new("Structured data requires a root value"));
        }
        let mut widths: Vec<f64> = Vec::new();
        let mut depths = Vec::with_capacity(measured.tables.len());
        for table in &measured.tables {
            let depth = table.parent.map_or(0, |p| depths[p.table] + 1);
            if depth == widths.len() {
                widths.push(0.0);
            }
            widths[depth] = widths[depth].max(table.size.width);
            depths.push(depth);
        }
        let mut origins = Vec::with_capacity(widths.len());
        let mut x = MARGIN;
        for &width in &widths {
            origins.push(x);
            x += width + COLUMN_GAP;
        }
        let mut tables: Vec<PlacedTable> = Vec::with_capacity(measured.tables.len());
        let mut bottoms = vec![None; widths.len()];
        let mut top: f64 = MARGIN;
        let mut bottom: f64 = MARGIN;
        for (table, depth) in measured.tables.iter().zip(depths) {
            let center = table
                .parent
                .map_or(MARGIN + table.size.height / 2.0, |parent| {
                    tables[parent.table].row_tops[parent.row]
                        + measured.tables[parent.table].rows[parent.row].height / 2.0
                });
            // Align with the parent row, then make room below the previous table.
            let y = center - table.size.height / 2.0;
            let y = bottoms[depth].map_or(y, |prev: f64| y.max(prev + TABLE_GAP));
            let bounds = Rect {
                origin: Point {
                    x: origins[depth],
                    y,
                },
                size: table.size,
            };
            let mut row_y = y;
            let row_tops = table
                .rows
                .iter()
                .map(|row| {
                    let top = row_y;
                    row_y += row.height;
                    top
                })
                .collect();
            let connector = table.parent.map(|parent| {
                let parent_placement = &tables[parent.table];
                let right = parent_placement.bounds.origin.x + parent_placement.bounds.size.width;
                Connector {
                    start: Point {
                        x: right - 9.0,
                        y: center,
                    },
                    exit: Point {
                        x: bounds.origin.x - COLUMN_GAP,
                        y: center,
                    },
                    end: Point {
                        x: bounds.origin.x,
                        y: y + table.size.height / 2.0,
                    },
                }
            });
            tables.push(PlacedTable {
                bounds,
                row_tops,
                connector,
            });
            bottoms[depth] = Some(y + table.size.height);
            top = top.min(y);
            bottom = bottom.max(y + table.size.height);
        }
        let mut placement = PlacedTables {
            tables,
            size: Size {
                width: x - COLUMN_GAP + MARGIN,
                height: bottom - top + MARGIN * 2.0,
            },
        };
        for table in &mut placement.tables {
            table.bounds.origin.y += MARGIN - top;
            for y in &mut table.row_tops {
                *y += MARGIN - top;
            }
            if let Some(connector) = &mut table.connector {
                connector.start.y += MARGIN - top;
                connector.exit.y += MARGIN - top;
                connector.end.y += MARGIN - top;
            }
        }
        Ok(LayoutOutput {
            placement,
            warnings: Vec::new(),
        })
    }
}

impl Presenter for TablePresenter {
    type Family = StructuredData;
    type View = Tables;
    type Measured = MeasuredTables;
    type Placement = PlacedTables;

    fn view(&self, model: &Data) -> Tables {
        table_view(model)
    }

    fn view_with_source(&self, model: &Data, block: &Block) -> Tables {
        let mut view = self.view(model);
        view.style = block
            .presentation::<Presentation>()
            .cloned()
            .unwrap_or_default();
        view
    }

    fn measure(&self, view: &Tables) -> MeasuredTables {
        let style = &view.style;
        let tables = view
            .tables
            .iter()
            .map(|table| {
                let mut key_width: f64 = 0.0;
                let mut value_width: f64 = 0.0;
                let mut height = 0.0;
                let rows = table
                    .rows
                    .iter()
                    .map(|row| {
                        let highlight = style.row_highlights.get(&row.value_id);
                        let header = with_ink(&style.header, highlight.map(|row| &row.key_ink));
                        let node = with_ink(&style.node, highlight.map(|row| &row.value_ink));
                        let key = row
                            .key
                            .as_ref()
                            .map(|(key, _)| self.text(key, &header, true, 1.0));
                        let null_marker = matches!(row.value, Cell::Null) && !style.yaml_scalars;
                        let (text, checkbox) = match &row.value {
                            Cell::Text(text) => (Some(text.as_str()), None),
                            Cell::Boolean(flag) => (
                                Some(if *flag { "true" } else { "false" }),
                                (!style.yaml_scalars).then_some(*flag),
                            ),
                            Cell::Null => {
                                (Some(if style.yaml_scalars { "null" } else { "NUL" }), None)
                            }
                            Cell::Child => (None, None),
                        };
                        let value = text.map(|text| {
                            let mut label =
                                self.text(text, &node, false, if null_marker { 0.6 } else { 1.0 });
                            if null_marker {
                                // The bundled font lacks the control-picture glyph.
                                // Paint its readable abbreviation at symbol size.
                                label.lines[0].text = "␀".to_owned();
                            }
                            label
                        });
                        if let Some(key) = &key {
                            key_width = key_width.max(key.size.width + PAD * 2.0);
                        }
                        value_width = value_width.max(
                            value.as_ref().map_or(16.0, |value| value.size.width)
                                + PAD * 2.0
                                + checkbox.map_or(0.0, |_| 15.0),
                        );
                        let height_of = |text: &MeasuredText| text.size.height;
                        let row_height = key
                            .as_ref()
                            .map_or(0.0, height_of)
                            .max(value.as_ref().map_or(0.0, height_of))
                            .max(FONT_SIZE)
                            + PAD;
                        height += row_height;
                        MeasuredRow {
                            key,
                            value,
                            checkbox,
                            height: row_height,
                        }
                    })
                    .collect();
                MeasuredTable {
                    parent: table.parent,
                    rows,
                    key_width,
                    size: Size {
                        width: (key_width + value_width).max(30.0),
                        height: height.max(15.0),
                    },
                }
            })
            .collect();
        MeasuredTables { tables }
    }

    fn paint(&self, view: &Tables, placement: &PlacedTables) -> Scene {
        self.paint_with_measurements(view, &self.measure(view), placement)
    }

    fn paint_with_measurements(
        &self,
        view: &Tables,
        measured: &MeasuredTables,
        placement: &PlacedTables,
    ) -> Scene {
        let mut scene = Scene {
            size: placement.size,
            ..Scene::default()
        };
        let style = &view.style;
        for ((table, measured), placed) in view
            .tables
            .iter()
            .zip(&measured.tables)
            .zip(&placement.tables)
        {
            let bounds = placed.bounds;
            let radius = style.node.corner_radius.as_ref().map_or(5.0, |v| v.value);
            let Paint::Path { commands, .. } = Paint::frame(bounds, radius, None, INK) else {
                unreachable!("table frame path");
            };
            scene.items.push(Item {
                occurrence: Some(table.occurrence),
                paint: styled_path(
                    commands,
                    fill_color(Some(&style.node), BACKGROUND),
                    INK,
                    Some(&style.node),
                ),
            });
            let left = bounds.origin.x;
            let right = left + bounds.size.width;
            let divider_x = left + measured.key_width;
            let line = |from, to| vec![PathCommand::Move(from), PathCommand::Line(to)];
            let mut separators = Vec::new();
            if measured.key_width > 0.0 {
                let inset = radius.min(bounds.size.height / 2.0).min(1.0);
                separators.extend(line(
                    Point {
                        x: divider_x,
                        y: bounds.origin.y + inset,
                    },
                    Point {
                        x: divider_x,
                        y: bounds.origin.y + bounds.size.height - inset,
                    },
                ));
            }
            for (index, ((row, row_measure), &y)) in table
                .rows
                .iter()
                .zip(&measured.rows)
                .zip(&placed.row_tops)
                .enumerate()
            {
                if index > 0 {
                    separators.extend(line(Point { x: left, y }, Point { x: right, y }));
                }
                let row_bounds = Rect {
                    origin: Point { x: left, y },
                    size: Size {
                        width: bounds.size.width,
                        height: row_measure.height,
                    },
                };
                let highlight = style.row_highlights.get(&row.value_id);
                if let Some(highlight) = highlight {
                    let mut inset = row_bounds;
                    inset.origin.x += 1.0;
                    inset.size.width -= 2.0;
                    let color = Color::from(highlight.fill.value);
                    scene.items.push(Item {
                        occurrence: Some(row.occurrence),
                        paint: Paint::frame(inset, 2.0, Some(color), color)
                            .with_transparent_stroke(true)
                            .with_fill_opacity(
                                highlight.fill_opacity.as_ref().map(|alpha| alpha.value),
                            ),
                    });
                }
                if let (Some((_, id)), Some(key)) = (&row.key, &row_measure.key) {
                    let header = with_ink(&style.header, highlight.map(|row| &row.key_ink));
                    scene.items.push(cell_text(
                        *id,
                        row_bounds,
                        left + PAD,
                        measured.key_width - PAD * 2.0,
                        key,
                        &header,
                    ));
                }
                if let Some(value) = &row_measure.value {
                    let node = with_ink(&style.node, highlight.map(|row| &row.value_ink));
                    let checkbox_space = row_measure.checkbox.map_or(0.0, |_| 15.0);
                    let x = divider_x + PAD;
                    let width = right - x - PAD - checkbox_space;
                    let offset = node
                        .horizontal_alignment
                        .as_ref()
                        .map_or(0.0, |align| align.value.offset(width, value.size.width));
                    if let Some(checked) = row_measure.checkbox {
                        checkbox(
                            &mut scene,
                            row.occurrence,
                            Point {
                                x: x + offset,
                                y: y + row_measure.height / 2.0,
                            },
                            checked,
                            &node,
                        );
                    }
                    scene.items.push(cell_text(
                        row.occurrence,
                        row_bounds,
                        x + checkbox_space,
                        width,
                        value,
                        &node,
                    ));
                }
            }
            if !separators.is_empty() {
                scene.items.push(Item {
                    occurrence: Some(table.occurrence),
                    paint: styled_path(separators, None, INK, Some(&style.separator)),
                });
            }
        }
        for (table, placed) in view.tables.iter().zip(&placement.tables) {
            if let (Some(parent), Some(connector)) = (table.parent, &placed.connector) {
                let occurrence = view.tables[parent.table].rows[parent.row].occurrence;
                paint_connector(&mut scene, connector, occurrence, &style.arrow);
            }
        }
        let color = style
            .canvas
            .as_ref()
            .map_or(Color::WHITE, |color| color.value.into());
        LightTheme::styled_canvas(&mut scene, color, &style.canvas_decoration);
        scene
    }
}

impl TablePresenter {
    fn text(&self, text: &str, style: &ElementStyle, bold: bool, scale: f64) -> MeasuredText {
        let text = if text
            .chars()
            .any(|ch| ch != '\n' && ch.is_control() || matches!(ch, '\u{fffe}' | '\u{ffff}'))
        {
            Cow::Owned(
                text.replace("\r\n", "\n")
                    .replace('\r', "\n")
                    .replace('\t', "    ")
                    .chars()
                    .map(|ch| match ch {
                        '\n' => ch,
                        '\0'..='\u{001f}' => char::from_u32(u32::from(ch) + 0x2400).unwrap(),
                        c if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') => '\u{fffd}',
                        c => c,
                    })
                    .collect::<String>(),
            )
        } else {
            Cow::Borrowed(text)
        };
        let name = style.font_name.as_ref().map(|value| value.value.as_str());
        let size = style
            .font_size
            .as_ref()
            .map_or(FONT_SIZE, |value| value.value)
            * scale;
        let width = style
            .wrap_width
            .as_ref()
            .map_or(f64::INFINITY, |value| value.value);
        let (bold, italic) = style
            .font_emphasis
            .as_ref()
            .map_or((bold, false), |value| value.value);
        let mut measured = self
            .font
            .for_run(name, &text)
            .measure_styled(&text, size, width, bold, italic);
        if let Some(alignment) = &style.horizontal_alignment {
            measured.align_lines(alignment.value);
        }
        measured.with_foreground_opacity(style.text_alpha())
    }
}

fn with_ink<'a>(style: &'a ElementStyle, ink: Option<&RowInk>) -> Cow<'a, ElementStyle> {
    let Some(ink) = ink.filter(|ink| ink.color.is_some() || ink.opacity.is_some()) else {
        return Cow::Borrowed(style);
    };
    let mut style = style.clone();
    style.text = ink.color.clone();
    style.text_opacity = ink.opacity.clone();
    Cow::Owned(style)
}

fn cell_text(
    id: OccurrenceId,
    bounds: Rect,
    left: f64,
    width: f64,
    label: &MeasuredText,
    style: &ElementStyle,
) -> Item {
    let offset = style
        .horizontal_alignment
        .as_ref()
        .map_or(0.0, |align| align.value.offset(width, label.size.width));
    text_item(
        id,
        bounds,
        left + offset,
        label,
        text_color(Some(style), INK),
    )
}

fn checkbox(
    scene: &mut Scene,
    occurrence: OccurrenceId,
    center: Point,
    checked: bool,
    style: &ElementStyle,
) {
    let p = |x, y| center.offset(Point { x, y });
    let mut commands = vec![
        PathCommand::Move(p(0.0, -4.5)),
        PathCommand::Line(p(9.0, -4.5)),
        PathCommand::Line(p(9.0, 4.5)),
        PathCommand::Line(p(0.0, 4.5)),
        PathCommand::Close,
    ];
    if checked {
        commands.extend([
            PathCommand::Move(p(1.8, 0.0)),
            PathCommand::Line(p(3.9, 2.2)),
            PathCommand::Line(p(7.5, -2.4)),
        ]);
    }
    scene.items.push(Item {
        occurrence: Some(occurrence),
        paint: Paint::styled_path(
            commands,
            None,
            None,
            Some(text_color(Some(style), INK)),
            1.0,
        )
        .with_stroke_opacity(style.text_alpha()),
    });
}

fn paint_connector(
    scene: &mut Scene,
    connector: &Connector,
    occurrence: OccurrenceId,
    style: &ElementStyle,
) {
    if style.has_transparent_stroke() {
        return;
    }
    let Connector { start, exit, end } = *connector;
    let mid = (exit.x + end.x) / 2.0;
    let tip = end.offset(Point { x: -7.0, y: 0.0 });
    let route = vec![
        PathCommand::Move(start),
        PathCommand::Line(exit),
        PathCommand::Cubic(Point { x: mid, y: exit.y }, Point { x: mid, y: end.y }, tip),
    ];
    let color = style.stroke.as_ref().map_or(INK, |v| v.value.into());
    let width = style.stroke_width.as_ref().map_or(1.0, |v| v.value);
    let alpha = style.stroke_alpha();
    let dash = style
        .dash
        .as_ref()
        .map_or(Some(DashPattern { ink: 3.0, gap: 3.0 }), |v| v.value);
    let paint = Paint::patterned_path(route, None, None, Some(color), width, dash)
        .with_stroke_opacity(alpha);
    scene.items.push(Item {
        occurrence: Some(occurrence),
        paint,
    });

    let arrow = Paint::styled_path(
        vec![
            PathCommand::Move(end),
            PathCommand::Line(tip.offset(Point { x: 0.0, y: -3.0 })),
            PathCommand::Line(tip.offset(Point { x: 0.0, y: 3.0 })),
            PathCommand::Close,
        ],
        Some(color),
        None,
        None,
        1.0,
    )
    .with_fill_opacity(alpha);
    let Paint::Path { commands, .. } = Paint::frame(
        Rect {
            origin: start.offset(Point { x: -2.5, y: -2.5 }),
            size: Size {
                width: 5.0,
                height: 5.0,
            },
        },
        2.5,
        None,
        color,
    ) else {
        unreachable!("connector dot path");
    };
    let dot = Paint::styled_path(commands, Some(color), None, None, 1.0)
        .with_fill_opacity(style.stroke_alpha());
    scene.items.extend([arrow, dot].map(|paint| Item {
        occurrence: Some(occurrence),
        paint,
    }));
}
