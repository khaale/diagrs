use std::sync::Arc;

use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder, Tag};

use crate::{PathCommand, Point, Size};

/// An explicit OpenType font. Face zero is used for font collections.
#[derive(Clone, Debug)]
pub struct Font(Arc<[u8]>);

impl Font {
    pub fn new(bytes: impl Into<Arc<[u8]>>) -> Result<Self, &'static str> {
        let bytes = bytes.into();
        rustybuzz::Face::from_slice(&bytes, 0).ok_or("Invalid OpenType font")?;
        Ok(Self(bytes))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// Measures with the same shaped glyph outlines that the exporters paint.
    /// Wraps at whitespace and preserves explicit newlines.
    pub fn measure(&self, text: &str, size: f64, wrap_width: f64) -> MeasuredText {
        self.measure_styled(text, size, wrap_width, false, false)
    }

    /// Measures styled outlines with the supplied font's weight axis, when present.
    pub fn measure_styled(
        &self,
        text: &str,
        size: f64,
        wrap_width: f64,
        bold: bool,
        italic: bool,
    ) -> MeasuredText {
        let mut face = rustybuzz::Face::from_slice(&self.0, 0).expect("validated font");
        if bold {
            face.set_variations(&[rustybuzz::Variation {
                tag: Tag::from_bytes(b"wght"),
                value: 700.0,
            }]);
        }
        let scale = size / f64::from(face.units_per_em());
        let advance = f64::from(
            i32::from(face.ascender()) - i32::from(face.descender()) + i32::from(face.line_gap()),
        ) * scale;
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            if shape(&face, paragraph, scale).1 <= wrap_width {
                lines.push(paragraph.to_owned());
                continue;
            }
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let candidate = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && shape(&face, &candidate, scale).1 > wrap_width {
                    lines.push(std::mem::replace(&mut line, word.to_owned()));
                } else {
                    line = candidate;
                }
            }
            lines.push(line);
        }
        let mut bounds = Size::default();
        let mut measured = Vec::with_capacity(lines.len());
        for (index, line) in lines.into_iter().enumerate() {
            let (glyphs, width) = shape(&face, &line, scale);
            let mut pen = Point::default();
            let baseline = f64::from(face.ascender()) * scale + index as f64 * advance;
            let mut outline = Outline {
                commands: Vec::new(),
                scale,
                origin: pen,
                slant: if italic { 0.18 } else { 0.0 },
            };
            for (info, position) in glyphs.glyph_infos().iter().zip(glyphs.glyph_positions()) {
                outline.origin = Point {
                    x: pen.x + f64::from(position.x_offset) * scale,
                    y: baseline - pen.y - f64::from(position.y_offset) * scale,
                };
                face.outline_glyph(GlyphId(info.glyph_id as u16), &mut outline);
                pen.x += f64::from(position.x_advance) * scale;
                pen.y += f64::from(position.y_advance) * scale;
            }
            bounds.width = bounds.width.max(width);
            measured.push(TextLine {
                text: line,
                baseline,
                width,
                outline: outline.commands,
            });
        }
        bounds.height = advance * measured.len() as f64;
        MeasuredText {
            size: bounds,
            lines: measured,
        }
    }
}

fn shape(face: &rustybuzz::Face<'_>, text: &str, scale: f64) -> (rustybuzz::GlyphBuffer, f64) {
    let mut buffer = rustybuzz::UnicodeBuffer::new();
    buffer.push_str(text);
    let glyphs = rustybuzz::shape(face, &[], buffer);
    let width = glyphs
        .glyph_positions()
        .iter()
        .map(|pos| f64::from(pos.x_advance) * scale)
        .sum();
    (glyphs, width)
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeasuredText {
    pub size: Size,
    pub lines: Vec<TextLine>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    pub text: String,
    /// Relative to the top-left origin of the text item.
    pub baseline: f64,
    pub width: f64,
    pub outline: Vec<PathCommand>,
}

struct Outline {
    commands: Vec<PathCommand>,
    scale: f64,
    origin: Point,
    slant: f64,
}

impl Outline {
    fn point(&self, x: f32, y: f32) -> Point {
        self.origin.offset(Point {
            x: (f64::from(x) + f64::from(y) * self.slant) * self.scale,
            y: -f64::from(y) * self.scale,
        })
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.commands.push(PathCommand::Move(self.point(x, y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.commands.push(PathCommand::Line(self.point(x, y)));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.commands
            .push(PathCommand::Quad(self.point(x1, y1), self.point(x, y)));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.commands.push(PathCommand::Cubic(
            self.point(x1, y1),
            self.point(x2, y2),
            self.point(x, y),
        ));
    }
    fn close(&mut self) {
        self.commands.push(PathCommand::Close);
    }
}
