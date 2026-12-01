use crate::SourceSpan;

/// A failure reported while analyzing source.
#[derive(Debug)]
pub struct Diagnostic {
    pub message: String,
    pub source: Option<SourceSpan>,
}

impl Diagnostic {
    pub fn at(message: impl Into<String>, source: SourceSpan) -> Self {
        Self {
            message: message.into(),
            source: Some(source),
        }
    }
}
