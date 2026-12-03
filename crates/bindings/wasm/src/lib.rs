//! Browser host adapter for the diagrs facade.
mod input;
mod render;
mod urls;

use std::sync::OnceLock;

use diagrs::{
    activity::Activity,
    graphics::Font,
    inspection::{InspectionVersion, InspectionView},
    plantuml::{InputOptions, PlantUml, NOTATION},
    sequence,
    state::StateMachine,
    structural,
    structural::uml::{class::Class, deployment::Deployment, object::Object, use_case::UseCase},
    timing::Timing,
    Application, SourceFile,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::input::{Input, Source, VirtualFiles};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum View {
    Ast,
    Model,
}

#[wasm_bindgen]
pub fn inspect(
    source: &str,
    options: &str,
    view: &str,
    schema_version: Option<u32>,
) -> Result<JsValue, JsError> {
    let source = decode::<Source>(source)?
        .into_file()
        .map_err(JsError::new)?;
    inspect_source(
        &source,
        application(options)?,
        decode(view)?,
        inspection_version(schema_version)?,
    )
}

fn inspection_version(schema_version: Option<u32>) -> Result<InspectionVersion, JsError> {
    Ok(match schema_version {
        None | Some(1) => InspectionVersion::V1,
        Some(2) => InspectionVersion::V2,
        _ => return Err(JsError::new("Unsupported inspection schema version")),
    })
}

fn inspect_source(
    source: &SourceFile,
    mut app: Application,
    view: View,
    version: InspectionVersion,
) -> Result<JsValue, JsError> {
    app.register_family::<structural::Structural>()
        .map_err(JsError::new)?;
    app.register_family::<sequence::Sequence>()
        .map_err(JsError::new)?;
    let view = match view {
        View::Ast => InspectionView::Ast,
        View::Model => InspectionView::Model,
    };
    let inspection = app
        .inspect_versioned(NOTATION, source, view, version)
        .map_err(|error| JsError::new(&error.message))?;
    encode(&inspection)
}

#[wasm_bindgen]
pub fn render(
    source: &str,
    block_id: u32,
    options: &str,
    settings: &str,
) -> Result<JsValue, JsError> {
    let source = decode::<Source>(source)?
        .into_file()
        .map_err(JsError::new)?;
    render_source(&source, application(options)?, block_id, decode(settings)?)
}

fn render_source(
    source: &SourceFile,
    mut app: Application,
    block_id: u32,
    settings: render::Settings,
) -> Result<JsValue, JsError> {
    let font = font()?;
    app.register_pipeline(diagrs::structural_pipeline(font.clone()))
        .map_err(JsError::new)?;
    app.register_pipeline(diagrs::sequence_pipeline(font.clone()))
        .map_err(JsError::new)?;
    app.register_data_pipelines(font.clone())
        .map_err(JsError::new)?;
    app.register_pipeline(diagrs::activity_pipeline(font.clone()))
        .map_err(JsError::new)?;
    app.register_uml_renderers(font).map_err(JsError::new)?;
    render::selected(&app, source, block_id, settings)
}

fn application(options: &str) -> Result<Application, JsError> {
    let (files, options) = decode::<Input>(options)?
        .into_options()
        .map_err(JsError::new)?;
    configured_application(files, options)
}

fn configured_application(
    files: VirtualFiles,
    options: InputOptions,
) -> Result<Application, JsError> {
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::with_options(files, options));
    app.register_family::<Activity>().map_err(JsError::new)?;
    app.register_family::<StateMachine>()
        .map_err(JsError::new)?;
    app.register_data_families().map_err(JsError::new)?;
    app.register_family::<Timing>().map_err(JsError::new)?;
    app.register_family::<Class>().map_err(JsError::new)?;
    app.register_family::<Object>().map_err(JsError::new)?;
    app.register_family::<UseCase>().map_err(JsError::new)?;
    app.register_family::<Deployment>().map_err(JsError::new)?;
    Ok(app)
}

fn font() -> Result<&'static Font, JsError> {
    static FONT: OnceLock<Result<Font, &'static str>> = OnceLock::new();
    let bytes =
        include_bytes!("../../../../tests/pipeline-consumer/fixtures/m3/font/GolosText.ttf");
    FONT.get_or_init(|| Font::new(bytes.as_slice()))
        .as_ref()
        .map_err(|error| JsError::new(error))
}

fn decode<T: DeserializeOwned>(value: &str) -> Result<T, JsError> {
    serde_json::from_str(value).map_err(|error| JsError::new(&error.to_string()))
}

fn encode<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    let serializer =
        serde_wasm_bindgen::Serializer::json_compatible().serialize_bytes_as_arrays(false);
    value
        .serialize(&serializer)
        .map_err(|error| JsError::new(&error.to_string()))
}
