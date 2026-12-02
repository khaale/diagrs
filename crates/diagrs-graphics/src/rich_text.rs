use diagrs_core::{
    rich_text::{
        Baseline, Decoration, IconTint, ImageAlignment, ImagePlacement, ImageSnapshot, Inline,
        Inlines, Located, RichBlock, RichDocument, RuleKind, TableBorder, TableRow, TextAlign,
        TextAsset, TextOrigin, TextStyle,
    },
    Sprite, SpritePixels,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{Color, Font, MeasuredText, PathCommand, Point, Rect, Size, TextLine};

/// The paintable parts of a measured label, in label-local coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct RichFragment {
    pub bounds: Rect,
    pub origins: Vec<TextOrigin>,
    pub link: Option<(String, Option<String>)>,
    pub foreground: Option<Color>,
    pub foreground_opacity: Option<u8>,
    pub paint: FragmentPaint,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FragmentPaint {
    Text(TextLine),
    Fill(Color),
    Stroke {
        commands: Vec<PathCommand>,
        width: f64,
        dash: Option<diagrs_core::DashPattern>,
    },
    Sprite(SpritePixels),
    Image(ImageSnapshot, IconTint),
}

#[derive(Clone, Debug, Default)]
struct Style {
    size: f64,
    bold: bool,
    italic: bool,
    font: Option<String>,
    foreground: Option<Color>,
    foreground_opacity: Option<u8>,
    background: Option<Color>,
    baseline: Option<Baseline>,
    underline: Option<Decoration>,
    strike: Option<Decoration>,
    wave: Option<Decoration>,
    hyperlink: Option<diagrs_core::rich_text::HyperlinkPaint>,
}

impl Style {
    fn apply(&self, change: &TextStyle, base: &Self) -> Self {
        let mut result = if change.reset {
            base.clone()
        } else {
            self.clone()
        };
        if let Some(size) = change.size.filter(|size| size.is_finite() && *size >= 0.0) {
            result.size = size;
        }
        result.bold = change.bold.unwrap_or(result.bold);
        result.italic = change.italic.unwrap_or(result.italic);
        result.font = change.font.clone().or(result.font);
        if let Some(color) = change.foreground {
            result.foreground = Some(color.into());
            result.foreground_opacity = change.foreground_opacity;
        }
        result.background = change.background.map(Color::from).or(result.background);
        result.baseline = change.baseline.or(result.baseline);
        result.underline = change.underline.or(result.underline);
        result.strike = change.strike.or(result.strike);
        result.wave = change.wave.or(result.wave);
        result.hyperlink = change.hyperlink.or(result.hyperlink);
        result
    }
}

fn run_size(style: &Style) -> (f64, f64) {
    match style.baseline {
        Some(Baseline::Subscript) => (style.size * 0.7, -style.size * 0.2),
        Some(Baseline::Superscript) => (style.size * 0.7, style.size * 0.35),
        _ => (style.size, 0.0),
    }
}

struct Layouter<'a> {
    font: &'a Font,
    sprites: &'a [Sprite],
    base: Style,
    ascent: f64,
    descent: f64,
}

impl Font {
    /// Measure before placement. A different width produces a new set of fragments.
    pub fn measure_rich(
        &self,
        document: &RichDocument,
        size: f64,
        width: f64,
        inherited: &TextStyle,
        sprites: &[Sprite],
    ) -> MeasuredText {
        self.measure_rich_aligned(document, size, width, inherited, sprites, TextAlign::Left)
    }

    /// Align formatted lines as units while preserving their run and link geometry.
    pub fn measure_rich_aligned(
        &self,
        document: &RichDocument,
        size: f64,
        width: f64,
        inherited: &TextStyle,
        sprites: &[Sprite],
        alignment: TextAlign,
    ) -> MeasuredText {
        let root = Style {
            size,
            ..Style::default()
        };
        let base = root.apply(inherited, &root);
        let metrics = self.measure("", base.size, f64::INFINITY);
        let ascent = metrics.lines[0].baseline;
        let layouter = Layouter {
            font: self,
            sprites,
            base,
            ascent,
            descent: metrics.size.height - ascent,
        };
        let mut result = empty();
        if alignment == TextAlign::Left {
            for block in &document.blocks {
                append(
                    &mut result,
                    layouter.block(block, width.max(1.0), alignment),
                    0.0,
                );
            }
        } else {
            let blocks: Vec<_> = document
                .blocks
                .iter()
                .map(|block| layouter.block(block, width.max(1.0), alignment))
                .collect();
            let total_width = blocks
                .iter()
                .map(|block| block.size.width)
                .fold(0.0, f64::max);
            for block in blocks {
                let inset = alignment_offset(alignment, total_width - block.size.width);
                append(&mut result, block, inset);
            }
            result.size.width = total_width;
        }
        result
    }
}

impl Layouter<'_> {
    fn block(&self, block: &Located<RichBlock>, width: f64, alignment: TextAlign) -> MeasuredText {
        let mut result = empty();
        match &block.value {
            RichBlock::Paragraph(content) => {
                self.aligned_lines(content, &self.base, width, alignment)
            }
            RichBlock::Heading { level, content } => {
                let scale = [1.50, 1.15, 1.04, 1.00][usize::from(level.saturating_sub(1)).min(3)];
                let style = Style {
                    size: self.base.size * scale,
                    bold: true,
                    ..self.base.clone()
                };
                self.aligned_lines(content, &style, width, alignment)
            }
            RichBlock::List(items) => {
                for item in items {
                    let prefix = item
                        .number
                        .map_or_else(|| "•  ".to_owned(), |n| format!("{n}.  "));
                    let text = with_prefix(prefix, &item.content);
                    let inset = item.depth as f64 * self.base.size;
                    append(
                        &mut result,
                        self.line_block(&text, &self.base, (width - inset).max(1.0)),
                        inset,
                    );
                }
                result
            }
            RichBlock::Tree(items) => {
                for item in items {
                    let text = with_prefix("└─  ".to_owned(), &item.content);
                    let inset = item.depth as f64 * self.base.size;
                    append(
                        &mut result,
                        self.line_block(&text, &self.base, (width - inset).max(1.0)),
                        inset,
                    );
                }
                result
            }
            RichBlock::Code(lines) => {
                let style = Style {
                    font: Some("monospaced".to_owned()),
                    ..self.base.clone()
                };
                for line in lines {
                    let nodes = vec![Located {
                        value: Inline::Text(line.value.clone()),
                        origins: line.origins.clone(),
                    }];
                    append(&mut result, self.line_block(&nodes, &style, width), 0.0);
                }
                result
            }
            RichBlock::Rule { kind, title } => {
                let titled = !title.is_empty();
                let margin = if titled { 24.0 } else { 0.0 };
                let mut label = self.line_block(title, &self.base, (width - margin).max(1.0));
                let preferred = (self.base.size * 5.0).min(width);
                let end = preferred.max(label.size.width + margin);
                let middle = label.size.height / 2.0;
                let mut path = Vec::new();
                if titled {
                    let start = (end - label.size.width) / 2.0;
                    let right = start + label.size.width + 3.0;
                    rule_segment(&mut path, *kind, 0.0, start - 3.0, middle);
                    rule_segment(&mut path, *kind, right, end, middle);
                    move_label(&mut label, Point { x: start, y: 0.0 });
                } else {
                    rule_segment(&mut path, *kind, 0.0, end, middle);
                }
                label.size.width = end;
                label.rich.push(fragment(
                    Rect {
                        origin: Point::default(),
                        size: label.size,
                    },
                    block.origins.clone(),
                    FragmentPaint::Stroke {
                        commands: path,
                        dash: None,
                        width: if *kind == RuleKind::Heavy { 0.5 } else { 1.0 },
                    },
                ));
                label
            }
            RichBlock::Table(rows) => self.table(rows, width),
        }
    }

    fn table(&self, rows: &[TableRow], width: f64) -> MeasuredText {
        const PAD: f64 = 5.0;
        let mut result = empty();
        let columns = rows
            .iter()
            .map(|row| row.cells.len())
            .max()
            .unwrap_or_default();
        if columns == 0 {
            return result;
        }
        let mut natural = vec![2.0 * PAD; columns];
        let mut minimum = natural.clone();
        let mut measured: Vec<_> = rows
            .iter()
            .map(|row| {
                row.cells
                    .iter()
                    .enumerate()
                    .map(|(index, cell)| {
                        let mut style = self.base.apply(&cell.style, &self.base);
                        style.background = None;
                        let label = self.line_block(&cell.content, &style, f64::INFINITY);
                        natural[index] = natural[index].max(label.size.width + 2.0 * PAD);
                        minimum[index] = minimum[index].max(
                            label
                                .rich
                                .iter()
                                .filter_map(|run| match &run.paint {
                                    FragmentPaint::Image(..) | FragmentPaint::Sprite(_) => {
                                        Some(run.bounds.size.width + 2.0 * PAD)
                                    }
                                    _ => None,
                                })
                                .fold(0.0, f64::max),
                        );
                        label
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let natural_width: f64 = natural.iter().sum();
        let minimum_width: f64 = minimum.iter().sum();
        let ratio = if natural_width > width && natural_width > minimum_width {
            ((width - minimum_width) / (natural_width - minimum_width)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let mut widths: Vec<_> = natural
            .iter()
            .zip(minimum)
            .map(|(&max, min)| min + ratio * (max - min))
            .collect();
        if ratio < 1.0 {
            for (labels, row) in measured.iter_mut().zip(rows) {
                for (index, (label, cell)) in labels.iter_mut().zip(&row.cells).enumerate() {
                    let mut style = self.base.apply(&cell.style, &self.base);
                    style.background = None;
                    *label = self.line_block(
                        &cell.content,
                        &style,
                        (widths[index] - 2.0 * PAD).max(1.0),
                    );
                    widths[index] = widths[index].max(label.size.width + 2.0 * PAD);
                }
            }
        }
        for (row, labels) in rows.iter().zip(measured) {
            let y = result.size.height;
            let height = labels
                .iter()
                .map(|label| label.size.height)
                .fold(self.base.size, f64::max)
                + 2.0 * PAD;
            let mut x = 0.0;
            for ((column, cell), mut label) in widths.iter().copied().zip(&row.cells).zip(labels) {
                let bounds = Rect {
                    origin: Point { x, y },
                    size: Size {
                        width: column,
                        height,
                    },
                };
                let background = cell
                    .style
                    .background
                    .map(|color| (color, &cell.origins))
                    .or_else(|| row.background.map(|color| (color, &row.origins)));
                if let Some((color, origins)) = background {
                    result.rich.push(fragment(
                        bounds,
                        origins.clone(),
                        FragmentPaint::Fill(color.into()),
                    ));
                }
                if row.border != TableBorder::Hidden {
                    let mut border = fragment(
                        bounds,
                        row.origins.clone(),
                        FragmentPaint::Stroke {
                            width: 1.0,
                            dash: None,
                            commands: vec![
                                PathCommand::Move(Point::default()),
                                PathCommand::Line(Point { x: column, y: 0.0 }),
                                PathCommand::Line(Point {
                                    x: column,
                                    y: height,
                                }),
                                PathCommand::Line(Point { x: 0.0, y: height }),
                                PathCommand::Close,
                            ],
                        },
                    );
                    border.foreground = match row.border {
                        TableBorder::Color(color) => Some(color.into()),
                        _ => None,
                    };
                    result.rich.push(border);
                }
                let spare = (column - 2.0 * PAD - label.size.width).max(0.0);
                let offset = match cell.align {
                    TextAlign::Left => 0.0,
                    TextAlign::Center => spare / 2.0,
                    TextAlign::Right => spare,
                };
                move_label(
                    &mut label,
                    Point {
                        x: x + PAD + offset,
                        y: y + PAD,
                    },
                );
                result.rich.append(&mut label.rich);
                result.lines.append(&mut label.lines);
                x += column;
            }
            result.size.width = result.size.width.max(x);
            result.size.height = y + height;
        }
        result
    }

    fn line_block(&self, content: &Inlines, style: &Style, width: f64) -> MeasuredText {
        self.aligned_lines(content, style, width, TextAlign::Left)
    }

    fn aligned_lines(
        &self,
        content: &Inlines,
        style: &Style,
        width: f64,
        alignment: TextAlign,
    ) -> MeasuredText {
        let mut runs = Vec::new();
        self.runs(&mut runs, content, style, None);
        let mut result = empty();
        let mut line = Vec::new();
        let mut fragment_ends = Vec::new();
        let mut commit = |result: &mut MeasuredText, line: &mut Vec<Run>| {
            self.commit_line(result, line);
            if alignment != TextAlign::Left {
                fragment_ends.push(result.rich.len());
            }
        };
        let mut advance = 0.0;
        for run in runs {
            let Some(run) = run else {
                commit(&mut result, &mut line);
                advance = 0.0;
                continue;
            };
            if advance + run.size.width <= width {
                advance += run.size.width;
                line.push(run);
                continue;
            }
            if let FragmentPaint::Text(text) = &run.paint {
                for chunk in text.text.split_word_bounds() {
                    if advance == 0.0 && chunk.chars().all(char::is_whitespace) && !line.is_empty()
                    {
                        continue;
                    }
                    let mut piece =
                        self.text(chunk, &run.style, run.origins.clone(), run.link.clone());
                    if advance > 0.0 && advance + piece.size.width > width {
                        commit(&mut result, &mut line);
                        advance = 0.0;
                        if chunk.chars().all(char::is_whitespace) {
                            continue;
                        }
                    }
                    if piece.size.width > width && chunk.chars().count() > 1 {
                        for ch in chunk.chars() {
                            let mut buffer = [0; 4];
                            piece = self.text(
                                ch.encode_utf8(&mut buffer),
                                &run.style,
                                run.origins.clone(),
                                run.link.clone(),
                            );
                            if advance > 0.0 && advance + piece.size.width > width {
                                commit(&mut result, &mut line);
                                advance = 0.0;
                            }
                            advance += piece.size.width;
                            line.push(piece);
                        }
                    } else {
                        advance += piece.size.width;
                        line.push(piece);
                    }
                }
            } else {
                if advance > 0.0 {
                    commit(&mut result, &mut line);
                }
                advance = run.size.width;
                line.push(run);
            }
        }
        commit(&mut result, &mut line);
        let mut start = 0;
        for (line, end) in result.lines.iter().zip(fragment_ends) {
            let shift = alignment_offset(alignment, result.size.width - line.width);
            for fragment in &mut result.rich[start..end] {
                fragment.bounds.origin.x += shift;
            }
            start = end;
        }
        result
    }

    fn runs(
        &self,
        runs: &mut Vec<Option<Run>>,
        content: &Inlines,
        style: &Style,
        link: Option<(&str, Option<&str>)>,
    ) {
        for node in content {
            match &node.value {
                Inline::Text(text) if style.size > 0.0 => {
                    for (i, part) in text.split('\n').enumerate() {
                        if i > 0 {
                            runs.push(None);
                        }
                        if !part.is_empty() {
                            runs.push(Some(self.text(
                                part,
                                style,
                                node.origins.clone(),
                                link.map(|(target, title)| {
                                    (target.to_owned(), title.map(str::to_owned))
                                }),
                            )));
                        }
                    }
                }
                Inline::Text(_) => {}
                Inline::Glyph {
                    text,
                    fallback,
                    prefer_image,
                } if style.size > 0.0 => {
                    let link =
                        link.map(|(target, title)| (target.to_owned(), title.map(str::to_owned)));
                    let font = self.font.for_run(style.font.as_deref(), text);
                    let (width, height) = fallback.dimensions();
                    let run = if width == 0
                        || height == 0
                        || !prefer_image && text.chars().all(|ch| font.has_outline(ch))
                    {
                        self.text(text, style, node.origins.clone(), link)
                    } else {
                        let (em, shift) = run_size(style);
                        Run {
                            size: Size {
                                width: em * f64::from(width) / f64::from(height),
                                height: em,
                            },
                            ascent: (em + shift).max(0.0),
                            descent: (-shift).max(0.0),
                            paint: FragmentPaint::Image(fallback.clone(), IconTint::Original),
                            style: style.clone(),
                            placement: ImagePlacement::default(),
                            origins: node.origins.clone(),
                            link,
                        }
                    };
                    runs.push(Some(run));
                }
                Inline::Glyph { .. } => {}
                Inline::Break => runs.push(None),
                Inline::Styled {
                    style: change,
                    content,
                } => {
                    self.runs(runs, content, &style.apply(change, &self.base), link);
                }
                Inline::Link {
                    target,
                    tooltip,
                    content,
                } => {
                    let mut style = style.clone();
                    style.foreground = Some(Color(0, 76, 158));
                    style.foreground_opacity = None;
                    style.underline = Some(Decoration::Ink);
                    self.runs(runs, content, &style, Some((target, tooltip.as_deref())));
                }
                Inline::Asset(asset) => {
                    let image = match asset {
                        TextAsset::Image {
                            snapshot: Some(image),
                            scale,
                            ..
                        } => {
                            let (w, h) = image.dimensions();
                            Some((
                                f64::from(w),
                                f64::from(h),
                                *scale,
                                FragmentPaint::Image(image.clone(), IconTint::Original),
                            ))
                        }
                        TextAsset::Icon {
                            image, scale, tint, ..
                        } => {
                            let (w, h) = image.dimensions();
                            Some((
                                f64::from(w),
                                f64::from(h),
                                *scale,
                                FragmentPaint::Image(image.clone(), *tint),
                            ))
                        }
                        TextAsset::Sprite { name, scale, .. } => self
                            .sprites
                            .iter()
                            .rev()
                            .find(|sprite| sprite.name == *name)
                            .and_then(|sprite| {
                                if let Some(image) = &sprite.image {
                                    let (w, h) = image.dimensions();
                                    return Some((
                                        f64::from(w),
                                        f64::from(h),
                                        *scale,
                                        FragmentPaint::Image(image.clone(), IconTint::Original),
                                    ));
                                }
                                let pixels = sprite.pixels()?;
                                let (w, h) = pixels.dimensions();
                                Some((w as f64, h as f64, *scale, FragmentPaint::Sprite(pixels)))
                            }),
                        _ => None,
                    };
                    if let Some((width, height, scale, paint)) = image {
                        if !scale.is_finite() || scale <= 0.0 {
                            continue;
                        }
                        let size = Size {
                            width: width * scale,
                            height: height * scale,
                        };
                        let mut style = style.clone();
                        if let TextAsset::Sprite {
                            color: Some(color), ..
                        } = asset
                        {
                            style.foreground = Some((*color).into());
                            style.foreground_opacity = None;
                        }
                        let placement = match asset {
                            TextAsset::Image { placement, .. } => *placement,
                            _ => ImagePlacement::default(),
                        };
                        let padding = f64::from(placement.vertical_padding);
                        runs.push(Some(Run {
                            ascent: size.height + padding,
                            descent: padding,
                            size,
                            paint,
                            style,
                            placement,
                            origins: node.origins.clone(),
                            link: link.map(|(target, title)| {
                                (target.to_owned(), title.map(str::to_owned))
                            }),
                        }));
                    } else {
                        let name = match asset {
                            TextAsset::Image { target, .. } => target,
                            TextAsset::Sprite { name, .. } => name,
                            TextAsset::Icon { name, .. } => name,
                        };
                        runs.push(Some(self.text(
                            name,
                            style,
                            node.origins.clone(),
                            link.map(|(target, title)| {
                                (target.to_owned(), title.map(str::to_owned))
                            }),
                        )));
                    }
                }
            }
        }
    }

    fn text(
        &self,
        text: &str,
        style: &Style,
        origins: Vec<TextOrigin>,
        link: Option<(String, Option<String>)>,
    ) -> Run {
        let (size, shift) = run_size(style);
        let face = self.font.for_run(style.font.as_deref(), text);
        let mono = style
            .font
            .as_ref()
            .is_some_and(|name| name.eq_ignore_ascii_case("monospaced"))
            && std::ptr::eq(face, self.font);
        let mut measured =
            face.measure_run(text, size, f64::INFINITY, style.bold, style.italic, mono);
        let mut line = measured.lines.pop().unwrap();
        let size = contain_outline(&mut line, measured.size);
        Run {
            size,
            ascent: (line.baseline + shift).max(0.0),
            descent: (size.height - line.baseline - shift).max(0.0),
            paint: FragmentPaint::Text(line),
            style: style.clone(),
            placement: ImagePlacement::default(),
            origins,
            link,
        }
    }

    fn commit_line(&self, result: &mut MeasuredText, line: &mut Vec<Run>) {
        let baseline = line
            .iter()
            .filter(|run| run.placement.alignment == ImageAlignment::Baseline);
        let ascent = baseline
            .clone()
            .map(|run| run.ascent)
            .fold(self.ascent, f64::max);
        let descent = baseline.map(|run| run.descent).fold(self.descent, f64::max);
        let height = line
            .iter()
            .map(|run| run.ascent + run.descent)
            .fold(ascent + descent, f64::max);
        let mut x = 0.0;
        let y = result.size.height;
        let mut info = TextLine {
            text: String::new(),
            width: 0.0,
            baseline: y + ascent,
            outline: Vec::new(),
        };
        for run in line.drain(..) {
            let padding = f64::from(run.placement.vertical_padding);
            let top = match run.placement.alignment {
                ImageAlignment::Baseline => y + ascent - run.ascent + padding,
                ImageAlignment::Top => y + padding,
                ImageAlignment::Middle => y + (height - run.size.height) / 2.0,
                ImageAlignment::Bottom => y + height - run.size.height - padding,
            };
            let bounds = Rect {
                origin: Point { x, y: top },
                size: run.size,
            };
            if let FragmentPaint::Text(text) = &run.paint {
                info.text.push_str(&text.text);
            }
            let baseline = match &run.paint {
                FragmentPaint::Text(text) => text.baseline,
                _ => run.size.height,
            };
            if let Some(color) = run.style.background {
                result.rich.push(fragment(
                    bounds,
                    run.origins.clone(),
                    FragmentPaint::Fill(color),
                ));
            }
            let hyperlink = run.style.hyperlink.filter(|_| run.link.is_some());
            let foreground = hyperlink
                .map(|style| style.color.into())
                .or(run.style.foreground);
            let foreground_opacity =
                hyperlink.map_or(run.style.foreground_opacity, |style| style.opacity);
            let text = matches!(run.paint, FragmentPaint::Text(_));
            result.rich.push(RichFragment {
                bounds,
                foreground,
                foreground_opacity,
                paint: run.paint,
                origins: run.origins.clone(),
                link: run.link.clone(),
            });
            if let Some(style) = hyperlink.filter(|style| text && style.underline_width > 0.0) {
                let mut commands = Vec::new();
                horizontal(&mut commands, 0.0, run.size.width, baseline + 1.5);
                result.rich.push(RichFragment {
                    bounds,
                    foreground,
                    foreground_opacity,
                    paint: FragmentPaint::Stroke {
                        commands,
                        width: style.underline_width,
                        dash: style.underline_dash,
                    },
                    origins: run.origins.clone(),
                    link: None,
                });
            }
            let underline = if hyperlink.is_some() {
                None
            } else {
                run.style.underline
            };
            for (decoration, dy, wave) in [
                (underline, 1.5, false),
                (run.style.strike, -0.3 * run.style.size, false),
                (run.style.wave, 1.8, true),
            ] {
                let (foreground, foreground_opacity) = match decoration {
                    Some(Decoration::Ink) => (run.style.foreground, run.style.foreground_opacity),
                    Some(Decoration::Color(color)) => (Some(color.into()), None),
                    _ => continue,
                };
                let mut path = Vec::new();
                let y = baseline + dy;
                if wave {
                    path.push(PathCommand::Move(Point { x: 0.0, y }));
                    let step = (run.size.width / 2048.0).max(4.0);
                    let mut start = 0.0;
                    while start < run.size.width {
                        let end = (start + step).min(run.size.width);
                        let span = end - start;
                        path.push(PathCommand::Cubic(
                            Point {
                                x: start + span * 0.25,
                                y: y - 1.6,
                            },
                            Point {
                                x: start + span * 0.75,
                                y: y + 1.6,
                            },
                            Point { x: end, y },
                        ));
                        start = end;
                    }
                } else {
                    horizontal(&mut path, 0.0, run.size.width, y);
                }
                result.rich.push(RichFragment {
                    bounds,
                    foreground,
                    foreground_opacity,
                    paint: FragmentPaint::Stroke {
                        commands: path,
                        width: 1.0,
                        dash: None,
                    },
                    origins: run.origins.clone(),
                    link: None,
                });
            }
            x += run.size.width;
        }
        info.width = x;
        result.size.width = result.size.width.max(x);
        result.size.height += height;
        result.lines.push(info);
    }
}

// Glyph ink (especially synthetically slanted text) may overhang its logical advance.
fn contain_outline(line: &mut TextLine, size: Size) -> Size {
    fn visit(path: &mut [PathCommand], mut f: impl FnMut(&mut Point)) {
        for command in path {
            match command {
                PathCommand::Move(point) | PathCommand::Line(point) => f(point),
                PathCommand::Quad(a, b) => {
                    f(a);
                    f(b);
                }
                PathCommand::Cubic(a, b, c) => {
                    f(a);
                    f(b);
                    f(c);
                }
                PathCommand::Close => {}
            }
        }
    }

    let mut min = Point::default();
    let mut max = Point {
        x: size.width,
        y: size.height,
    };
    visit(&mut line.outline, |point| {
        min = Point {
            x: min.x.min(point.x),
            y: min.y.min(point.y),
        };
        max = Point {
            x: max.x.max(point.x),
            y: max.y.max(point.y),
        };
    });
    let offset = Point {
        x: -min.x,
        y: -min.y,
    };
    if offset != Point::default() {
        visit(&mut line.outline, |point| *point = point.offset(offset));
        line.baseline += offset.y;
    }
    line.width = max.x - min.x;
    Size {
        width: line.width,
        height: max.y - min.y,
    }
}

struct Run {
    size: Size,
    ascent: f64,
    descent: f64,
    paint: FragmentPaint,
    style: Style,
    placement: ImagePlacement,
    origins: Vec<TextOrigin>,
    link: Option<(String, Option<String>)>,
}

fn alignment_offset(alignment: TextAlign, remaining: f64) -> f64 {
    match alignment {
        TextAlign::Left => 0.0,
        TextAlign::Center => remaining / 2.0,
        TextAlign::Right => remaining,
    }
}

fn empty() -> MeasuredText {
    MeasuredText {
        size: Size::default(),
        lines: Vec::new(),
        rich: Vec::new(),
        foreground_opacity: None,
    }
}

fn fragment(bounds: Rect, origins: Vec<TextOrigin>, paint: FragmentPaint) -> RichFragment {
    RichFragment {
        bounds,
        origins,
        link: None,
        foreground: None,
        foreground_opacity: None,
        paint,
    }
}

fn with_prefix(prefix: String, content: &Inlines) -> Inlines {
    std::iter::once(Located::generated(Inline::Text(prefix)))
        .chain(content.iter().cloned())
        .collect()
}

fn append(result: &mut MeasuredText, mut content: MeasuredText, inset: f64) {
    move_label(
        &mut content,
        Point {
            x: inset,
            y: result.size.height,
        },
    );
    result.size.width = result.size.width.max(inset + content.size.width);
    result.size.height += content.size.height;
    result.rich.append(&mut content.rich);
    result.lines.append(&mut content.lines);
}

fn move_label(label: &mut MeasuredText, offset: Point) {
    for fragment in &mut label.rich {
        fragment.bounds.origin = fragment.bounds.origin.offset(offset);
    }
    for line in &mut label.lines {
        line.baseline += offset.y;
    }
}

fn rule_segment(path: &mut Vec<PathCommand>, kind: RuleKind, start: f64, end: f64, y: f64) {
    match kind {
        RuleKind::Single | RuleKind::Heavy => horizontal(path, start, end, y),
        RuleKind::Double => {
            horizontal(path, start, end, y - 1.0);
            horizontal(path, start, end, y + 1.0);
        }
        RuleKind::Dotted => {
            let step = ((end - start) / 2048.0).max(3.0);
            let mut x = start;
            while x < end {
                horizontal(path, x, (x + 1.0).min(end), y);
                x += step;
            }
        }
    }
}

fn horizontal(path: &mut Vec<PathCommand>, start: f64, end: f64, y: f64) {
    path.extend([
        PathCommand::Move(Point { x: start, y }),
        PathCommand::Line(Point { x: end, y }),
    ]);
}
