mod args;
mod resources;

use std::{
    env,
    ffi::OsStr,
    fs,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

use clap::Parser;
use diagrs::{
    activity::Activity,
    data::{Files, StructuredData},
    graphics::{ExportOptions, Font},
    inspection::{SUPPORTED_VERSIONS, VERSION},
    plantuml::PlantUml,
    sequence::Sequence,
    state::StateMachine,
    structural::uml::{class::Class, deployment::Deployment, object::Object, use_case::UseCase},
    structural::Structural,
    timing::Timing,
    Application, Diagnostic, Family, RenderOptions, SourceFile, SourceSpan,
};
use serde_json::json;

use args::{Cli, Command, Format, Input, Notation};
use resources::{read_input, Resources, STDIN};

const FONT: &[u8] = include_bytes!("../assets/GolosText.ttf");

fn main() -> ExitCode {
    let mut args = env::args_os();
    let program = args.next().expect("program name");
    match Path::new(&program).file_stem().and_then(OsStr::to_str) {
        Some("plantuml") => return diagrs_plantuml_cli::run(args),
        Some("mmdc") => return diagrs_mermaid_cli::run(args),
        _ => {}
    }
    let first = args.next();
    match first.as_deref().and_then(OsStr::to_str) {
        Some("plantuml") => return diagrs_plantuml_cli::run(args),
        Some("mmdc") => return diagrs_mermaid_cli::run(args),
        _ => {}
    }
    let cli = Cli::parse_from(std::iter::once(program).chain(first).chain(args));
    match run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            if let Some(message) = failure.message {
                eprintln!("diagrs: {message}");
            }
            ExitCode::from(failure.code)
        }
    }
}

fn run(command: Command) -> Result<(), Failure> {
    match command {
        Command::Check(input) => {
            let (app, notation, source) = analysis(input)?;
            let blocks = app
                .analyze(notation, &source)
                .map_err(Failure::diagnostic)?;
            let mut failed = false;
            for block in blocks {
                if let Err(diagnostics) = block.validate_strict() {
                    failed = true;
                    for diagnostic in diagnostics {
                        eprintln!("{}", diagnostic_message(diagnostic));
                    }
                }
            }
            if failed {
                return Err(Failure {
                    code: 1,
                    message: None,
                });
            }
            Ok(())
        }
        Command::Inspect {
            view,
            schema_version,
            input,
        } => {
            let (app, notation, source) = analysis(input)?;
            let result = app
                .inspect_versioned(notation, &source, view.into(), schema_version.into())
                .map_err(Failure::diagnostic)?;
            write_json(&result)
        }
        Command::Render {
            input,
            block,
            layout,
            format,
            output,
        } => {
            let (mut app, notation, source) = analysis(input)?;
            let blocks = app
                .analyze(notation, &source)
                .map_err(Failure::diagnostic)?;
            let selected = match block {
                None if blocks.len() == 1 => &blocks[0],
                None => {
                    return Err(Failure::usage(format!(
                        "expected --block to select one of {} blocks",
                        blocks.len()
                    )))
                }
                Some(id) => blocks.get(id.get() - 1).ok_or_else(|| {
                    Failure::usage(format!("block {id} is outside 1..={}", blocks.len()))
                })?,
            };
            if let Err(diagnostics) = selected.validate_strict() {
                for diagnostic in diagnostics {
                    eprintln!("{}", diagnostic_message(diagnostic));
                }
                return Err(Failure {
                    code: 1,
                    message: None,
                });
            }

            let font = Font::new(FONT).map_err(Failure::pipeline)?;
            app.register_pipeline(diagrs::structural_pipeline(font.clone()))
                .map_err(Failure::pipeline)?;
            app.register_pipeline(diagrs::sequence_pipeline(font.clone()))
                .map_err(Failure::pipeline)?;
            app.register_data_pipelines(font.clone())
                .map_err(Failure::pipeline)?;
            app.register_uml_renderers(&font)
                .map_err(Failure::pipeline)?;
            app.register_pipeline(diagrs::activity_pipeline(font))
                .map_err(Failure::pipeline)?;
            app.register_exporter(Format::Svg.key(), diagrs::svg::Svg);
            app.register_exporter(Format::Png.key(), diagrs::png::Png::default());

            let prepared = app
                .prepare(
                    selected,
                    RenderOptions {
                        engine: layout.as_deref(),
                        ..Default::default()
                    },
                )
                .map_err(|error| {
                    Failure::pipeline(format!(
                        "{}: layout for {} failed ({:?})",
                        location(&error.source),
                        error.family.unwrap_or("unresolved family"),
                        error.kind,
                    ))
                })?;
            let artifact = app
                .export(&prepared.scene, format.key(), &ExportOptions::default())
                .map_err(|error| Failure::pipeline(error.to_string()))?;
            for warning in prepared.warnings {
                let span = warning
                    .origin
                    .as_ref()
                    .map_or_else(|| selected.source(), |origin| origin.location());
                eprintln!("{}: warning: {}", location(span), warning.message);
            }
            write_artifact(&artifact.bytes, output.as_deref())
        }
        Command::Capabilities => write_json(&json!({
            "version": env!("CARGO_PKG_VERSION"),
            "inspection_schema_version": VERSION,
            "inspection_schema_versions": SUPPORTED_VERSIONS,
            "notations": [Notation::PlantUml.key()],
            "families": [
                Structural::KEY, Sequence::KEY, Activity::KEY, StateMachine::KEY, Timing::KEY,
                Class::KEY, Object::KEY, UseCase::KEY, Deployment::KEY, Files::KEY, StructuredData::KEY,
            ],
            "layouts": {
                Structural::KEY: structural_engines(), Sequence::KEY: ["sequence"], Activity::KEY: ["activity"],
                Files::KEY: ["outline"], StructuredData::KEY: ["outline"],
                Class::KEY: structural_engines(), Object::KEY: structural_engines(),
                UseCase::KEY: structural_engines(), Deployment::KEY: structural_engines(),
                StateMachine::KEY: state_engines(), Timing::KEY: ["timing"],
            },
            "exporters": [Format::Svg.key(), Format::Png.key()],
        })),
    }
}

fn structural_engines() -> &'static [&'static str] {
    &[
        "elk",
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        "graphviz",
        "graphviz-rust",
        #[cfg(all(feature = "tala", not(target_arch = "wasm32")))]
        "tala",
    ]
}

fn state_engines() -> &'static [&'static str] {
    &[
        "elk",
        #[cfg(all(feature = "tala", not(target_arch = "wasm32")))]
        "tala",
    ]
}

fn analysis(input: Input) -> Result<(Application, &'static str, SourceFile), Failure> {
    let (resources, options) = Resources::configure(input.grants)?;
    let source = read_input(&input.path)?;
    let notation = input.notation.key();
    let mut app = Application::new();
    app.register_frontend(notation, PlantUml::with_options(resources, options));
    app.register_family::<Structural>()
        .map_err(Failure::pipeline)?;
    app.register_family::<Sequence>()
        .map_err(Failure::pipeline)?;
    app.register_family::<Activity>()
        .map_err(Failure::pipeline)?;
    app.register_family::<StateMachine>()
        .map_err(Failure::pipeline)?;
    app.register_data_families().map_err(Failure::pipeline)?;
    app.register_family::<Timing>().map_err(Failure::pipeline)?;
    app.register_family::<Class>().map_err(Failure::pipeline)?;
    app.register_family::<Object>().map_err(Failure::pipeline)?;
    app.register_family::<UseCase>()
        .map_err(Failure::pipeline)?;
    app.register_family::<Deployment>()
        .map_err(Failure::pipeline)?;
    Ok((app, notation, source))
}

fn diagnostic_message(diagnostic: &Diagnostic) -> String {
    let message = format!("{:?}: {}", diagnostic.kind, diagnostic.message);
    match &diagnostic.source {
        Some(span) => format!("{}: {message}", location(span)),
        None => message,
    }
}

fn location(span: &SourceSpan) -> String {
    let range = span.bytes();
    format!("{}:{}..{}", span.path().display(), range.start, range.end)
}

fn write_json(value: &impl serde::Serialize) -> Result<(), Failure> {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    serde_json::to_writer(&mut out, value)
        .map_err(|error| Failure::new(2, format!("write stdout: {error}")))?;
    out.write_all(b"\n")
        .and_then(|_| out.flush())
        .map_err(|error| Failure::io("write stdout", error))
}

fn write_artifact(bytes: &[u8], output: Option<&Path>) -> Result<(), Failure> {
    if let Some(path) = output.filter(|path| *path != Path::new(STDIN)) {
        return fs::write(path, bytes)
            .map_err(|error| Failure::io(format!("write {}", path.display()), error));
    }
    let mut out = io::stdout().lock();
    out.write_all(bytes)
        .and_then(|_| out.flush())
        .map_err(|error| Failure::io("write stdout", error))
}

pub(crate) struct Failure {
    code: u8,
    message: Option<String>,
}

impl Failure {
    fn new(code: u8, message: impl Into<String>) -> Self {
        Self {
            code,
            message: Some(message.into()),
        }
    }

    fn diagnostic(diagnostic: Diagnostic) -> Self {
        Self::new(1, diagnostic_message(&diagnostic))
    }

    pub(crate) fn usage(message: impl Into<String>) -> Self {
        Self::new(2, message)
    }

    pub(crate) fn io(action: impl std::fmt::Display, error: io::Error) -> Self {
        Self::new(2, format!("{action}: {error}"))
    }

    fn pipeline(message: impl Into<String>) -> Self {
        Self::new(3, message)
    }
}
