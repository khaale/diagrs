use std::{ops::Range, path::PathBuf, sync::Arc};

/// Original input as supplied by the caller.
pub struct SourceFile {
    path: Arc<PathBuf>,
    text: String,
}

impl SourceFile {
    pub fn new(path: impl Into<PathBuf>, text: impl Into<String>) -> Self {
        Self {
            path: Arc::new(path.into()),
            text: text.into(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Creates a span if both ends are valid UTF-8 boundaries in this file.
    pub fn span(&self, bytes: Range<usize>) -> Option<SourceSpan> {
        self.text.get(bytes.clone())?;
        Some(SourceSpan {
            path: Arc::clone(&self.path),
            bytes,
        })
    }

    pub fn full_span(&self) -> SourceSpan {
        SourceSpan {
            path: Arc::clone(&self.path),
            bytes: 0..self.text.len(),
        }
    }

    /// Looks up a span belonging to this source snapshot.
    pub fn slice(&self, span: &SourceSpan) -> Option<&str> {
        if Arc::ptr_eq(&self.path, &span.path) {
            self.text.get(span.bytes())
        } else {
            None
        }
    }
}

/// A half-open UTF-8 byte range in an authored file.
#[derive(Clone, Debug)]
pub struct SourceSpan {
    path: Arc<PathBuf>,
    bytes: Range<usize>,
}

impl SourceSpan {
    pub fn path(&self) -> &std::path::Path {
        self.path.as_path()
    }

    pub fn bytes(&self) -> Range<usize> {
        self.bytes.clone()
    }
}

impl PartialEq for SourceSpan {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.path, &other.path) && self.bytes == other.bytes
    }
}

impl Eq for SourceSpan {}
