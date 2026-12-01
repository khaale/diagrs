use crate::SourceSpan;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticKind {
    Analysis,
    Syntax,
    Unsupported,
    Unrecognized,
    Include,
    PolicyDenied,
    ExpansionLimit,
    Resolution,
    MissingFamily,
}

/// A problem reported while analyzing source.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub message: String,
    pub source: Option<SourceSpan>,
}

impl Diagnostic {
    pub fn at(message: impl Into<String>, source: SourceSpan) -> Self {
        Self::located(DiagnosticKind::Analysis, message, source)
    }

    pub fn located(kind: DiagnosticKind, message: impl Into<String>, source: SourceSpan) -> Self {
        Self {
            kind,
            message: message.into(),
            source: Some(source),
        }
    }
}
