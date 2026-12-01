//! Versioned, rendering-independent interchange for registered notations and families.

mod built_in;

use serde::Serialize;
use serde_json::Value;

pub use diagrs_core::inspection::{
    origin, InspectionVersion, LocatedDiagnostic, PayloadSchema, Projection, SourceRange,
    SyntaxProjector,
};

use crate::{Application, Block, Completeness, Diagnostic, SourceFile};
use diagrs_core::inspection::BlockProjector;

pub const VERSION: u32 = InspectionVersion::V1 as u32;
pub const SUPPORTED_VERSIONS: [u32; 2] = [VERSION, InspectionVersion::V2 as u32];
pub const SCHEMA_V2: &str = include_str!("../../schemas/inspection-v2.schema.json");
pub const SCHEMA: &str = include_str!("../../schemas/inspection-v1.schema.json");

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InspectionView {
    Ast,
    Model,
}

#[derive(Debug, Serialize)]
pub struct InspectionDocument<B> {
    pub schema_version: u32,
    pub notation: String,
    pub view: InspectionView,
    pub source_id: String,
    pub diagnostics: Vec<LocatedDiagnostic>,
    pub blocks: Vec<B>,
}

pub type Inspection = InspectionDocument<InspectionBlock>;
pub type VersionedInspection = InspectionDocument<VersionedInspectionBlock>;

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
pub struct VersionedInspectionBlock {
    #[serde(flatten)]
    pub block: InspectionBlock,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projection: Option<ProjectionOutcome>,
}

/// The outcome of projecting one block, independent of analysis completeness.
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ProjectionOutcome {
    Available { schema_id: String },
    MissingModel,
    MissingSyntax,
    MissingProjector,
    InvalidPayload { schema_id: String, message: String },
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
        self.project_inspection(notation, source, view, InspectionVersion::V1, |block, _| {
            block
        })
    }

    /// Projects recoverable analysis using a caller-selected wire format.
    pub fn inspect_versioned(
        &self,
        notation: &str,
        source: &SourceFile,
        view: InspectionView,
        version: InspectionVersion,
    ) -> Result<VersionedInspection, Diagnostic> {
        self.project_inspection(notation, source, view, version, |block, outcome| {
            VersionedInspectionBlock {
                block,
                projection: (version == InspectionVersion::V2).then_some(outcome),
            }
        })
    }

    fn project_inspection<B>(
        &self,
        notation: &str,
        source: &SourceFile,
        view: InspectionView,
        version: InspectionVersion,
        wrap: impl Fn(InspectionBlock, ProjectionOutcome) -> B,
    ) -> Result<InspectionDocument<B>, Diagnostic> {
        let (blocks, diagnostics) =
            self.inspect_blocks(notation, source, view == InspectionView::Ast)?;
        let syntax_projector = self.frontends[notation].projector.as_ref();
        Ok(InspectionDocument {
            schema_version: version as u32,
            notation: notation.to_owned(),
            view,
            source_id: source.path().to_string_lossy().into_owned(),
            diagnostics: diagnostics.iter().map(LocatedDiagnostic::from).collect(),
            blocks: blocks
                .iter()
                .enumerate()
                .map(|(index, block)| {
                    let projection = match view {
                        InspectionView::Ast => project(block, syntax_projector, version, view),
                        InspectionView::Model if !block.has_model() => {
                            Err(ProjectionOutcome::MissingModel)
                        }
                        InspectionView::Model => {
                            let projector = block
                                .family_key()
                                .and_then(|key| self.families.get(key))
                                .and_then(|family| family.projector.as_ref());
                            project(block, projector, version, view)
                        }
                    };
                    let (data, outcome) = match projection {
                        Ok((data, schema_id)) => {
                            (Some(data), ProjectionOutcome::Available { schema_id })
                        }
                        Err(outcome) => (None, outcome),
                    };
                    let block = InspectionBlock {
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
                        data,
                    };
                    wrap(block, outcome)
                })
                .collect(),
        })
    }
}

fn project(
    block: &Block,
    projector: Option<&BlockProjector>,
    version: InspectionVersion,
    view: InspectionView,
) -> Result<(Value, String), ProjectionOutcome> {
    let projector = projector.ok_or(ProjectionOutcome::MissingProjector)?;
    let schema_id = projector
        .schema_id(version)
        .ok_or(ProjectionOutcome::MissingProjector)?;
    let invalid = |message| ProjectionOutcome::InvalidPayload {
        schema_id: schema_id.to_owned(),
        message,
    };
    let data = projector
        .project(block, version)
        .map_err(invalid)?
        .ok_or(match view {
            InspectionView::Ast => ProjectionOutcome::MissingSyntax,
            InspectionView::Model => ProjectionOutcome::MissingModel,
        })?;
    if projector.is_built_in() {
        built_in::validate(schema_id, version, view, block.family_key(), &data).map_err(invalid)?;
    }
    Ok((data, schema_id.to_owned()))
}
