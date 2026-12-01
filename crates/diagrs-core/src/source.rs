use std::{ops::Range, path::PathBuf, sync::Arc};

/// Original input as supplied by the caller.
#[derive(Clone, Debug)]
pub struct SourceFile {
    path: Arc<PathBuf>,
    text: Arc<str>,
}

impl SourceFile {
    pub fn new(path: impl Into<PathBuf>, text: impl Into<String>) -> Self {
        Self {
            path: Arc::new(path.into()),
            text: Arc::from(text.into()),
        }
    }

    pub fn path(&self) -> &std::path::Path {
        self.path.as_path()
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

impl std::hash::Hash for SourceSpan {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.path).hash(state);
        self.bytes.hash(state);
    }
}

/// An immutable expansion snapshot. Even identical strings can have distinct spans.
#[derive(Clone, Debug)]
pub struct ExpandedText(Arc<str>);

impl ExpandedText {
    pub fn new(text: impl Into<String>) -> Self {
        Self(Arc::from(text.into()))
    }

    pub fn text(&self) -> &str {
        &self.0
    }

    pub fn span(&self, bytes: Range<usize>) -> Option<ExpansionSpan> {
        self.0.get(bytes.clone())?;
        Some(ExpansionSpan {
            text: Arc::clone(&self.0),
            bytes,
        })
    }

    pub fn slice(&self, span: &ExpansionSpan) -> Option<&str> {
        if Arc::ptr_eq(&self.0, &span.text) {
            self.0.get(span.bytes())
        } else {
            None
        }
    }
}

/// A half-open UTF-8 byte range belonging to one expansion snapshot.
#[derive(Clone)]
pub struct ExpansionSpan {
    text: Arc<str>,
    bytes: Range<usize>,
}

impl ExpansionSpan {
    pub fn bytes(&self) -> Range<usize> {
        self.bytes.clone()
    }
}

impl std::fmt::Debug for ExpansionSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExpansionSpan")
            .field("bytes", &self.bytes)
            .finish()
    }
}

impl PartialEq for ExpansionSpan {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.text, &other.text) && self.bytes == other.bytes
    }
}

impl Eq for ExpansionSpan {}

/// An authored command and the include and procedure context in which it was used.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Origin {
    pub authored: SourceSpan,
    /// Ordered from the main document to the file containing the command.
    pub includes: Vec<SourceSpan>,
    /// Ordered from the outermost call to the innermost call.
    pub invocations: Vec<Invocation>,
}

impl Origin {
    pub fn direct(authored: SourceSpan) -> Self {
        Self {
            authored,
            includes: Vec::new(),
            invocations: Vec::new(),
        }
    }

    /// The authored location to show when reporting a problem to the caller.
    pub fn location(&self) -> &SourceSpan {
        self.invocations
            .first()
            .map_or(&self.authored, |call| &call.site)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Invocation {
    pub site: SourceSpan,
    pub definition: SourceSpan,
    pub includes: Vec<SourceSpan>,
}
