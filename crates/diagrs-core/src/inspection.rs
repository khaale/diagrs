//! Shared portable inspection types and projection contracts.

use serde::Serialize;
use serde_json::{json, Value};

use crate::{Block, Diagnostic, DiagnosticKind, Family, Origin, SourceSpan};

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

pub fn origin(origin: &Origin) -> Value {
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

/// Wire format requested by the caller.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u32)]
pub enum InspectionVersion {
    #[default]
    V1 = 1,
    V2 = 2,
}

/// A versioned payload schema. Extension schemas are compiled once and used to
/// validate every result. An extension owns its schema ID and must issue a new
/// ID for an incompatible change.
pub struct PayloadSchema(SchemaKind);

enum SchemaKind {
    BuiltIn {
        v1: Option<&'static str>,
        v2: &'static str,
    },
    Extension {
        id: String,
        validator: Box<jsonschema::Validator>,
    },
}

const BUILT_IN_NAMESPACE: &str = "urn:diagrs:";

fn valid_schema_uri(id: &str, built_in: bool) -> Result<(), String> {
    let uri = jsonschema::Uri::parse(id).map_err(|error| error.to_string())?;
    let reserved = id
        .get(..BUILT_IN_NAMESPACE.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(BUILT_IN_NAMESPACE));
    if uri.fragment().is_some() || reserved != built_in {
        return Err(if built_in {
            "Use an absolute, fragment-free $id in the urn:diagrs: namespace"
        } else {
            "Use an absolute, fragment-free $id outside urn:diagrs:"
        }
        .to_owned());
    }
    Ok(())
}

impl PayloadSchema {
    /// Compiles a self-contained Draft 2020-12 schema with an absolute,
    /// versioned `$id`. References may resolve within the schema document.
    pub fn extension(schema: &Value) -> Result<Self, String> {
        let id = schema["$id"]
            .as_str()
            .ok_or("An extension schema requires an absolute $id")?;
        valid_schema_uri(id, false)?;
        let validator = jsonschema::draft202012::options()
            .with_retriever(LocalSchema)
            .build(schema)
            .map_err(|error| error.to_string())?;
        Ok(Self(SchemaKind::Extension {
            id: id.to_owned(),
            validator: Box::new(validator),
        }))
    }

    /// Reserved for payloads defined in the facade's portable schemas.
    #[doc(hidden)]
    pub fn built_in(v1: &'static str, v2: &'static str) -> Result<Self, String> {
        valid_schema_uri(v1, true)?;
        valid_schema_uri(v2, true)?;
        Ok(Self(SchemaKind::BuiltIn { v1: Some(v1), v2 }))
    }

    /// Reserved for built-in payloads introduced after the frozen v1 schema.
    #[doc(hidden)]
    pub fn built_in_v2(v2: &'static str) -> Result<Self, String> {
        valid_schema_uri(v2, true)?;
        Ok(Self(SchemaKind::BuiltIn { v1: None, v2 }))
    }

    pub fn id(&self, version: InspectionVersion) -> Option<&str> {
        match (&self.0, version) {
            (SchemaKind::BuiltIn { v1, .. }, InspectionVersion::V1) => *v1,
            (SchemaKind::BuiltIn { v2, .. }, InspectionVersion::V2) => Some(v2),
            (SchemaKind::Extension { id, .. }, InspectionVersion::V2) => Some(id),
            (SchemaKind::Extension { .. }, InspectionVersion::V1) => None,
        }
    }

    /// Wraps validated extension data for the v2 envelope.
    fn encode(&self, value: Value) -> Result<Value, String> {
        match &self.0 {
            SchemaKind::BuiltIn { .. } => Ok(value),
            SchemaKind::Extension { validator, .. } => {
                validator
                    .validate(&value)
                    .map_err(|error| error.to_string())?;
                Ok(json!({"kind": "extension", "payload": value}))
            }
        }
    }
}

struct LocalSchema;

impl jsonschema::Retrieve for LocalSchema {
    fn retrieve(
        &self,
        uri: &jsonschema::Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        Err(format!("External schema reference is unavailable: {uri}").into())
    }
}

/// A projector tied to one Rust model or AST type.
pub struct Projection<T> {
    schema: PayloadSchema,
    project: fn(&T, InspectionVersion) -> Value,
}

impl<T> Projection<T> {
    pub fn new(schema: PayloadSchema, project: fn(&T, InspectionVersion) -> Value) -> Self {
        Self { schema, project }
    }
}

type ProjectBlock = dyn Fn(&Block, InspectionVersion) -> Option<Value> + Send + Sync;

/// Type-erased dispatch that resolves the typed input from an analyzed block.
pub struct BlockProjector {
    schema: PayloadSchema,
    project: Box<ProjectBlock>,
}

impl BlockProjector {
    pub fn model<F: Family>(projection: Projection<F::Model>) -> Self {
        Self::new(projection, Block::model::<F>)
    }

    fn new<T: 'static>(
        Projection { schema, project }: Projection<T>,
        input: fn(&Block) -> Option<&T>,
    ) -> Self {
        Self {
            schema,
            project: Box::new(move |block, version| {
                input(block).map(|value| project(value, version))
            }),
        }
    }

    #[doc(hidden)]
    pub fn is_built_in(&self) -> bool {
        matches!(self.schema.0, SchemaKind::BuiltIn { .. })
    }

    pub fn schema_id(&self, version: InspectionVersion) -> Option<&str> {
        self.schema.id(version)
    }

    pub fn project(
        &self,
        block: &Block,
        version: InspectionVersion,
    ) -> Result<Option<Value>, String> {
        (self.project)(block, version)
            .map(|value| self.schema.encode(value))
            .transpose()
    }
}

/// A projector for the typed syntax retained by a frontend.
pub struct SyntaxProjector(BlockProjector);

impl SyntaxProjector {
    pub fn new<S: std::any::Any + Send + Sync>(projection: Projection<S>) -> Self {
        Self(BlockProjector::new(projection, Block::syntax::<S>))
    }

    #[doc(hidden)]
    pub fn into_block_projector(self) -> BlockProjector {
        self.0
    }
}
