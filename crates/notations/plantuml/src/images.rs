use std::{io::Cursor, path::Path};

use diagrs_core::{
    rich_text::{ImageSnapshot, Inline, Inlines, RichBlock, RichDocument, TextAsset},
    Block, Diagnostic, DiagnosticKind, DocumentPresentation, Origin, SourceSpan,
};

use crate::{
    preprocess::Budget, IncludeResolver, InputPermissions, ResourceError, ResourceRequest,
    ResourceTarget,
};

const MAX_SNAPSHOT_BYTES: usize = 2 * 1024 * 1024;
const MAX_DECODED_BYTES: usize = 16 * 1024 * 1024;
const MAX_SIDE: u32 = 4096;

pub(crate) fn resolve(
    mut block: Block,
    resolver: &dyn IncludeResolver,
    permissions: InputPermissions,
    budget: &mut Budget,
) -> Block {
    let mut loader = Loader {
        resolver,
        permissions,
        budget,
        diagnostics: Vec::new(),
    };
    if let Some(data) = block.presentation_mut::<diagrs_structural::Presentation>() {
        loader.presentation(&mut data.document);
        // Resource budgets must be charged in deterministic model order.
        let mut elements: Vec<_> = data.rich_elements.values_mut().collect();
        sort_by_source(&mut elements);
        elements
            .into_iter()
            .for_each(|label| loader.document(label));
        let mut relations: Vec<_> = data.rich_relations.iter_mut().collect();
        relations.sort_by_key(|(id, _)| id.0);
        relations
            .into_iter()
            .for_each(|(_, label)| loader.document(label));
    }
    if let Some(data) = block.presentation_mut::<diagrs_sequence::Presentation>() {
        loader.presentation(&mut data.document);
        data.rich_participants
            .values_mut()
            .for_each(|label| loader.document(label));
        data.rich_events
            .values_mut()
            .for_each(|label| loader.document(label));
        data.rich_branches
            .values_mut()
            .for_each(|label| loader.document(label));
        data.delays
            .iter_mut()
            .filter_map(|delay| delay.label.as_mut())
            .for_each(|label| loader.document(label));
    }
    if let Some(data) = block.presentation_mut::<diagrs_behavioral::activity::Presentation>() {
        loader.presentation(&mut data.document);
        data.rich_nodes
            .values_mut()
            .for_each(|label| loader.document(label));
        data.rich_flows
            .values_mut()
            .for_each(|label| loader.document(label));
    }
    let uml = if block
        .presentation::<diagrs_behavioral::state::Presentation>()
        .is_some()
    {
        block
            .presentation_mut::<diagrs_behavioral::state::Presentation>()
            .map(|data| &mut data.uml)
    } else if block
        .presentation::<diagrs_behavioral::timing::Presentation>()
        .is_some()
    {
        block
            .presentation_mut::<diagrs_behavioral::timing::Presentation>()
            .map(|data| &mut data.uml)
    } else {
        block.presentation_mut::<diagrs_core::UmlPresentation>()
    };
    if let Some(data) = uml {
        loader.presentation(&mut data.document);
        for label in data.documents_mut() {
            loader.document(label);
        }
    }
    block.with_diagnostics(loader.diagnostics)
}

fn sort_by_source(documents: &mut [&mut RichDocument]) {
    documents.sort_by_key(|document| {
        document
            .blocks
            .first()
            .and_then(|block| block.origins.first())
            .and_then(|origin| origin.expanded.as_ref())
            .map_or(usize::MAX, |span| span.bytes().start)
    });
}

struct Loader<'a> {
    resolver: &'a dyn IncludeResolver,
    permissions: InputPermissions,
    budget: &'a mut Budget,
    diagnostics: Vec<Diagnostic>,
}

impl Loader<'_> {
    fn presentation<Id>(&mut self, document: &mut DocumentPresentation<Id>) {
        for sprite in &mut document.sprites {
            let result = if sprite.format == crate::sprites::FILE_FORMAT {
                self.image(
                    &sprite.data,
                    &sprite.origin,
                    sprite.origin.location(),
                    false,
                )
                .map(|image| sprite.image = Some(image))
            } else {
                crate::sprites::lower(sprite, self.budget)
            };
            if let Err(diagnostic) = result {
                self.diagnostics.push(diagnostic);
            }
        }
        for note in &mut document.annotations {
            if let Some(rich) = &mut note.rich {
                self.document(rich);
            }
        }
    }

    fn document(&mut self, document: &mut RichDocument) {
        for block in &mut document.blocks {
            match &mut block.value {
                RichBlock::Paragraph(content)
                | RichBlock::Heading { content, .. }
                | RichBlock::Rule { title: content, .. } => self.inlines(content),
                RichBlock::List(items) => items
                    .iter_mut()
                    .for_each(|item| self.inlines(&mut item.content)),
                RichBlock::Tree(items) => items
                    .iter_mut()
                    .for_each(|item| self.inlines(&mut item.content)),
                RichBlock::Table(rows) => rows
                    .iter_mut()
                    .flat_map(|row| &mut row.cells)
                    .for_each(|cell| self.inlines(&mut cell.content)),
                RichBlock::Code(_) => {}
            }
        }
    }

    fn inlines(&mut self, content: &mut Inlines) {
        for node in content {
            match &mut node.value {
                Inline::Styled { content, .. } | Inline::Link { content, .. } => {
                    self.inlines(content)
                }
                Inline::Asset(TextAsset::Image {
                    target, snapshot, ..
                }) if snapshot.is_none() => {
                    let Some(origin) = node.origins.first() else {
                        continue;
                    };
                    let site = origin
                        .source
                        .as_ref()
                        .unwrap_or_else(|| origin.origin.location());
                    match self.image(target, &origin.origin, site, true) {
                        Ok(image) => *snapshot = Some(image),
                        Err(diagnostic) => self.diagnostics.push(diagnostic),
                    }
                }
                _ => {}
            }
        }
    }

    fn image(
        &mut self,
        name: &str,
        origin: &Origin,
        site: &SourceSpan,
        allow_url: bool,
    ) -> Result<ImageSnapshot, Diagnostic> {
        let error = |kind, message: &str| {
            Diagnostic::located(kind, format!("{message} for image '{name}'"), site.clone())
        };
        if !allow_url && name.contains('~') {
            return Err(error(
                DiagnosticKind::Unsupported,
                "Unsupported sprite archive entry",
            ));
        }
        let local = |relative: &str| {
            (!relative.is_empty()
                && !relative.contains([':', '\\', '\0'])
                && !Path::new(relative).is_absolute())
            .then_some(())
        };
        let identity = origin.authored.path().to_str().unwrap_or_default();
        let base = url::Url::parse(identity)
            .ok()
            .filter(|url| matches!(url.scheme(), "http" | "https"));
        let url = url::Url::parse(name)
            .ok()
            .or_else(|| base.and_then(|url| url.join(name).ok()));
        let target = if let Some(url) = &url {
            if !allow_url
                || !matches!(url.scheme(), "http" | "https")
                || !url.has_host()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err(error(
                    DiagnosticKind::PolicyDenied,
                    "Unsupported resource target",
                ));
            }
            if !self.permissions.urls {
                return Err(error(DiagnosticKind::PolicyDenied, "Missing urls grant"));
            }
            ResourceTarget::Url(url.as_str())
        } else {
            if local(name).is_none() || !self.permissions.local_files {
                return Err(error(
                    DiagnosticKind::PolicyDenied,
                    "Missing local_files grant or invalid local path",
                ));
            }
            ResourceTarget::LocalFile(Path::new(name))
        };
        self.budget
            .charge_operation(0)
            .map_err(|why| error(DiagnosticKind::ExpansionLimit, why))?;
        let limit = self.budget.remaining_bytes().min(MAX_SNAPSHOT_BYTES);
        // Relative resolution uses the snapshot that contains the authored command,
        // including when the exact image markup was generated by a procedure.
        let request = ResourceRequest {
            target,
            site: &origin.authored,
        };
        let bytes = self
            .resolver
            .resolve_image(request, limit)
            .map_err(|why| match why {
                ResourceError::Denied => error(DiagnosticKind::PolicyDenied, "Resource denied"),
                ResourceError::NotFound => {
                    error(DiagnosticKind::Resolution, "Resource unavailable")
                }
            })?;
        if bytes.len() > limit {
            return Err(error(
                DiagnosticKind::ExpansionLimit,
                "Image snapshot exceeds byte limit",
            ));
        }
        self.budget
            .charge_bytes(bytes.len())
            .map_err(|why| error(DiagnosticKind::ExpansionLimit, why))?;
        let input_size = bytes.len();
        let snapshot = decode(bytes).map_err(|(kind, message)| error(kind, message))?;
        self.budget
            .charge_bytes(snapshot.bytes().len().saturating_sub(input_size))
            .map_err(|why| error(DiagnosticKind::ExpansionLimit, why))?;
        Ok(snapshot)
    }
}

type DecodeError = (DiagnosticKind, &'static str);
const TOO_LARGE: DecodeError = (
    DiagnosticKind::ExpansionLimit,
    "Decoded image exceeds dimension or byte limit",
);

fn check_dimensions(width: u32, height: u32) -> Result<(), DecodeError> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(TOO_LARGE);
    }
    Ok(())
}

fn rgba_size(width: u32, height: u32) -> Result<usize, DecodeError> {
    check_dimensions(width, height)?;
    let size = (width * height * 4) as usize;
    (size <= MAX_DECODED_BYTES).then_some(size).ok_or(TOO_LARGE)
}

fn decode(bytes: Vec<u8>) -> Result<ImageSnapshot, DecodeError> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return decode_png(bytes);
    }
    if bytes
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(&bytes)
        .iter()
        .find(|byte| !byte.is_ascii_whitespace())
        == Some(&b'<')
    {
        return ImageSnapshot::svg(&bytes).ok_or((
            DiagnosticKind::Unsupported,
            "Invalid, oversized or unsupported SVG snapshot",
        ));
    }
    let (width, height, rgba) = if bytes.starts_with(&[0xff, 0xd8]) {
        decode_jpeg(&bytes)?
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        decode_gif(&bytes)?
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        decode_webp(&bytes)?
    } else {
        return Err((
            DiagnosticKind::Unsupported,
            "Expected a PNG, JPEG, GIF, WebP or SVG snapshot",
        ));
    };
    // Both scene exporters already consume the same inert PNG representation.
    rgba_snapshot(width, height, &rgba)
        .ok_or((DiagnosticKind::Unsupported, "Cannot encode decoded image"))
}

fn decode_webp(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), DecodeError> {
    let invalid = (DiagnosticKind::Unsupported, "Invalid WebP snapshot");
    // Match the simple VP8 form accepted by the pinned Java renderer. The
    // lossless and compressed-alpha codecs can allocate file-selected tables
    // independently of the pixel dimensions.
    if bytes.get(12..16) != Some(b"VP8 ") {
        return Err((
            DiagnosticKind::Unsupported,
            "Expected a simple static VP8 WebP snapshot",
        ));
    }
    let size_at = |start| {
        let field = bytes.get(start..start + 4)?.try_into().ok()?;
        Some(u32::from_le_bytes(field) as usize)
    };
    let riff_size = size_at(4).ok_or(invalid)?;
    let vp8_size = size_at(16).ok_or(invalid)?;
    if riff_size.checked_add(8) != Some(bytes.len())
        || vp8_size.checked_add(20 + vp8_size % 2) != Some(bytes.len())
    {
        return Err(invalid);
    }
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(|_| invalid)?;
    let (width, height) = decoder.dimensions();
    let size = rgba_size(width, height)?;
    let mut pixels = vec![0; size / 4 * 3];
    decoder.read_image(&mut pixels).map_err(|_| invalid)?;
    let mut rgba = Vec::with_capacity(size);
    for rgb in pixels.chunks_exact(3) {
        rgba.extend([rgb[0], rgb[1], rgb[2], 255]);
    }
    Ok((width, height, rgba))
}

pub(crate) fn rgba_snapshot(width: u32, height: u32, rgba: &[u8]) -> Option<ImageSnapshot> {
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(rgba))
        .ok()?;
    Some(ImageSnapshot::png(png, width, height))
}

fn decode_png(bytes: Vec<u8>) -> Result<ImageSnapshot, DecodeError> {
    let invalid = (DiagnosticKind::Unsupported, "Invalid PNG snapshot");
    let mut decoder = png::Decoder::new(Cursor::new(&bytes));
    decoder.set_limits(png::Limits {
        bytes: MAX_DECODED_BYTES,
    });
    let mut reader = decoder.read_info().map_err(|_| invalid)?;
    let (width, height) = reader.info().size();
    check_dimensions(width, height)?;
    if reader.info().animation_control.is_some() {
        return Err((DiagnosticKind::Unsupported, "Expected a static PNG"));
    }
    let size = reader
        .output_buffer_size()
        .filter(|&size| size <= MAX_DECODED_BYTES)
        .ok_or(TOO_LARGE)?;
    reader.next_frame(&mut vec![0; size]).map_err(|_| invalid)?;
    drop(reader);
    Ok(ImageSnapshot::png(bytes, width, height))
}

fn decode_jpeg(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), DecodeError> {
    use zune_jpeg::zune_core::{
        bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions,
    };

    let invalid = (DiagnosticKind::Unsupported, "Invalid JPEG snapshot");
    let options = DecoderOptions::default()
        .set_use_unsafe(false)
        .jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().map_err(|_| invalid)?;
    let info = decoder.info().ok_or(invalid)?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    let size = rgba_size(width, height)?;
    if decoder.output_colorspace() != Some(ColorSpace::RGBA) {
        return Err(invalid);
    }
    let mut rgba = vec![0; size];
    decoder.decode_into(&mut rgba).map_err(|_| invalid)?;
    Ok((width, height, rgba))
}

fn decode_gif(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), DecodeError> {
    let invalid = (DiagnosticKind::Unsupported, "Invalid GIF snapshot");
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    options.check_frame_consistency(true);
    let mut decoder = options.read_info(bytes).map_err(|_| invalid)?;
    let (width, height) = (u32::from(decoder.width()), u32::from(decoder.height()));
    let size = rgba_size(width, height)?;
    // Like Java ImageIO, use the first frame and do not animate the snapshot.
    let frame = decoder
        .read_next_frame()
        .map_err(|_| invalid)?
        .ok_or(invalid)?;
    let mut rgba = vec![0; size];
    let stride = width as usize * 4;
    let row_bytes = usize::from(frame.width) * 4;
    if row_bytes == 0
        || frame.height == 0
        || u32::from(frame.left) + u32::from(frame.width) > width
        || u32::from(frame.top) + u32::from(frame.height) > height
        || frame.buffer.len() != row_bytes * usize::from(frame.height)
    {
        return Err(invalid);
    }
    for (row, pixels) in frame.buffer.chunks_exact(row_bytes).enumerate() {
        let start = (usize::from(frame.top) + row) * stride + usize::from(frame.left) * 4;
        rgba[start..start + row_bytes].copy_from_slice(pixels);
    }
    Ok((width, height, rgba))
}
