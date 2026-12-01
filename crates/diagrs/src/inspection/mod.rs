//! Versioned, rendering-independent interchange for the built-in notation and families.

mod model;
mod syntax;

use serde::Serialize;
use serde_json::{json, Value};

use crate::{
    Application, Completeness, Diagnostic, DiagnosticKind, Origin, SourceFile, SourceSpan,
};

pub const VERSION: u32 = 1;
pub const SCHEMA: &str = include_str!("../../schemas/inspection-v1.schema.json");

pub const SCHEMA_V2: &str = include_str!("../../schemas/inspection-v2.schema.json");

/// Wire format requested by the caller. The original inspection API defaults to v1.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u32)]
pub enum InspectionVersion {
    #[default]
    V1 = VERSION,
    V2 = 2,
}

pub const SUPPORTED_VERSIONS: [u32; 2] =
    [InspectionVersion::V1 as u32, InspectionVersion::V2 as u32];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InspectionView {
    Ast,
    Model,
}

#[derive(Debug, Serialize)]
pub struct Inspection {
    pub schema_version: u32,
    pub notation: String,
    pub view: InspectionView,
    pub source_id: String,
    pub diagnostics: Vec<LocatedDiagnostic>,
    pub blocks: Vec<InspectionBlock>,
}

#[derive(Debug, Serialize)]
pub struct InspectionBlock {
    pub id: usize,
    pub family: Option<&'static str>,
    pub completeness: &'static str,
    pub source: SourceRange,
    pub diagnostics: Vec<LocatedDiagnostic>,
    pub data: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct SourceRange {
    pub source_id: String,
    pub start: usize,
    pub end: usize,
}

impl From<&SourceSpan> for SourceRange {
    fn from(span: &SourceSpan) -> Self {
        let range = span.bytes();
        Self {
            source_id: span.path().to_string_lossy().into_owned(),
            start: range.start,
            end: range.end,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct LocatedDiagnostic {
    pub kind: &'static str,
    pub message: String,
    pub source: Option<SourceRange>,
}

impl From<&Diagnostic> for LocatedDiagnostic {
    fn from(diagnostic: &Diagnostic) -> Self {
        use DiagnosticKind::*;
        Self {
            kind: match diagnostic.kind {
                Analysis => "analysis",
                Syntax => "syntax",
                Unsupported => "unsupported",
                Unrecognized => "unrecognized",
                Include => "include",
                PolicyDenied => "policy_denied",
                ExpansionLimit => "expansion_limit",
                Resolution => "resolution",
                MissingFamily => "missing_family",
            },
            message: diagnostic.message.clone(),
            source: diagnostic.source.as_ref().map(SourceRange::from),
        }
    }
}

fn origin(origin: &Origin) -> Value {
    let calls: Vec<_> = origin
        .invocations
        .iter()
        .map(|call| {
            json!({
                "site": SourceRange::from(&call.site),
                "definition": SourceRange::from(&call.definition),
                "includes": ranges(&call.includes),
            })
        })
        .collect();
    json!({
        "authored": SourceRange::from(&origin.authored),
        "location": SourceRange::from(origin.location()),
        "includes": ranges(&origin.includes),
        "invocations": calls,
    })
}

fn ranges(spans: &[SourceSpan]) -> Vec<SourceRange> {
    spans.iter().map(SourceRange::from).collect()
}

impl Application {
    /// Projects the configured frontend's recoverable analysis using version 1.
    /// An unregistered notation is a caller error. Document errors are returned in the payload.
    pub fn inspect(
        &self,
        notation: &str,
        source: &SourceFile,
        view: InspectionView,
    ) -> Result<Inspection, Diagnostic> {
        self.inspect_versioned(notation, source, view, InspectionVersion::V1)
    }

    /// Projects recoverable analysis using a caller-selected wire format.
    pub fn inspect_versioned(
        &self,
        notation: &str,
        source: &SourceFile,
        view: InspectionView,
        version: InspectionVersion,
    ) -> Result<Inspection, Diagnostic> {
        let (blocks, diagnostics) =
            self.inspect_blocks(notation, source, view == InspectionView::Ast)?;
        Ok(Inspection {
            schema_version: version as u32,
            notation: notation.to_owned(),
            view,
            source_id: source.path().to_string_lossy().into_owned(),
            diagnostics: diagnostics.iter().map(LocatedDiagnostic::from).collect(),
            blocks: blocks
                .iter()
                .enumerate()
                .map(|(index, block)| InspectionBlock {
                    id: index + 1,
                    family: block.family_key(),
                    completeness: match block.completeness() {
                        Completeness::Complete => "complete",
                        Completeness::Partial => "partial",
                    },
                    source: SourceRange::from(block.source()),
                    diagnostics: block
                        .diagnostics()
                        .iter()
                        .map(LocatedDiagnostic::from)
                        .collect(),
                    data: match view {
                        InspectionView::Ast => block
                            .syntax::<crate::plantuml::ast::OwnedSyntax>()
                            .map(|syntax| syntax::project(syntax, version)),
                        InspectionView::Model => model::project(block),
                    },
                })
                .collect(),
        })
    }
}
