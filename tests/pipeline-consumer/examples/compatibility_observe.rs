//! Analyze a prepared case through the same public APIs available to other consumers.
use std::{
    collections::BTreeMap,
    io,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use diagrs::{
    activity::Activity,
    inspection::{InspectionVersion, InspectionView},
    plantuml::{
        BundledLibraries, Document, IncludeResolver, InputOptions, InputPermissions, PlantUml,
        ResourceError, ResourceRequest, ResourceTarget, NOTATION,
    },
    sequence::Sequence,
    state::StateMachine,
    structural::{
        uml::{class::Class, deployment::Deployment, object::Object, use_case::UseCase},
        Structural,
    },
    timing::Timing,
    Application, Block, SourceFile,
};
use serde_json::{json, Map, Value};

#[path = "../support/plantuml_observation.rs"]
mod plantuml_observation;

#[derive(Clone, Default)]
struct Resolver {
    local: BTreeMap<PathBuf, SourceFile>,
    images: BTreeMap<PathBuf, Vec<u8>>,
    requests: Arc<Mutex<Vec<Value>>>,
    bundled: Arc<Mutex<BTreeMap<String, SourceFile>>>,
}

impl IncludeResolver for Resolver {
    fn resolve_image(
        &self,
        request: ResourceRequest<'_>,
        limit: usize,
    ) -> Result<Vec<u8>, ResourceError> {
        let path = match request.target {
            ResourceTarget::LocalFile(relative) => {
                request.site.path().parent().unwrap().join(relative)
            }
            ResourceTarget::Url(url) => PathBuf::from(url),
            ResourceTarget::BundledLibrary(_) => return Err(ResourceError::Denied),
        };
        self.requests.lock().unwrap().push(json!({"image": path}));
        self.images
            .get(&path)
            .filter(|bytes| bytes.len() <= limit)
            .cloned()
            .ok_or(ResourceError::Denied)
    }

    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        let mut requests = self.requests.lock().unwrap();
        match request.target {
            ResourceTarget::LocalFile(relative) => {
                let path = request.site.path().parent().unwrap().join(relative);
                requests.push(json!({"local_file": path}));
                self.local.get(&path).cloned().ok_or(ResourceError::Denied)
            }
            ResourceTarget::BundledLibrary(name) => {
                requests.push(json!({"bundled_library": name}));
                let mut snapshots = self.bundled.lock().unwrap();
                if let Some(file) = snapshots.get(name) {
                    return Ok(file.clone());
                }
                let file = BundledLibraries.resolve_resource(request)?;
                snapshots.insert(name.to_owned(), file.clone());
                Ok(file)
            }
            ResourceTarget::Url(url) => {
                requests.push(json!({"url": url}));
                self.local
                    .get(&PathBuf::from(url))
                    .cloned()
                    .ok_or(ResourceError::Denied)
            }
        }
    }
}

fn options(grants: &[Value]) -> InputOptions {
    let enabled = |name| grants.iter().any(|grant| grant.as_str() == Some(name));
    InputOptions {
        permissions: InputPermissions {
            local_files: enabled("local_files"),
            bundled_libraries: enabled("bundled_libraries"),
            urls: enabled("urls"),
            macros_and_procedures: enabled("macros_and_procedures"),
            functions_and_expressions: enabled("functions_and_expressions"),
            conditionals: enabled("conditionals"),
            loops: enabled("loops"),
        },
        ..InputOptions::default()
    }
}

#[cfg(all(feature = "render", feature = "sequence-render"))]
fn render(
    app: &mut Application,
    blocks: &[Block],
    png_blocks: &[Value],
    capture_render_errors: bool,
) -> Result<Vec<Value>, String> {
    use diagrs::{
        graphics::{ExportOptions, Exporter, Font},
        png::Png,
        svg::Svg,
    };

    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice())
        .map_err(|error| format!("{error:?}"))?;
    app.register_pipeline(diagrs::structural_pipeline(font.clone()))
        .map_err(|error| format!("{error:?}"))?;
    #[cfg(feature = "activity-render")]
    app.register_pipeline(diagrs::activity_pipeline(font.clone()))
        .map_err(|error| format!("{error:?}"))?;
    #[cfg(feature = "data-render")]
    app.register_data_pipelines(font.clone())
        .map_err(|error| format!("{error:?}"))?;
    #[cfg(feature = "uml-render")]
    app.register_uml_renderers(&font)?;
    app.register_pipeline(diagrs::sequence_pipeline(font))
        .map_err(|error| format!("{error:?}"))?;
    blocks
        .iter()
        .enumerate()
        .map(|(index, block)| {
            if !block.has_model() {
                return Ok(json!({"unavailable": "no-family-model"}));
            }
            let rendered = match app.render(block, None, &Svg) {
                Ok(rendered) => rendered,
                Err(error) if error.kind == diagrs::RenderErrorKind::MissingPresenter => {
                    return Ok(json!({"unavailable": "no-render-pipeline"}));
                }
                Err(error) if capture_render_errors => {
                    return Ok(json!({"unavailable": "render-error", "message": format!("{:?}", error.kind)}));
                }
                Err(error) => return Err(format!("SVG block {}: {error:?}", index + 1)),
            };
            let svg =
                std::str::from_utf8(&rendered.artifact.bytes).map_err(|error| error.to_string())?;
            let mut output = json!({"engine": rendered.prepared.engine, "svg": svg});
            if png_blocks
                .iter()
                .any(|block| block.as_u64() == Some(index as u64 + 1))
            {
                let png = Png::default()
                    .export(&rendered.prepared.scene, &ExportOptions::default())
                    .map_err(|error| format!("PNG block {}: {error:?}", index + 1))?;
                output["png"] = json!(png.bytes);
            }
            Ok(output)
        })
        .collect()
}

#[cfg(not(all(feature = "render", feature = "sequence-render")))]
fn render(_: &mut Application, _: &[Block], _: &[Value], _: bool) -> Result<Vec<Value>, String> {
    Err("SVG output requires the consumer rendering features".into())
}

fn observe(request: &Value) -> Result<Value, String> {
    let file = |entry: &Value| {
        SourceFile::new(
            entry["name"].as_str().unwrap(),
            entry["text"].as_str().unwrap(),
        )
    };
    let source = file(&request["source"]);
    let mut resolver = Resolver::default();
    for entry in request["resources"].as_array().unwrap() {
        let resource = file(entry);
        resolver.local.insert(resource.path().to_owned(), resource);
    }
    if let Some(images) = request["image_resources"].as_array() {
        for entry in images {
            let identity = entry["name"].as_str().ok_or("Missing image identity")?;
            let bytes: Vec<u8> = serde_json::from_value(entry["bytes"].clone())
                .map_err(|error| error.to_string())?;
            resolver.images.insert(PathBuf::from(identity), bytes);
        }
    }
    let options = options(request["permissions"].as_array().unwrap());
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::with_options(resolver.clone(), options));
    app.register_family::<Structural>().unwrap();
    app.register_family::<Sequence>().unwrap();
    app.register_family::<Activity>().unwrap();
    app.register_family::<StateMachine>().unwrap();
    app.register_family::<Timing>().unwrap();
    app.register_data_families().unwrap();
    app.register_family::<Class>().unwrap();
    app.register_family::<Object>().unwrap();
    app.register_family::<UseCase>().unwrap();
    app.register_family::<Deployment>().unwrap();
    let blocks = app
        .analyze(NOTATION, &source)
        .map_err(|error| format!("{error:?}"))?;
    let requests = resolver.requests.lock().unwrap().clone();
    let mut bundled_files: Vec<_> = resolver.bundled.lock().unwrap().values().cloned().collect();
    bundled_files.sort_by(|left, right| left.path().cmp(right.path()));
    let bundled: Vec<_> = bundled_files
        .iter()
        .map(|file| json!({"name": file.path(), "text": file.text()}))
        .collect();

    // AST inspection reuses the same source snapshots. Only facade requests
    // are included in the observed resolver trace.
    let document = Document::scan(&source);
    let mut portable = None;
    let mut observations = Map::new();
    for (index, block) in blocks.iter().enumerate() {
        let observation = if let Some(expanded) =
            document.expand_with_options(index, &resolver, options)
        {
            plantuml_observation::observe(block, &expanded)
        } else {
            if portable.is_none() {
                portable = Some(
                    app.inspect_versioned(
                        NOTATION,
                        &source,
                        InspectionView::Model,
                        InspectionVersion::V2,
                    )
                    .map_err(|error| error.message)?,
                );
            }
            let projected = &portable.as_ref().unwrap().blocks[index];
            json!({
                "completeness": format!("{:?}", block.completeness()),
                "family": block.family_key(),
                "source_span": plantuml_observation::span(block.source()),
                "diagnostics": block.diagnostics().iter().map(|diagnostic| json!({
                    "kind": format!("{:?}", diagnostic.kind),
                    "message": diagnostic.message,
                    "source_span": diagnostic.source.as_ref().map(plantuml_observation::span),
                    "command": diagnostic.source.as_ref().and_then(|location| source.slice(location)),
                })).collect::<Vec<_>>(),
                "model": projected.block.data,
                "projection": projected.projection,
            })
        };
        observations.insert((index + 1).to_string(), observation);
    }
    let previews = if request["with_svg"] == true {
        render(
            &mut app,
            &blocks,
            request["png_blocks"].as_array().map_or(&[], Vec::as_slice),
            request["capture_render_errors"] == true,
        )?
    } else {
        Vec::new()
    };
    let comments: Vec<_> = document.comments().iter().map(|comment| {
        json!({"text": source.slice(comment), "span": plantuml_observation::span(comment)})
    }).collect();
    Ok(json!({
        "comments": comments,
        "blocks": observations, "block_count": blocks.len(),
        "resource_requests": requests, "bundled_sources": bundled, "previews": previews,
    }))
}

fn main() -> Result<(), String> {
    let request = serde_json::from_reader(io::stdin().lock()).map_err(|error| error.to_string())?;
    let observed = observe(&request)?;
    serde_json::to_writer(io::stdout().lock(), &observed).map_err(|error| error.to_string())
}
