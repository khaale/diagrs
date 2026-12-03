use std::{ffi::OsString, path::PathBuf};

use diagrs::plantuml::InputPermissions;

pub const HELP: &str = "plantuml (diagrs) — command compatibility with PlantUML 1.2026.2
Usage: plantuml [options] [file|directory|glob]...
       plantuml [options] -pipe < input.puml
       plantuml -syntax < input.puml

  -h, -help, --help, --help-more     Show supported options
  -version, --version              Show the implementation and target release
  -tpng, --png                     Render PNG (default)
  -tsvg, --svg                     Render SVG
  -f, --format png|svg             Select the format
  -o, --output-dir DIR             Write files under DIR, relative to each input
                                   directory or as an absolute directory
  -charset, --charset UTF-8        Read UTF-8 (default)
  -p, -pipe, --pipe                 Render stdin to stdout
  -syntax                          Print syntax records for stdin
  -checkonly, --check-syntax        Check files without rendering
  -nometadata                      Suppress embedded source metadata (default)
  -noerror, --no-error-image        Suppress syntax error images in file mode
  --ignore-startuml-filename       Derive all output names from input filenames
  --diagrs-allow PERMISSION         Enable one input permission (repeatable)
  --diagrs-url-origin ORIGIN        Permit an HTTP(S) origin (repeatable)
  --                              End option parsing

Permissions (all off by default):
  local_files, bundled_libraries, urls, macros_and_procedures,
  functions_and_expressions, conditionals, loops

Local includes are confined to the input directory (cwd for stdin).
Bundled libraries and evaluation features depend on the frontend's capabilities.
URL includes and themes require both the urls permission and an allowed origin.
";

pub enum Command {
    Help,
    Version,
    Run(Options),
}

#[derive(Default)]
pub struct Options {
    pub pipe: bool,
    pub syntax: bool,
    pub check_only: bool,
    pub no_error_image: bool,
    pub ignore_names: bool,
    pub format: Format,
    pub output_dir: Option<PathBuf>,
    pub permissions: InputPermissions,
    pub url_origins: Vec<String>,
    pub operands: Vec<PathBuf>,
}

#[derive(Clone, Copy, Default)]
pub enum Format {
    #[default]
    Png,
    Svg,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Svg => "svg",
        }
    }
}

pub struct ArgumentError {
    pub code: u8,
    pub message: String,
}

impl ArgumentError {
    fn unsupported(message: String) -> Self {
        Self { code: 1, message }
    }
}

pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, ArgumentError> {
    let mut args = args.into_iter();
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        let Some(flag) = arg.to_str().filter(|s| s.starts_with('-') && *s != "-") else {
            options.operands.push(arg.into());
            continue;
        };
        let mut value = || {
            args.next().ok_or_else(|| ArgumentError {
                code: 50,
                message: "No file found".into(),
            })
        };
        match flag {
            "-h" | "-?" | "-help" | "--help" | "-h:more" | "-help:more" | "--help-more" => {
                return Ok(Command::Help);
            }
            "-version" | "--version" => return Ok(Command::Version),
            "-p" | "-pipe" | "--pipe" => options.pipe = true,
            "-syntax" => options.syntax = true,
            "-checkonly" | "--check-syntax" | "--syntax-check" => options.check_only = true,
            // Our exporters already omit embedded source metadata.
            "-nometadata" => {}
            "-noerror" | "--no-error-image" => options.no_error_image = true,
            "--ignore-startuml-filename" => options.ignore_names = true,
            "-tpng" | "-png" | "--png" => options.format = Format::Png,
            "-tsvg" | "-svg" | "--svg" => options.format = Format::Svg,
            "-f" | "--format" => {
                let name = value()?;
                options.format = match name.to_str() {
                    Some("png") => Format::Png,
                    Some("svg") => Format::Svg,
                    _ => {
                        return Err(ArgumentError::unsupported(format!(
                            "No exporter available for '{}'. Use png or svg.",
                            name.to_string_lossy()
                        )))
                    }
                };
            }
            "-o" | "-odir" | "-output" | "--output-dir" => {
                options.output_dir = Some(value()?.into());
            }
            "-charset" | "--charset" => {
                let charset = value()?;
                if !charset.to_string_lossy().eq_ignore_ascii_case("UTF-8") {
                    return Err(ArgumentError::unsupported(format!(
                        "Unsupported charset '{}'. Use UTF-8.",
                        charset.to_string_lossy()
                    )));
                }
            }
            "--diagrs-url-origin" => {
                let origin = value()?.into_string().map_err(|_| {
                    ArgumentError::unsupported("Expected a UTF-8 URL origin".into())
                })?;
                options.url_origins.push(origin);
            }
            "--diagrs-allow" => {
                let name = value()?;
                let permission = match name.to_str() {
                    Some("local_files") => &mut options.permissions.local_files,
                    Some("bundled_libraries") => &mut options.permissions.bundled_libraries,
                    Some("urls") => &mut options.permissions.urls,
                    Some("macros_and_procedures") => &mut options.permissions.macros_and_procedures,
                    Some("functions_and_expressions") => {
                        &mut options.permissions.functions_and_expressions
                    }
                    Some("conditionals") => &mut options.permissions.conditionals,
                    Some("loops") => &mut options.permissions.loops,
                    _ => {
                        return Err(ArgumentError::unsupported(format!(
                            "Unknown permission '{}'. See --help.",
                            name.to_string_lossy()
                        )))
                    }
                };
                *permission = true;
            }
            "--" => {
                options.operands.extend(args.map(PathBuf::from));
                break;
            }
            "-pdf" | "-eps" | "-txt" | "-utxt" | "-latex" | "-latex:nopreamble" | "-vdx"
            | "-html" | "-xmi" | "--pdf" | "--eps" | "--txt" | "--utxt" | "--latex"
            | "--latex-nopreamble" | "--html" | "--vdx" | "--xmi" | "--scxml" | "-preproc"
            | "--preproc" | "-cypher" | "--obfuscate" => {
                return Err(ArgumentError::unsupported(format!(
                    "No exporter available for {flag}. Use png or svg."
                )));
            }
            _ if flag.starts_with("-t")
                && !flag.starts_with("--")
                && matches!(
                    &flag[2..],
                    "pdf"
                        | "eps"
                        | "eps:text"
                        | "latex"
                        | "latex:nopreamble"
                        | "txt"
                        | "utxt"
                        | "html"
                        | "vdx"
                        | "scxml"
                        | "xmi"
                        | "preproc"
                ) =>
            {
                return Err(ArgumentError::unsupported(format!(
                    "No exporter available for {flag}. Use png or svg."
                )));
            }
            _ => {
                return Err(ArgumentError::unsupported(format!(
                    "Unsupported option {flag}. See --help."
                )))
            }
        }
    }
    if !options.url_origins.is_empty() && !options.permissions.urls {
        return Err(ArgumentError::unsupported(
            "--diagrs-url-origin requires --diagrs-allow urls".into(),
        ));
    }
    Ok(Command::Run(options))
}
