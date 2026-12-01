use std::ops::Range;

use diagrs_core::{Sprite, SpritePixels};
use diagrs_graphics::{MeasuredText, Point, Size};

use super::{LabelContent, MeasuredLabel, PositionedLabel};
use crate::{InlineSprite, LabelAlignment};

pub(super) fn measure(
    text: &str,
    references: &[InlineSprite],
    sprites: &[Sprite],
    wrap_width: f64,
    alignment: LabelAlignment,
    measure_text: impl Fn(&str, f64) -> MeasuredText,
) -> MeasuredLabel {
    let mut previous_end = 0;
    let objects: Vec<_> = references
        .iter()
        .filter_map(|reference| {
            if reference.range.start < previous_end
                || reference.name.is_empty()
                || text.get(reference.range.clone()) != Some(reference.name.as_str())
            {
                return None;
            }
            previous_end = reference.range.end;
            let pixels = sprites
                .iter()
                .rev()
                .find(|sprite| sprite.name == reference.name)?
                .pixels()?;
            Some((reference.range.clone(), pixels))
        })
        .collect();
    if objects.is_empty() {
        let mut measured = measure_text(text, wrap_width);
        super::align_text_lines(&mut measured, alignment);
        return measured.into();
    }

    let measure_text = |text: &str| measure_text(text, f64::INFINITY);
    let strut = measure_text("");
    let text_baseline = strut.lines[0].baseline;
    let mut labels = Vec::new();
    let mut size = Size::default();
    let mut rows = Vec::new();
    let mut place = |line: Line<'_>| {
        let start = labels.len();
        let width = line.width;
        line.place(text_baseline, strut.size.height, &mut labels, &mut size);
        rows.push((start..labels.len(), width));
    };
    let mut start = 0;
    for paragraph in text.split('\n') {
        let end = start + paragraph.len();
        let line = |range| line_parts(text, range, &objects, &measure_text);
        let full = line(start..end);
        if full.width <= wrap_width {
            place(full);
        } else {
            let mut line_start = start;
            let mut line_end = start;
            let mut cursor = start;
            for chunk in paragraph.split_inclusive(char::is_whitespace) {
                let word_end = cursor + chunk.trim_end().len();
                if word_end > cursor {
                    if line_start == line_end {
                        line_start = cursor;
                    } else if line(line_start..word_end).width > wrap_width {
                        place(line(line_start..line_end));
                        line_start = cursor;
                    }
                    line_end = word_end;
                }
                cursor += chunk.len();
            }
            place(line(line_start..line_end));
        }
        start = end + 1;
    }
    for (range, width) in rows {
        let offset = alignment.offset(size.width, width);
        for label in &mut labels[range] {
            label.offset.x += offset;
        }
    }
    MeasuredLabel {
        size,
        content: LabelContent::Inline(labels),
    }
}

enum Run<'a> {
    Text(MeasuredText),
    Sprite(&'a SpritePixels),
}

#[derive(Default)]
struct Line<'a> {
    runs: Vec<(f64, Run<'a>)>,
    width: f64,
    sprite_height: f64,
}

impl<'a> Line<'a> {
    fn push(&mut self, run: Run<'a>, width: f64) {
        self.runs.push((self.width, run));
        self.width += width;
    }

    fn place(
        self,
        text_baseline: f64,
        text_height: f64,
        labels: &mut Vec<PositionedLabel>,
        size: &mut Size,
    ) {
        let baseline = self.sprite_height.max(text_baseline);
        for (x, run) in self.runs {
            let (ascent, content) = match run {
                Run::Text(text) => (text_baseline, LabelContent::Text(text, None)),
                Run::Sprite(pixels) => (
                    pixels.dimensions().1 as f64,
                    LabelContent::Sprite(pixels.clone()),
                ),
            };
            labels.push(PositionedLabel {
                offset: Point {
                    x,
                    y: size.height + (baseline - ascent),
                },
                content,
            });
        }
        size.width = size.width.max(self.width);
        size.height += baseline + (text_height - text_baseline);
    }
}

fn line_parts<'a>(
    text: &str,
    range: Range<usize>,
    objects: &'a [(Range<usize>, SpritePixels)],
    measure: &impl Fn(&str) -> MeasuredText,
) -> Line<'a> {
    let mut line = Line::default();
    let mut cursor = range.start;
    let first = objects.partition_point(|(object, _)| object.start < range.start);
    for (object, pixels) in objects[first..]
        .iter()
        .take_while(|(object, _)| object.end <= range.end)
    {
        push_text(&mut line, &text[cursor..object.start], measure);
        let (width, height) = pixels.dimensions();
        line.push(Run::Sprite(pixels), width as f64);
        line.sprite_height = line.sprite_height.max(height as f64);
        cursor = object.end;
    }
    push_text(&mut line, &text[cursor..range.end], measure);
    line
}

fn push_text(line: &mut Line<'_>, text: &str, measure: &impl Fn(&str) -> MeasuredText) {
    if !text.is_empty() {
        let text = measure(text);
        let width = text.size.width;
        line.push(Run::Text(text), width);
    }
}
