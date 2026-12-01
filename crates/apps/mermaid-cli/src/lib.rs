#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::Parser;
use diagrs::{
    graphics::{ExportOptions, Font},
    sequence::Sequence,
    sequence_pipeline,
    svg::Svg,
    Application, Diagnostic, RenderOptions, SourceFile,
};
use diagrs_mermaid::{Mermaid, NOTATION};

#[derive(Parser)]
#[command(name = "mmdc", version, about)]
struct Args {
    /// UTF-8 file containing a standalone Mermaid sequence diagram
    #[arg(short, long, value_name = "FILE")]
    input: PathBuf,
    /// Destination SVG file
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,
}

pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let args = Args::parse_from(std::iter::once(OsString::from("mmdc")).chain(args));
    match render_file(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn render_file(args: Args) -> Result<(), String> {
    if args.input == Path::new("-") {
        return Err("Input must be a named Mermaid sequence file".into());
    }
    let text = fs::read_to_string(&args.input)
        .map_err(|error| format!("Cannot read input \"{}\": {error}", args.input.display()))?;
    if args.output.extension() != Some(OsStr::new("svg")) {
        return Err("Output file must end with \".svg\"".into());
    }
    let directory = args
        .output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !directory.is_dir() {
        return Err(format!(
            "Output directory \"{}/\" doesn't exist",
            directory.display()
        ));
    }

    println!("Generating single mermaid chart");
    let source = SourceFile::new(args.input, text);
    let bytes = render_svg(&source)?;
    write_output(directory, &args.output, &bytes)
        .map_err(|error| format!("Cannot write output \"{}\": {error}", args.output.display()))
}

fn render_svg(source: &SourceFile) -> Result<Vec<u8>, String> {
    let mut app = Application::new();
    app.register_frontend(NOTATION, Mermaid);
    app.register_family::<Sequence>()
        .expect("unique sequence family");
    let font = Font::new(include_bytes!("../assets/GolosText.ttf").as_slice())
        .expect("bundled Golos Text font");
    app.register_pipeline(sequence_pipeline(font))
        .expect("unique sequence pipeline");
    app.register_exporter("svg", Svg);

    let blocks = app
        .analyze(NOTATION, source)
        .map_err(|diagnostic| located(source, &diagnostic))?;
    let [block] = blocks.as_slice() else {
        return Err("Expected exactly one Mermaid sequence diagram".into());
    };
    block.validate_strict().map_err(|diagnostics| {
        if diagnostics.is_empty() {
            return format!(
                "{}: incomplete Mermaid sequence diagram",
                source.path().display()
            );
        }
        diagnostics
            .iter()
            .map(|diagnostic| located(source, diagnostic))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let prepared = app
        .prepare(block, RenderOptions::default())
        .map_err(|error| {
            format!(
                "{} (byte {}): {:?}",
                error.source.path().display(),
                error.source.bytes().start,
                error.kind
            )
        })?;
    app.export(&prepared.scene, "svg", &ExportOptions::default())
        .map(|artifact| artifact.bytes)
        .map_err(|error| error.to_string())
}

fn located(source: &SourceFile, diagnostic: &Diagnostic) -> String {
    let prefix = diagnostic
        .source
        .as_ref()
        .and_then(|span| source.text().get(..span.bytes().start));
    let path = source.path().display();
    match prefix {
        Some(prefix) => {
            let line = prefix.bytes().filter(|&byte| byte == b'\n').count() + 1;
            format!("{path}:{line}: {}", diagnostic.message)
        }
        None => format!("{path}: {}", diagnostic.message),
    }
}

fn write_output(directory: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    #[cfg(unix)]
    let existing_permissions = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => Some(fs::Permissions::from_mode(
            metadata.permissions().mode() & 0o777,
        )),
        Ok(_) => None,
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    #[cfg(unix)]
    let mut file = tempfile::Builder::new()
        .permissions(
            existing_permissions
                .clone()
                .unwrap_or_else(|| fs::Permissions::from_mode(0o666)),
        )
        .tempfile_in(directory)?;
    #[cfg(not(unix))]
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(bytes)?;
    #[cfg(unix)]
    if let Some(permissions) = existing_permissions {
        // Creation applies the umask, so restore the existing file's mode on replacement.
        file.as_file().set_permissions(permissions)?;
    }
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plantuml_footbox_default_does_not_apply_to_mermaid() {
        let input = SourceFile::new("example.mmd", "sequenceDiagram\nAlice->>Bob: Hello\n");
        let svg = String::from_utf8(render_svg(&input).unwrap()).unwrap();
        assert_eq!(svg.matches("<title>Alice</title>").count(), 1);
        assert_eq!(svg.matches("<title>Bob</title>").count(), 1);
    }
}
