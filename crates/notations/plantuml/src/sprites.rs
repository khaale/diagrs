use diagrs_core::{rich_text::ImageSnapshot, Diagnostic, DiagnosticKind, Sprite};
use flate2::{Decompress, FlushDecompress, Status};

use crate::preprocess::Budget;

pub(crate) const FILE_FORMAT: &str = "file";

const MAX_SPRITE_PIXELS: usize = 1024 * 1024;
const MAX_SPRITE_INPUT: usize = 2 * MAX_SPRITE_PIXELS;
const HEX: &[u8; 16] = b"0123456789ABCDEF";
const PALETTE: &[u8; 64] = b".,$%&*+-:;<=>?@^_~GHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

pub(crate) fn closes_svg(text: &str) -> bool {
    text.ends_with("</svg>")
        || text
            .strip_prefix("<svg")
            .and_then(|root| root.split_once('>'))
            .is_some_and(|(tag, rest)| tag.ends_with('/') && rest.is_empty())
}

// Opaque to TIM, including while a conditional or procedure body is scanned.
pub(crate) fn literal_line(pending: &mut Option<&'static str>, text: &str) -> bool {
    let text = text.trim();
    if let Some(ending) = *pending {
        let closed = if ending == "</svg>" {
            text.ends_with("</svg>")
        } else {
            ["}", "end sprite", "endsprite"]
                .iter()
                .any(|ending| text.eq_ignore_ascii_case(ending))
        };
        if closed {
            *pending = None;
        }
        return true;
    }
    let Some((keyword, rest)) = text.split_once(char::is_whitespace) else {
        return false;
    };
    if !keyword.eq_ignore_ascii_case("sprite") {
        return false;
    }
    let Some((name, payload)) = rest.trim_start().split_once(char::is_whitespace) else {
        return false;
    };
    if !valid_name(name.trim_start_matches('$')) {
        return false;
    }
    let payload = payload.trim();
    if payload.starts_with("<svg") {
        *pending = (!closes_svg(payload)).then_some("</svg>");
        return true;
    }
    let Some((format, body)) = payload
        .strip_prefix('[')
        .and_then(|input| input.split_once(']'))
    else {
        return false;
    };
    if format.ends_with("/color") {
        *pending = (body.trim() == "{").then_some("}");
        return true;
    }
    false
}

pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

pub(crate) fn lower(sprite: &mut Sprite, budget: &mut Budget) -> Result<(), Diagnostic> {
    let invalid = |message| error(sprite, DiagnosticKind::Unsupported, message);
    let limit = |message| error(sprite, DiagnosticKind::ExpansionLimit, message);
    if sprite.data.len() > MAX_SPRITE_INPUT {
        return Err(limit("Sprite exceeds input byte limit"));
    }
    if sprite.format == "svg" || sprite.format.ends_with("/color") {
        budget.charge_operation(0).map_err(limit)?;
        let image = if sprite.format == "svg" {
            ImageSnapshot::svg(sprite.data.as_bytes())
        } else {
            color_image(sprite, budget.remaining_bytes())
        }
        .ok_or_else(|| invalid("Invalid or oversized sprite artwork"))?;
        budget.charge_bytes(image.bytes().len()).map_err(limit)?;
        sprite.image = Some(image);
        return Ok(());
    }
    if sprite.format.ends_with('z') {
        return lower_compressed(sprite, budget);
    }
    if let Some((_, width, height, levels @ (4 | 8))) = dimensions(&sprite.format) {
        let samples = if levels == 4 { 3 } else { 2 };
        let rows = sprite.data.lines();
        if rows.clone().count() == height.div_ceil(samples)
            && rows.clone().all(|row| row.len() == width)
        {
            let size = width
                .checked_mul(height)
                .filter(|&size| size <= MAX_SPRITE_PIXELS)
                .ok_or_else(|| limit("Decoded packed sprite exceeds limit"))?;
            budget
                .charge_operation(0)
                .and_then(|_| budget.charge_bytes(size + height - 1))
                .map_err(limit)?;
            let data = packed(rows, height, levels, samples)
                .ok_or_else(|| invalid("Invalid packed pixel data"))?;
            sprite.data = data;
            return Ok(());
        }
    }
    sprite
        .pixels()
        .is_some()
        .then_some(())
        .ok_or_else(|| invalid("Unsupported sprite format or invalid pixel data"))
}

fn error(sprite: &Sprite, kind: DiagnosticKind, message: &str) -> Diagnostic {
    Diagnostic::located(
        kind,
        format!("{message} for sprite '{}'", sprite.name),
        sprite.origin.location().clone(),
    )
}

fn packed(rows: std::str::Lines<'_>, height: usize, levels: u8, samples: usize) -> Option<String> {
    let mut result = String::new();
    for (index, row) in rows.enumerate() {
        let values = row.bytes().map(six_bits).collect::<Option<Vec<_>>>()?;
        let remaining = (height - index * samples).min(samples);
        for sample in 0..remaining {
            if !result.is_empty() {
                result.push('\n');
            }
            let shift = (samples - 1 - sample) * levels.trailing_zeros() as usize;
            result.extend(
                values
                    .iter()
                    .map(|value| char::from(HEX[usize::from((value >> shift) & (levels - 1))])),
            );
        }
    }
    Some(result)
}

fn color_image(sprite: &Sprite, remaining: usize) -> Option<ImageSnapshot> {
    let dimensions = sprite.format.strip_suffix("/color")?;
    let (width, height) = dimensions.split_once('x')?;
    let (width, height): (usize, usize) = (width.parse().ok()?, height.parse().ok()?);
    let pixels = width.checked_mul(height)?;
    if pixels == 0 || pixels > MAX_SPRITE_PIXELS || pixels * 4 > remaining {
        return None;
    }
    let mut rgba = Vec::with_capacity(pixels * 4);
    for (row, line) in sprite.data.lines().enumerate() {
        if row >= height || line.len() != width * 2 {
            return None;
        }
        for pair in line.as_bytes().chunks_exact(2) {
            let index = |byte| {
                PALETTE.iter().position(|&char| {
                    char == match byte {
                        b'!' => b'.',
                        b'#' => b',',
                        _ => byte,
                    }
                })
            };
            let code = index(pair[0])? * 64 + index(pair[1])?;
            rgba.extend([
                ((code >> 8) * 17) as u8,
                (((code >> 4) & 15) * 17) as u8,
                ((code & 15) * 17) as u8,
                255,
            ]);
        }
    }
    if rgba.len() != pixels * 4 {
        return None;
    }
    crate::images::rgba_snapshot(width as u32, height as u32, &rgba)
}

/// PlantUML encodes row-major samples with raw DEFLATE and its own six-bit alphabet.
/// Lower into the shared monochrome sprite format. The notation AST retains the source declaration.
fn lower_compressed(sprite: &mut Sprite, budget: &mut Budget) -> Result<(), Diagnostic> {
    let error = |kind, message| error(sprite, kind, message);
    let (format, width, height, levels) = dimensions(&sprite.format)
        .ok_or_else(|| error(DiagnosticKind::Unsupported, "Invalid compressed dimensions"))?;
    let too_large = || {
        error(
            DiagnosticKind::ExpansionLimit,
            "Decoded sprite exceeds limit",
        )
    };
    let pixels = width
        .checked_mul(height)
        .filter(|&n| n <= MAX_SPRITE_PIXELS)
        .ok_or_else(too_large)?;
    let storage = pixels + height - 1;
    if storage > budget.remaining_bytes() {
        return Err(error(
            DiagnosticKind::ExpansionLimit,
            "Decoded sprite exceeds limit",
        ));
    }
    budget
        .charge_operation(0)
        .map_err(|why| error(DiagnosticKind::ExpansionLimit, why))?;
    let data = decompress(&sprite.data, width, pixels, levels, storage)
        .ok_or_else(|| error(DiagnosticKind::Unsupported, "Invalid compressed pixel data"))?;
    budget
        .charge_bytes(data.len())
        .map_err(|why| error(DiagnosticKind::ExpansionLimit, why))?;
    sprite.format = format.to_owned();
    sprite.data = data;
    Ok(())
}

fn dimensions(format: &str) -> Option<(&str, usize, usize, u8)> {
    let format = format.strip_suffix('z').unwrap_or(format);
    let (dimensions, levels) = format.split_once('/')?;
    let (width, height) = dimensions.split_once('x')?;
    let (width, height, levels): (usize, usize, u8) = (
        width.parse().ok()?,
        height.parse().ok()?,
        levels.parse().ok()?,
    );
    (width > 0 && height > 0 && matches!(levels, 4 | 8 | 16))
        .then_some((format, width, height, levels))
}

fn decompress(
    data: &str,
    width: usize,
    pixels: usize,
    levels: u8,
    storage: usize,
) -> Option<String> {
    let mut compressed = Vec::new();
    let mut reservoir = 0u16;
    let mut bits = 0;
    for byte in data.bytes().filter(|b| !b.is_ascii_whitespace()) {
        reservoir = (reservoir << 6) | u16::from(six_bits(byte)?);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            compressed.push((reservoir >> bits) as u8);
        }
    }
    if bits > 0 {
        compressed.push((reservoir << (8 - bits)) as u8);
    }
    // The JAR's encoder strips trailing zero characters and restores zero padding
    // before inflating. Accept that padding while requiring a complete stream.
    compressed.resize(compressed.len() + 256, 0);
    let mut raw = vec![0; pixels + 1];
    let mut inflater = Decompress::new(false);
    let status = inflater
        .decompress(&compressed, &mut raw, FlushDecompress::Finish)
        .ok()?;
    if status != Status::StreamEnd
        || inflater.total_out() != pixels as u64
        || raw[..pixels].iter().any(|&value| value >= levels)
    {
        return None;
    }
    let mut rows = String::with_capacity(storage);
    for (index, row) in raw[..pixels].chunks_exact(width).enumerate() {
        if index != 0 {
            rows.push('\n');
        }
        rows.extend(row.iter().map(|&value| HEX[usize::from(value)] as char));
    }
    Some(rows)
}

fn six_bits(byte: u8) -> Option<u8> {
    Some(match byte {
        b'0'..=b'9' => byte - b'0',
        b'A'..=b'Z' => byte - b'A' + 10,
        b'a'..=b'z' => byte - b'a' + 36,
        b'-' => 62,
        b'_' => 63,
        _ => return None,
    })
}
