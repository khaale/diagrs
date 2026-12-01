use diagrs_core::{Diagnostic, DiagnosticKind, Sprite};
use flate2::{Decompress, FlushDecompress, Status};

use crate::preprocess::Budget;

const MAX_SPRITE_PIXELS: usize = 1024 * 1024;
const MAX_SPRITE_INPUT: usize = 2 * MAX_SPRITE_PIXELS;
const HEX: &[u8; 16] = b"0123456789ABCDEF";

pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

/// PlantUML encodes row-major samples with raw DEFLATE and its own six-bit alphabet.
/// Lower into the shared monochrome sprite format. The notation AST retains the source declaration.
pub(crate) fn lower_compressed(sprite: &mut Sprite, budget: &mut Budget) -> Result<(), Diagnostic> {
    let error = |kind, message: &str| {
        Diagnostic::located(
            kind,
            format!("{message} for sprite '{}'", sprite.name),
            sprite.origin.location().clone(),
        )
    };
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
    if sprite.data.len() > MAX_SPRITE_INPUT {
        return Err(error(
            DiagnosticKind::ExpansionLimit,
            "Compressed sprite exceeds byte limit",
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
    let format = format.strip_suffix('z')?;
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
