use diagrs::{
    graphics::{Artifact, ExportOptions, LayoutOptions},
    inspection::{LocatedDiagnostic, SourceRange},
    plantuml::NOTATION,
    Application, Completeness, RenderError, RenderErrorKind, RenderOptions, SourceFile,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    format: Format,
    engine: Option<Engine>,
    node_spacing: Option<f64>,
    rank_spacing: Option<f64>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Format {
    #[default]
    Svg,
    Png,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Engine {
    Elk,
    #[serde(rename = "graphviz-rust")]
    GraphvizRust,
    Sequence,
    Activity,
    Outline,
    Timing,
}

impl Engine {
    fn name(&self) -> &'static str {
        match self {
            Self::Elk => "elk",
            Self::GraphvizRust => "graphviz-rust",
            Self::Sequence => "sequence",
            Self::Activity => "activity",
            Self::Outline => "outline",
            Self::Timing => "timing",
        }
    }
}

#[derive(Serialize)]
struct ResultForBlock {
    block_id: u32,
    completeness: &'static str,
    document_diagnostics: Vec<LocatedDiagnostic>,
    diagnostics: Vec<LocatedDiagnostic>,
    #[serde(flatten)]
    outcome: Outcome,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Outcome {
    Rendered {
        engine: String,
        artifact: Output,
        warnings: Vec<RenderIssue>,
    },
    Unavailable {
        error: RenderIssue,
    },
}

#[derive(Serialize)]
#[serde(tag = "format", rename_all = "snake_case")]
enum Output {
    Svg {
        text: String,
    },
    Png {
        #[serde(with = "serde_bytes")]
        bytes: Vec<u8>,
    },
}

#[derive(Serialize)]
struct RenderIssue {
    kind: &'static str,
    message: String,
    source: Option<SourceRange>,
}

impl From<RenderError> for RenderIssue {
    fn from(error: RenderError) -> Self {
        let (kind, message) = match error.kind {
            RenderErrorKind::MissingPresenter => {
                ("missing_presenter", "No compatible presenter".into())
            }
            RenderErrorKind::IncompatibleFamily => (
                "incompatible_family",
                "No renderable model for this block".into(),
            ),
            RenderErrorKind::View { message } => ("view", message),
            RenderErrorKind::MissingEngine { requested } => (
                "missing_engine",
                requested.map_or_else(
                    || "No layout engine selected".into(),
                    |name| format!("No compatible layout engine for {name}"),
                ),
            ),
            RenderErrorKind::Layout { engine, message } => {
                ("layout", format!("{engine}: {message}"))
            }
            RenderErrorKind::Export(error) => ("export", error.to_string()),
        };
        Self {
            kind,
            message,
            source: Some(SourceRange::from(&error.source)),
        }
    }
}

pub fn selected(
    app: &Application,
    source: &SourceFile,
    block_id: u32,
    settings: Settings,
) -> Result<JsValue, JsError> {
    let (blocks, document_diagnostics) = app
        .analyze_recovering(NOTATION, source)
        .map_err(|error| JsError::new(&error.message))?;
    let block = block_id
        .checked_sub(1)
        .and_then(|index| blocks.get(index as usize))
        .ok_or_else(|| JsError::new("Block id is outside the document's inspected blocks"))?;
    let options = RenderOptions {
        engine: settings.engine.as_ref().map(Engine::name),
        layout: LayoutOptions {
            node_spacing: settings.node_spacing,
            rank_spacing: settings.rank_spacing,
        },
    };
    let export_options = ExportOptions::default();
    let rendered = match settings.format {
        Format::Svg => app.render_with_options(block, options, &diagrs::svg::Svg, &export_options),
        Format::Png => app.render_with_options(
            block,
            options,
            &diagrs::png::Png::default(),
            &export_options,
        ),
    };
    let outcome = match rendered {
        Ok(rendered) => Outcome::Rendered {
            artifact: output(settings.format, rendered.artifact)?,
            engine: rendered.prepared.engine,
            warnings: rendered
                .prepared
                .warnings
                .into_iter()
                .map(|issue| RenderIssue {
                    kind: "layout_warning",
                    message: issue.message,
                    source: issue
                        .origin
                        .as_ref()
                        .map(|origin| SourceRange::from(origin.location())),
                })
                .collect(),
        },
        Err(error) => Outcome::Unavailable {
            error: error.into(),
        },
    };
    super::encode(&ResultForBlock {
        block_id,
        completeness: match block.completeness() {
            Completeness::Complete => "complete",
            Completeness::Partial => "partial",
        },
        document_diagnostics: document_diagnostics
            .iter()
            .map(LocatedDiagnostic::from)
            .collect(),
        diagnostics: block
            .diagnostics()
            .iter()
            .map(LocatedDiagnostic::from)
            .collect(),
        outcome,
    })
}

fn output(format: Format, artifact: Artifact) -> Result<Output, JsError> {
    Ok(match format {
        Format::Svg => Output::Svg {
            text: String::from_utf8(artifact.bytes)
                .map_err(|error| JsError::new(&error.to_string()))?,
        },
        Format::Png => Output::Png {
            bytes: artifact.bytes,
        },
    })
}
