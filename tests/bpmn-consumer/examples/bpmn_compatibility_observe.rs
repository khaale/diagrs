use std::io;

use diagrs::{Application, SourceFile};
use diagrs_bpmn::{Bpmn, NOTATION};
use diagrs_process::{view::AuthoredPlanes, ProcessFamily};
use serde_json::{json, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request: Value = serde_json::from_reader(io::stdin().lock())?;
    let source = SourceFile::new(
        request["source"]["name"]
            .as_str()
            .ok_or("Missing source name")?,
        request["source"]["text"]
            .as_str()
            .ok_or("Missing source text")?,
    );
    let mut app = Application::new();
    app.register_frontend(NOTATION, Bpmn);
    app.register_family::<ProcessFamily>()?;
    let (blocks, diagnostics) = app
        .analyze_recovering(NOTATION, &source)
        .map_err(|error| format!("{error:?}"))?;
    if !diagnostics.is_empty() || blocks.len() != 1 || !blocks[0].diagnostics().is_empty() {
        return Err(format!("Expected one BPMN block without diagnostics: {diagnostics:?}").into());
    }
    let block = &blocks[0];
    let model = block
        .model::<ProcessFamily>()
        .ok_or("Missing process model")?;
    let planes: Vec<_> = AuthoredPlanes::from_block(block)
        .into_iter()
        .flat_map(|authored| &authored.planes)
        .map(|plane| json!({"diagram_id": plane.diagram_id, "plane_id": plane.id}))
        .collect();
    let mut observed = json!({
        "block_count": 1,
        "bundled_sources": [],
        "blocks": { "1": {
            "family": block.family_key(),
            "completeness": format!("{:?}", block.completeness()),
            "diagnostics": [],
            "model": {
                "processes": model.processes().iter().map(|process| &process.id).collect::<Vec<_>>(),
                "nodes": model.nodes().iter()
                    .map(|node| json!({"id": node.id, "kind": node.kind.as_str()})).collect::<Vec<_>>(),
                "flows": model.flows().iter()
                    .map(|flow| json!({"id": flow.id, "source": flow.source, "target": flow.target}))
                    .collect::<Vec<_>>(),
            },
            "planes": planes,
        }}
    });
    if request["with_svg"] == true {
        observed["previews"] = json!([preview(&mut app, block, &request)?]);
    }
    serde_json::to_writer(io::stdout().lock(), &observed)?;
    Ok(())
}

#[cfg(not(feature = "render"))]
fn preview(_: &mut Application, _: &diagrs::Block, _: &Value) -> Result<Value, String> {
    Err("Build this observer with the render feature to request previews".into())
}

#[cfg(feature = "render")]
fn preview(app: &mut Application, block: &diagrs::Block, request: &Value) -> Result<Value, String> {
    use diagrs::{
        graphics::{ExportOptions, Font},
        png::Png,
        process::presentation::ProcessView,
        process_pipeline,
        svg::Svg,
        RenderErrorKind, RenderOptions,
    };

    let font = Font::new(
        include_bytes!("../../pipeline-consumer/fixtures/m3/font/GolosText.ttf").as_slice(),
    )?;
    app.register_pipeline(process_pipeline(font))?;
    let selection = request["view"].as_str();
    let result = app.render_view(
        block,
        selection,
        RenderOptions::default(),
        &Svg,
        &ExportOptions::default(),
    );
    let rendered = match result {
        Ok(rendered) => rendered,
        Err(error) => {
            if let RenderErrorKind::View { message } = error.kind {
                if selection.is_none()
                    && AuthoredPlanes::from_block(block)
                        .and_then(AuthoredPlanes::first)
                        .is_none()
                {
                    return Ok(json!({"unavailable": "no-authored-view", "message": message}));
                }
                return Err(message);
            }
            return Err(format!("{error:?}"));
        }
    };
    let plane = rendered
        .view::<ProcessView>()
        .and_then(ProcessView::plane)
        .ok_or("Missing selected plane")?;
    let mut preview = json!({
        "engine": rendered.engine,
        "diagram_id": plane.diagram_id,
        "plane_id": plane.id,
        "svg": std::str::from_utf8(&rendered.artifact.bytes).map_err(|error| error.to_string())?,
    });
    if let Some(view) = selection {
        if plane.diagram_id.as_deref() != Some(view) && plane.id.as_deref() != Some(view) {
            return Err(format!("Unexpected selected view: {plane:?}"));
        }
        preview["view"] = json!(view);
    }
    if request["png_blocks"] == json!([1]) {
        app.register_exporter("png", Png::default());
        let png = app
            .export(&rendered.scene, "png", &ExportOptions::default())
            .map_err(|error| error.to_string())?;
        preview["png"] = json!(png.bytes);
    }
    Ok(preview)
}
