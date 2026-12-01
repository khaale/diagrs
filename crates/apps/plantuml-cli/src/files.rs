use std::{
    collections::{HashMap, HashSet},
    ffi::{OsStr, OsString},
    fs,
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex},
};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use diagrs::{
    plantuml::{
        BundledLibraries, Dialect, Document, ExpansionLimits, IncludeResolver, ResourceError,
        ResourceRequest, ResourceTarget,
    },
    SourceFile, SourceSpan,
};
use glob::{glob_with, MatchOptions};

pub fn discover(operands: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for operand in operands {
        let pattern = operand.to_str().filter(|text| text.contains(['*', '?']));
        let mut selected = if let Some(pattern) = pattern {
            let pattern = pattern.replace('[', "[[]");
            let pattern = if pattern.ends_with("**") {
                format!("{pattern}/*")
            } else {
                pattern
            };
            let options = MatchOptions {
                case_sensitive: false,
                require_literal_separator: true,
                require_literal_leading_dot: false,
            };
            glob_with(&pattern, options)
                .map_err(|error| format!("{}: {error}", operand.display()))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?
                .into_iter()
                .filter(|path| path.is_file())
                .collect()
        } else if operand.is_dir() {
            let entries = fs::read_dir(operand)
                .and_then(|entries| {
                    entries
                        .map(|entry| entry.map(|entry| entry.path()))
                        .collect::<io::Result<Vec<_>>>()
                })
                .map_err(|error| format!("{}: {error}", operand.display()))?;
            entries
                .into_iter()
                .filter(|path| path.is_file() && directory_extension(path))
                .collect()
        } else if operand.is_file() {
            vec![operand.clone()]
        } else {
            Vec::new()
        };
        selected.sort();
        files.extend(selected);
    }
    Ok(files)
}

fn directory_extension(path: &Path) -> bool {
    path.extension().and_then(OsStr::to_str).is_some_and(|ext| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "txt"
                | "tex"
                | "java"
                | "htm"
                | "html"
                | "c"
                | "h"
                | "cpp"
                | "apt"
                | "pu"
                | "puml"
                | "hpp"
                | "hh"
        )
    })
}

#[derive(Clone)]
pub struct Resolver {
    root: PathBuf,
    sources: Arc<Mutex<HashMap<PathBuf, SourceFile>>>,
}

impl Resolver {
    pub fn new(base: &Path) -> io::Result<Self> {
        Ok(Self {
            root: base.canonicalize()?,
            sources: Arc::default(),
        })
    }

    pub fn line(&self, span: &SourceSpan) -> Option<usize> {
        let sources = self.sources.lock().unwrap();
        line_at(sources.get(span.path())?, span.bytes().start)
    }
}

impl IncludeResolver for Resolver {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        match request.target {
            ResourceTarget::BundledLibrary(_) => {
                let source = BundledLibraries.resolve_resource(request)?;
                self.sources
                    .lock()
                    .unwrap()
                    .insert(source.path().to_path_buf(), source.clone());
                Ok(source)
            }
            // A frontend grant lets the request reach this host resolver.
            // The shim has no configured remote destinations or transport.
            ResourceTarget::Url(_) => Err(ResourceError::Denied),
            ResourceTarget::LocalFile(relative) => {
                let base = request.site.path().parent().ok_or(ResourceError::Denied)?;
                let target = base
                    .join(relative)
                    .canonicalize()
                    .map_err(|_| ResourceError::NotFound)?;
                if !target.starts_with(&self.root) || !target.is_file() {
                    return Err(ResourceError::Denied);
                }
                let mut sources = self.sources.lock().unwrap();
                if let Some(source) = sources.get(&target) {
                    return Ok(source.clone());
                }
                // The frontend owns expansion budgets. Bound the raw read too so a
                // single include cannot allocate an arbitrarily large snapshot.
                let mut text = String::new();
                fs::File::open(&target)
                    .and_then(|file| {
                        file.take(ExpansionLimits::default().max_output_bytes as u64 + 1)
                            .read_to_string(&mut text)
                    })
                    .map_err(|_| ResourceError::NotFound)?;
                if text.len() > ExpansionLimits::default().max_output_bytes {
                    return Err(ResourceError::Denied);
                }
                let source = SourceFile::new(&target, without_bom(text));
                sources.insert(target, source.clone());
                Ok(source)
            }
        }
    }
}

pub fn without_bom(mut text: String) -> String {
    if text.starts_with('\u{feff}') {
        text.drain(..'\u{feff}'.len_utf8());
    }
    text
}

pub fn line_at(source: &SourceFile, offset: usize) -> Option<usize> {
    source
        .text()
        .get(..offset)
        .map(|prefix| prefix.bytes().filter(|byte| *byte == b'\n').count())
}

/// Recognize a foreign diagram opener with the frontend's comment and
/// delimiter rules. The projected document is used only for discovery.
pub fn other_diagram(source: &SourceFile) -> Option<(usize, &str)> {
    let text = source.text();
    let mut projection = String::new();
    let mut candidates = Vec::new();
    let mut offset = 0;
    let mut copied = 0;
    for (line, raw) in text.split_inclusive('\n').enumerate() {
        let trimmed = raw.trim_start();
        if let Some(marker) = trimmed.split_whitespace().next().filter(|token| {
            token.strip_prefix("@start").is_some_and(|kind| {
                !kind.is_empty()
                    && supported_dialect(token).is_none()
                    && kind.bytes().all(|byte| byte.is_ascii_alphanumeric())
            })
        }) {
            let start = offset + raw.len() - trimmed.len();
            projection.push_str(&text[copied..start]);
            candidates.push((projection.len(), line + 1, marker));
            projection.push_str("@startuml");
            copied = start + marker.len();
        }
        offset += raw.len();
    }
    if candidates.is_empty() {
        return None;
    }
    projection.push_str(&text[copied..]);
    let projected_source = SourceFile::new(source.path(), projection);
    Document::scan(&projected_source)
        .blocks()
        .iter()
        .find_map(|block| {
            let position = block.span.bytes().start;
            candidates
                .binary_search_by_key(&position, |(start, _, _)| *start)
                .ok()
                .map(|index| {
                    let (_, line, marker) = candidates[index];
                    (line, marker)
                })
        })
}

fn supported_dialect(marker: &str) -> Option<Dialect> {
    Dialect::from_opening(marker).filter(|dialect| *dialect != Dialect::Creole)
}

pub fn authored_name(opening: &str) -> Option<&str> {
    let first = opening.lines().next()?;
    let marker = first.split_whitespace().next()?;
    supported_dialect(marker)?;
    let name = first[marker.len()..].trim();
    let name = name
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(name);
    (!name.is_empty()).then_some(name)
}

pub fn default_name(input: &Path, index: usize, extension: &str) -> PathBuf {
    let filename = input.file_name().unwrap_or_else(|| OsStr::new("diagram"));
    let mut name = OsString::from(filename.to_str().map_or(filename, |text| {
        OsStr::new(word_suffix(text).map_or(text, |(stem, _)| stem))
    }));
    if index > 0 {
        name.push(format!("_{index:03}"));
    }
    name.push(".");
    name.push(extension);
    name.into()
}

pub fn named_output(name: &str, extension: &str) -> PathBuf {
    let name = Path::new(name);
    let Some(filename) = name.file_name().and_then(OsStr::to_str) else {
        return name.to_path_buf();
    };
    // Java removes a three-character extension from an authored name
    // before applying its regular output suffix replacement.
    let suggested = match word_suffix(filename) {
        Some((stem, suffix)) if suffix.len() == 3 => stem,
        _ => filename,
    };
    let stem = word_suffix(suggested).map_or(suggested, |(stem, _)| stem);
    name.with_file_name(format!("{stem}.{extension}"))
}

fn word_suffix(name: &str) -> Option<(&str, &str)> {
    let (stem, suffix) = name.rsplit_once('.')?;
    (!suffix.is_empty()
        && suffix
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'))
    .then_some((stem, suffix))
}

pub fn write_output(
    root: &Path,
    name: &Path,
    input_paths: &HashSet<PathBuf>,
    bytes: &[u8],
) -> io::Result<()> {
    // All filenames stay below the caller's output directory. Refuse existing
    // symlinks and collisions with the input batch before opening an output.
    if name.file_name().is_none() {
        return Err(io::Error::other("missing diagram filename"));
    }
    let mut checked = root.to_path_buf();
    for component in name.components() {
        match component {
            Component::CurDir => continue,
            Component::Normal(segment) => checked.push(segment),
            _ => {
                return Err(io::Error::other(
                    "diagram filename must stay inside the output directory",
                ))
            }
        }
        if checked.is_symlink() {
            return Err(io::Error::other("diagram filename crosses a symbolic link"));
        }
    }
    let path = root.join(name);
    if path
        .canonicalize()
        .is_ok_and(|resolved| input_paths.contains(&resolved))
    {
        return Err(io::Error::other("output would overwrite an input file"));
    }
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;

    // Replacing a directory entry keeps any hard-linked input intact and
    // leaves a previous artifact untouched if encoding or writing fails.
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    let old_permissions = match fs::metadata(&path) {
        Ok(metadata) => Some(fs::Permissions::from_mode(
            metadata.permissions().mode() & 0o777,
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    #[cfg(unix)]
    builder.permissions(
        old_permissions
            .clone()
            .unwrap_or_else(|| fs::Permissions::from_mode(0o666)),
    );
    let mut temporary = builder.tempfile_in(parent)?;
    temporary.write_all(bytes)?;
    #[cfg(unix)]
    if let Some(permissions) = old_permissions {
        // The umask can narrow the temporary file's permissions at creation.
        temporary.as_file().set_permissions(permissions)?;
    }
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}
