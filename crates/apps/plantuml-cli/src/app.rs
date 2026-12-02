use std::io;

use diagrs::{
    activity::Activity,
    activity_pipeline,
    data::{Files, StructuredData},
    graphics::{Color, ExportOptions, Font, Item, Paint, Point, Scene, Size},
    plantuml::{
        Dialect, InputOptions, InputPermissions, LocalIncludeSelection, PlantUml, NOTATION,
    },
    png::Png,
    sequence::Sequence,
    sequence_pipeline,
    state::StateMachine,
    structural::uml::{class::Class, deployment::Deployment, object::Object, use_case::UseCase},
    structural::{ElementKind, Structural},
    structural_pipeline,
    svg::Svg,
    timing::Timing,
    Application, Block, Diagnostic, DiagnosticKind, Family, RenderOptions, SourceFile,
};

use crate::{
    args::Format,
    files::{line_at, Resolver},
};

pub fn font() -> Font {
    Font::new(include_bytes!("../assets/GolosText.ttf").as_slice()).expect("bundled Golos Text")
}

pub const LOCAL_INCLUDE_SELECTION: LocalIncludeSelection = LocalIncludeSelection::FirstBlock;

pub fn application(font: &Font, permissions: InputPermissions, resolver: Resolver) -> Application {
    let mut app = Application::new();
    app.register_frontend(
        NOTATION,
        PlantUml::with_options(
            resolver,
            InputOptions {
                permissions,
                ..InputOptions::default()
            },
        )
        .with_local_include_selection(LOCAL_INCLUDE_SELECTION),
    );
    app.register_family::<Structural>().unwrap();
    app.register_family::<Sequence>().unwrap();
    app.register_family::<Activity>().unwrap();
    app.register_family::<StateMachine>().unwrap();
    app.register_family::<Timing>().unwrap();
    app.register_family::<Class>().unwrap();
    app.register_family::<Object>().unwrap();
    app.register_family::<UseCase>().unwrap();
    app.register_family::<Deployment>().unwrap();
    app.register_pipeline(structural_pipeline(font.clone()))
        .unwrap();
    app.register_pipeline(sequence_pipeline(font.clone()))
        .unwrap();
    app.register_data_pipelines(font.clone()).unwrap();
    app.register_pipeline(activity_pipeline(font.clone()))
        .unwrap();
    app.register_uml_renderers(font).unwrap();
    app.register_exporter("svg", Svg);
    app.register_exporter("png", Png::default());
    app
}

pub fn syntax_summary(block: &Block, dialect: Option<Dialect>) -> Option<String> {
    if block.model::<Files>().is_some() {
        return Some("FILES\n(Files)\n".to_owned());
    }
    if block.model::<StructuredData>().is_some() {
        let name = if dialect == Some(Dialect::Yaml) {
            "Yaml"
        } else {
            "Json"
        };
        return Some(format!("OTHER\n({name})\n"));
    }
    if let Some(model) = block.model::<Sequence>() {
        return Some(format!(
            "SEQUENCE\n({} participants)\n",
            model.participants.len()
        ));
    }
    if block.model::<Activity>().is_some() {
        return Some("ACTIVITY\n".to_owned());
    }
    if block.model::<StateMachine>().is_some() {
        return Some("STATE\n".to_owned());
    }
    if block.model::<Timing>().is_some() {
        return Some("TIMING\n".to_owned());
    }
    if let Some(model) = block.model::<Class>() {
        return Some(entity_summary("CLASS", model.graph().elements().len()));
    }
    if let Some(model) = block.model::<Object>() {
        return Some(entity_summary("CLASS", model.graph().elements().len()));
    }
    if let Some(model) = block.model::<UseCase>() {
        let entities = model
            .graph()
            .elements()
            .iter()
            .filter(|element| {
                element.kind != diagrs::structural::uml::use_case::ElementKind::Boundary
            })
            .count();
        return Some(entity_summary("DESCRIPTION", entities));
    }
    if let Some(model) = block.model::<Deployment>() {
        let elements = model.graph().elements();
        let containers: std::collections::HashSet<_> = elements
            .iter()
            .filter_map(|element| element.parent)
            .collect();
        return Some(entity_summary(
            "DESCRIPTION",
            elements.len() - containers.len(),
        ));
    }
    block.model::<Structural>().map(|model| {
        let entities = model
            .elements()
            .iter()
            .filter(|element| !matches!(element.kind, ElementKind::Package | ElementKind::Port(_)))
            .count();
        entity_summary("DESCRIPTION", entities)
    })
}

fn entity_summary(kind: &str, count: usize) -> String {
    format!("{kind}\n({count} entities)\n")
}

pub fn render(app: &Application, block: &Block, format: Format) -> io::Result<Vec<u8>> {
    let prepared = app
        .prepare(block, RenderOptions::default())
        .map_err(|err| {
            io::Error::other(format!(
                "rendering failed for {} at byte {}: {:?}",
                err.source.path().display(),
                err.source.bytes().start,
                err.kind
            ))
        })?;
    if let Some(warning) = prepared.automatic_fallback() {
        let source = warning
            .origin
            .as_ref()
            .map_or_else(|| block.source(), |origin| origin.location());
        eprintln!(
            "{} at byte {}: warning: {}",
            source.path().display(),
            source.bytes().start,
            warning.message
        );
    }
    export(app, &prepared.scene, format)
}

pub fn message_image(
    app: &Application,
    font: &Font,
    message: &str,
    format: Format,
) -> io::Result<Vec<u8>> {
    let text = font.measure(message, 14.0, 600.0);
    let margin = 12.0;
    let scene = Scene {
        size: Size {
            width: text.size.width.max(1.0) + margin * 2.0,
            height: text.size.height.max(1.0) + margin * 2.0,
        },
        items: vec![Item {
            occurrence: None,
            paint: Paint::Text {
                origin: Point {
                    x: margin,
                    y: margin,
                },
                text,
                fill: Color::BLACK,
            },
        }],
        ..Scene::default()
    };
    export(app, &scene, format)
}

fn export(app: &Application, scene: &Scene, format: Format) -> io::Result<Vec<u8>> {
    app.export(scene, format.extension(), &ExportOptions::default())
        .map(|artifact| artifact.bytes)
        .map_err(io::Error::other)
}

pub fn unclassified(block: &Block) -> bool {
    matches!(
        block.diagnostics(),
        [diagnostic] if block.family_key().is_none()
            && diagnostic.kind == DiagnosticKind::Unrecognized
            && diagnostic.source.as_ref() == Some(block.source())
    )
}

pub fn syntax_problem(block: &Block) -> Result<&Diagnostic, &Diagnostic> {
    let diagnostics = block.diagnostics();
    if unclassified(block) {
        return Err(&diagnostics[0]);
    }
    // A recovery diagnostic about family inference can precede the actual
    // command or permission problem in the same block.
    if let Some(problem) = diagnostics.iter().find(|diag| {
        !matches!(
            diag.kind,
            DiagnosticKind::Syntax | DiagnosticKind::Unrecognized
        )
    }) {
        return Err(problem);
    }
    Ok(diagnostics
        .iter()
        .find(|diag| diag.kind == DiagnosticKind::Syntax)
        .or_else(|| diagnostics.last())
        .expect("only called for a rejected block"))
}

pub fn location(
    source: &SourceFile,
    resolver: &Resolver,
    diagnostic: &Diagnostic,
    line_offset: usize,
) -> String {
    let Some(span) = &diagnostic.source else {
        return source.path().display().to_string();
    };
    let line = if source.path() == span.path() {
        line_at(source, span.bytes().start).map(|line| line + line_offset)
    } else {
        resolver.line(span)
    };
    match line {
        Some(line) => format!("{}:{}", span.path().display(), line + 1),
        None => format!("{} (byte {})", span.path().display(), span.bytes().start),
    }
}

pub fn error_image_text(source: &SourceFile, diagnostic: &Diagnostic, record: &str) -> String {
    let snippet = diagnostic
        .source
        .as_ref()
        .and_then(|span| source.slice(span))
        .and_then(|text| text.lines().next())
        .filter(|text| !text.is_empty());
    let record = record.trim_end();
    match snippet {
        Some(snippet) => format!("{snippet}\n{record}"),
        None => record.to_owned(),
    }
}

pub fn record(source: &SourceFile, block: &Block, diagnostic: &Diagnostic) -> (String, usize) {
    let opening = line_at(source, block.source().bytes().start).unwrap_or_default();
    let line = diagnostic
        .source
        .as_ref()
        .filter(|span| span.path() == source.path())
        .and_then(|span| line_at(source, span.bytes().start))
        .unwrap_or(opening + 1);
    let message = match block.family_key() {
        Some(Sequence::KEY) => "Syntax Error? (Assumed diagram type: sequence)",
        Some(Structural::KEY) => "Syntax Error? (Assumed diagram type: component)",
        Some(Files::KEY | StructuredData::KEY) => &diagnostic.message,
        _ => "Syntax Error?",
    };
    let relative = line.saturating_sub(opening).max(1);
    (format!("ERROR\n{relative}\n{message}\n"), line + 1)
}
