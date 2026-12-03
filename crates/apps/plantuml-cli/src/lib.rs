mod app;
mod args;
mod files;

use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use diagrs::{
    graphics::Font,
    plantuml::{Dialect, Document, InputOptions, NOTATION},
    Application, Block, DiagnosticKind, SourceFile,
};

use crate::{
    args::{Command, Options},
    files::Resolver,
};

const NO_FILE: u8 = 50;
const NO_DIAGRAM: u8 = 100;
const SYNTAX_ERROR: u8 = 200;

pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let code = match args::parse(args) {
        Ok(Command::Help) => display(args::HELP),
        Ok(Command::Version) => display(concat!(
            "plantuml (diagrs ",
            env!("CARGO_PKG_VERSION"),
            ") — PlantUML compatibility target 1.2026.2 (bb8550d)\n"
        )),
        Ok(Command::Run(options)) => {
            let mut stdout = io::stdout().lock();
            let result = if options.syntax || options.pipe {
                stdin_mode(&options, &mut stdout)
            } else {
                Ok(file_mode(&options))
            };
            finish(result.and_then(|code| stdout.flush().map(|()| code)))
        }
        Err(error) => {
            eprintln!("{}", error.message);
            error.code
        }
    };
    ExitCode::from(code)
}

fn display(text: &str) -> u8 {
    finish(io::stdout().write_all(text.as_bytes()).map(|()| 0))
}

fn finish(result: io::Result<u8>) -> u8 {
    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("plantuml: {error}");
            1
        }
    }
}

fn stdin_mode(options: &Options, stdout: &mut impl Write) -> io::Result<u8> {
    let path = env::current_dir()?.join("<stdin>");
    let resolver = Resolver::new(
        path.parent().expect("stdin has a base directory"),
        &options.url_origins,
    )?;
    let font = app::font();
    let application = app::application(&font, options.permissions, resolver.clone());
    let mut input = io::stdin().lock();
    let mut buffer = String::new();
    let mut line_offset = 0;
    let mut seen = false;
    let mut failed = false;
    let mut unavailable = false;
    let mut yaml_redundant_end = false;

    // Both upstream stdin modes deliver each explicit block before EOF.
    // Ask the frontend's document scanner to distinguish closing delimiters
    // from comments. Each delivered block is a separate analysis request.
    loop {
        let start = buffer.len();
        if input.read_line(&mut buffer)? == 0 {
            break;
        }
        let line = &buffer[start..];
        let tag = line.split_whitespace().next();
        // The YAML block has already been delivered. Its optional second
        // close belongs to that block, even across a pipe flush.
        if yaml_redundant_end && tag == Some("@endyaml") {
            yaml_redundant_end = false;
            line_offset += buffer.lines().count();
            buffer.clear();
            continue;
        }
        if tag.is_some_and(|tag| !tag.starts_with('\'')) {
            yaml_redundant_end = false;
        }
        let legacy_yaml_close = tag == Some("@enduml");
        let possible_end = ["@enduml", "@endfiles", "@endjson", "@endyaml"]
            .into_iter()
            .any(|tag| line.contains(tag));
        if !seen && start == 0 {
            buffer = files::without_bom(buffer);
        }
        if !possible_end {
            continue;
        }
        let source = SourceFile::new(&path, buffer.as_str());
        let doc = Document::scan_prefix(&source);
        if let Some(last) = doc.blocks().last().filter(|last| last.is_closed()) {
            yaml_redundant_end = legacy_yaml_close && last.dialect == Dialect::Yaml;
            unavailable |= report_unsupported(&source, line_offset);
            failed |= process_stdin(
                &source,
                &application,
                &resolver,
                &font,
                options,
                stdout,
                line_offset,
            )?;
            stdout.flush()?;
            seen = true;
            line_offset += buffer.lines().count();
            buffer.clear();
        }
    }

    if !buffer.trim().is_empty() {
        let source = SourceFile::new(&path, buffer);
        // Text outside explicit blocks is immaterial once the stream has
        // produced a diagram. A final unterminated block is evaluated at EOF.
        let other_diagram = report_unsupported(&source, line_offset);
        unavailable |= other_diagram;
        if !Document::scan(&source).blocks().is_empty() || (!seen && !other_diagram) {
            let source = prepare_stdin(source);
            failed |= process_stdin(
                &source,
                &application,
                &resolver,
                &font,
                options,
                stdout,
                line_offset,
            )?;
            seen = true;
        }
    }

    Ok(if unavailable {
        1
    } else if failed {
        SYNTAX_ERROR
    } else if seen {
        0
    } else {
        NO_FILE
    })
}

fn process_stdin(
    source: &SourceFile,
    application: &Application,
    resolver: &Resolver,
    font: &Font,
    options: &Options,
    stdout: &mut impl Write,
    line_offset: usize,
) -> io::Result<bool> {
    resolver.clear_url_sources();
    let blocks = match application.analyze(NOTATION, source) {
        Ok(blocks) => blocks,
        Err(problem) => {
            eprintln!(
                "{}: {}",
                app::location(source, resolver, &problem, line_offset),
                problem.message
            );
            return Ok(true);
        }
    };

    let mut failed = false;
    let document = Document::scan(source);
    for (index, block) in blocks.into_iter().enumerate() {
        let empty = empty_block(&document, index, &block, resolver, options);
        if empty || block.validate_strict().is_ok() {
            if options.syntax {
                let summary = if empty {
                    "OTHER\n(Empty)\n".into()
                } else {
                    app::syntax_summary(
                        &block,
                        document.blocks().get(index).map(|block| block.dialect),
                    )
                    .ok_or_else(|| io::Error::other("missing syntax summary"))?
                };
                stdout.write_all(summary.as_bytes())?;
            } else {
                let bytes = if empty {
                    app::message_image(application, font, "(Empty)", options.format)?
                } else {
                    app::render(application, &block, options.format)?
                };
                stdout.write_all(&bytes)?;
            }
            continue;
        }

        failed = true;
        match app::syntax_problem(&block) {
            Ok(problem) => {
                let (record, _) = app::record(source, &block, problem);
                if options.syntax {
                    stdout.write_all(record.as_bytes())?;
                } else {
                    eprint!("{record}");
                    let message = app::error_image_text(source, problem, &record);
                    let bytes = app::message_image(application, font, &message, options.format)?;
                    stdout.write_all(&bytes)?;
                }
            }
            Err(problem) => {
                eprintln!(
                    "{}: {}",
                    app::location(source, resolver, problem, line_offset),
                    problem.message
                );
            }
        }
    }
    Ok(failed)
}

fn prepare_stdin(source: SourceFile) -> SourceFile {
    let path = source.path();
    let doc = Document::scan(&source);
    match doc.blocks().last() {
        None if doc.diagnostics().is_empty() => SourceFile::new(
            path,
            format!("@startuml\n{}\n@enduml\n", source.text().trim()),
        ),
        Some(last) if !last.is_closed() => SourceFile::new(
            path,
            format!("{}\n{}\n", source.text(), last.dialect.closing()),
        ),
        _ => source,
    }
}

#[derive(Default)]
struct Batch {
    diagrams: bool,
    invalid: bool,
    failed: bool,
}

impl Batch {
    fn status(&self) -> u8 {
        if self.invalid {
            eprintln!("Some diagram description contains errors");
        }
        if self.failed {
            1
        } else if self.invalid {
            SYNTAX_ERROR
        } else if self.diagrams {
            0
        } else {
            eprintln!("No diagram found");
            NO_DIAGRAM
        }
    }
}

fn file_mode(options: &Options) -> u8 {
    let files = match files::discover(&options.operands) {
        Ok(files) => files,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    if files.is_empty() {
        eprintln!("No file found");
        return NO_FILE;
    }

    let font = app::font();
    let mut batch = Batch::default();
    let input_paths = files
        .iter()
        .filter_map(|path| path.canonicalize().ok())
        .collect();
    for path in files {
        if let Err(error) = process_file(&path, &input_paths, options, &font, &mut batch) {
            eprintln!("{}: {error}", path.display());
            batch.failed = true;
        }
    }
    batch.status()
}

fn process_file(
    path: &Path,
    input_paths: &HashSet<PathBuf>,
    options: &Options,
    font: &Font,
    batch: &mut Batch,
) -> io::Result<()> {
    let absolute = std::path::absolute(path)?;
    let base = absolute
        .parent()
        .ok_or_else(|| io::Error::other("input has no parent directory"))?;
    let resolver = Resolver::new(base, &options.url_origins)?;
    let source = SourceFile::new(&absolute, files::without_bom(fs::read_to_string(path)?));
    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let output_root = options
        .output_dir
        .as_ref()
        .map_or_else(|| parent.to_path_buf(), |dir| parent.join(dir));
    if options.output_dir.is_some() {
        fs::create_dir_all(&output_root)?;
    }
    let application = app::application(font, options.permissions, resolver.clone());
    let unavailable = report_unsupported(&source, 0);
    batch.failed |= unavailable;
    let blocks = match application.analyze(NOTATION, &source) {
        Ok(blocks) => blocks,
        Err(problem) if problem.kind == DiagnosticKind::Unrecognized => Vec::new(),
        Err(problem) => {
            eprintln!(
                "{}: {}",
                app::location(&source, &resolver, &problem, 0),
                problem.message
            );
            batch.invalid = true;
            return Ok(());
        }
    };

    let mut index = 0;
    let mut found = false;
    let mut reported_syntax = false;
    let document = Document::scan(&source);
    for (block_index, block) in blocks.into_iter().enumerate() {
        if document
            .blocks()
            .get(block_index)
            .is_some_and(|block| !block.is_closed())
        {
            continue;
        }
        found = true;
        batch.diagrams = true;
        let name = (!options.ignore_names)
            .then(|| source.slice(block.source()).and_then(files::authored_name))
            .flatten();
        let extension = options.format.extension();
        let output_name = if let Some(name) = name {
            files::named_output(name, extension)
        } else {
            let name = files::default_name(path, index, extension);
            index += 1;
            name
        };

        let empty = empty_block(&document, block_index, &block, &resolver, options);
        let mut error_record = None;
        if !empty && block.validate_strict().is_err() {
            batch.invalid = true;
            match app::syntax_problem(&block) {
                Ok(problem) => {
                    let (record, line) = app::record(&source, &block, problem);
                    if !options.check_only && !reported_syntax {
                        eprintln!("Error line {line} in file: {}", path.display());
                        reported_syntax = true;
                    }
                    error_record = Some(app::error_image_text(&source, problem, &record));
                }
                Err(problem) => {
                    eprintln!(
                        "{}: {}",
                        app::location(&source, &resolver, problem, 0),
                        problem.message
                    );
                    continue;
                }
            }
        }
        if options.check_only || (error_record.is_some() && options.no_error_image) {
            continue;
        }

        let bytes = if let Some(record) = error_record.as_deref() {
            app::message_image(&application, font, record.trim_end(), options.format)
        } else if empty {
            app::message_image(&application, font, "(Empty)", options.format)
        } else {
            app::render(&application, &block, options.format)
        };

        if let Err(error) = bytes
            .and_then(|bytes| files::write_output(&output_root, &output_name, input_paths, &bytes))
        {
            eprintln!("{}: {error}", output_root.join(output_name).display());
            batch.failed = true;
        }
    }
    if !found && !options.check_only && !unavailable {
        eprintln!("Warning: no image in {}", path.display());
    }
    Ok(())
}

fn empty_block(
    document: &Document,
    index: usize,
    block: &Block,
    resolver: &Resolver,
    options: &Options,
) -> bool {
    if !app::unclassified(block) {
        return false;
    }
    // A block without a family can still contain commands. Inspect the
    // frontend's expansion only for this ambiguous case. The resolver
    // reuses the already authorized source snapshots.
    let input = InputOptions {
        permissions: options.permissions,
        ..InputOptions::default()
    };
    document
        .expand_with_local_include_selection(index, resolver, input, app::LOCAL_INCLUDE_SELECTION)
        .is_some_and(|expanded| {
            expanded.text().text().trim().is_empty() && expanded.diagnostics().next().is_none()
        })
}

fn report_unsupported(source: &SourceFile, line_offset: usize) -> bool {
    if let Some((line, marker)) = files::other_diagram(source) {
        eprintln!(
            "{}:{}: unsupported diagram delimiter {marker}",
            source.path().display(),
            line_offset + line
        );
        true
    } else {
        false
    }
}
