use std::{io::Cursor, path::Path};

use diagrs_core::{
    rich_text::{ImageSnapshot, Inline, Inlines, RichBlock, RichDocument, TextAsset, TextOrigin},
    Block, Diagnostic, DiagnosticKind, DocumentPresentation,
};

use crate::{
    preprocess::Budget, IncludeResolver, InputPermissions, ResourceError, ResourceRequest,
    ResourceTarget,
};

const MAX_SNAPSHOT_BYTES: usize = 2 * 1024 * 1024;
const MAX_DECODED_BYTES: usize = 16 * 1024 * 1024;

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
        loader.annotations(&mut data.document);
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
        loader.annotations(&mut data.document);
        data.rich_participants
            .values_mut()
            .for_each(|label| loader.document(label));
        data.rich_events
            .values_mut()
            .for_each(|label| loader.document(label));
        data.rich_branches
            .values_mut()
            .for_each(|label| loader.document(label));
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
    fn annotations<Id>(&mut self, document: &mut DocumentPresentation<Id>) {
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
                    match self.image(target, origin) {
                        Ok(image) => *snapshot = Some(image),
                        Err(diagnostic) => self.diagnostics.push(diagnostic),
                    }
                }
                _ => {}
            }
        }
    }

    fn image(&mut self, name: &str, origin: &TextOrigin) -> Result<ImageSnapshot, Diagnostic> {
        let site = origin
            .source
            .as_ref()
            .unwrap_or_else(|| origin.origin.location());
        let error = |kind, message: &str| {
            Diagnostic::located(kind, format!("{message} for image '{name}'"), site.clone())
        };
        let local = |relative: &str| {
            (!relative.is_empty()
                && !relative.contains([':', '\\', '\0'])
                && !Path::new(relative).is_absolute())
            .then_some(())
        };
        let identity = origin.origin.authored.path().to_str().unwrap_or_default();
        let base = url::Url::parse(identity)
            .ok()
            .filter(|url| matches!(url.scheme(), "http" | "https"));
        let url = url::Url::parse(name)
            .ok()
            .or_else(|| base.and_then(|url| url.join(name).ok()));
        let target = if let Some(url) = &url {
            if !matches!(url.scheme(), "http" | "https")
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
            site: &origin.origin.authored,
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
        let mut decoder = png::Decoder::new(Cursor::new(&bytes));
        decoder.set_limits(png::Limits {
            bytes: MAX_DECODED_BYTES,
        });
        let mut reader = decoder
            .read_info()
            .map_err(|_| error(DiagnosticKind::Unsupported, "Invalid PNG snapshot"))?;
        let size = reader
            .output_buffer_size()
            .filter(|&size| size <= MAX_DECODED_BYTES)
            .ok_or_else(|| {
                error(
                    DiagnosticKind::ExpansionLimit,
                    "Decoded image exceeds byte limit",
                )
            })?;
        let (width, height) = reader.info().size();
        if width > 4096 || height > 4096 || reader.info().animation_control.is_some() {
            return Err(error(
                DiagnosticKind::Unsupported,
                "Expected a static PNG no larger than 4096 px per side",
            ));
        }
        reader
            .next_frame(&mut vec![0; size])
            .map_err(|_| error(DiagnosticKind::Unsupported, "Invalid PNG pixels"))?;
        drop(reader);
        Ok(ImageSnapshot::png(bytes, width, height))
    }
}
