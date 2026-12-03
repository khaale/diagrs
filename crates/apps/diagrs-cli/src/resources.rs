use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use diagrs::{
    plantuml::{
        BundledLibraries, IncludeResolver, InputOptions, InputPermissions, ResourceError,
        ResourceRequest, ResourceTarget, UrlResourceError,
    },
    SourceFile,
};

use diagrs_plantuml_url::UrlResources;

use crate::{args::Grants, Failure};

pub(crate) const STDIN: &str = "-";
const STDIN_ID: &str = "<stdin>";

pub(crate) fn read_input(path: &Path) -> Result<SourceFile, Failure> {
    if path == Path::new(STDIN) {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| Failure::io("read stdin", error))?;
        return Ok(SourceFile::new(STDIN_ID, text));
    }
    let text = fs::read_to_string(path)
        .map_err(|error| Failure::io(format!("read {}", path.display()), error))?;
    Ok(SourceFile::new(path, text))
}

pub(crate) struct Resources {
    roots: Vec<Root>,
    urls: UrlResources,
}

struct Root {
    path: PathBuf,
    dir: Dir,
}

impl Resources {
    pub(crate) fn configure(grants: Grants) -> Result<(Self, InputOptions), Failure> {
        let roots = grants
            .allow_local
            .iter()
            .map(|path| {
                let dir = Dir::open_ambient_dir(path, ambient_authority())
                    .map_err(|error| Failure::io(format!("open root {}", path.display()), error))?;
                let path = path.canonicalize().map_err(|error| {
                    Failure::io(format!("resolve root {}", path.display()), error)
                })?;
                Ok(Root { path, dir })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let options = InputOptions {
            permissions: InputPermissions {
                local_files: !roots.is_empty(),
                bundled_libraries: grants.allow_bundled_libraries,
                urls: grants.allow_urls,
                macros_and_procedures: grants.allow_macros_and_procedures,
                functions_and_expressions: grants.allow_functions_and_expressions,
                conditionals: grants.allow_conditionals,
                loops: grants.allow_loops,
            },
            ..InputOptions::default()
        };
        let urls = UrlResources::new(&grants.allow_url_origin)
            .map_err(|error| Failure::io("configure URL origins", io::Error::other(error)))?;
        Ok((Self { roots, urls }, options))
    }

    fn local_path(
        &self,
        including: &Path,
        relative: &Path,
    ) -> Result<(&Dir, PathBuf, PathBuf), ResourceError> {
        // Bundled libraries have their own identities and resource scope.
        let identity = including.to_string_lossy();
        if identity.starts_with("<stdlib>/") {
            return Err(ResourceError::Denied);
        }
        let directory = including.parent().ok_or(ResourceError::Denied)?;
        let path = directory
            .join(relative)
            .canonicalize()
            .map_err(resource_error)?;
        let (root, relative) = self
            .roots
            .iter()
            .find_map(|root| path.strip_prefix(&root.path).ok().map(|name| (root, name)))
            .ok_or(ResourceError::Denied)?;
        let relative = relative.to_owned();
        Ok((&root.dir, relative, path))
    }
}

impl IncludeResolver for Resources {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        match request.target {
            ResourceTarget::LocalFile(relative) => {
                let (root, relative, identity) = self.local_path(request.site.path(), relative)?;
                let bytes = read_snapshot(root, &relative, 8 * 1024 * 1024)?;
                let text = String::from_utf8(bytes).map_err(|_| ResourceError::Denied)?;
                Ok(SourceFile::new(identity, text))
            }
            ResourceTarget::BundledLibrary(_) => BundledLibraries.resolve_resource(request),
            ResourceTarget::Url(_) => Err(ResourceError::Denied),
        }
    }

    fn resolve_url(
        &self,
        request: ResourceRequest<'_>,
        max_bytes: usize,
    ) -> Option<Result<SourceFile, UrlResourceError>> {
        Some(match request.target {
            ResourceTarget::Url(url) => self.urls.resolve(url, max_bytes),
            _ => Err(UrlResourceError::Denied),
        })
    }

    fn resolve_image(
        &self,
        request: ResourceRequest<'_>,
        max_bytes: usize,
    ) -> Result<Vec<u8>, ResourceError> {
        let ResourceTarget::LocalFile(relative) = request.target else {
            return Err(ResourceError::Denied);
        };
        let (root, relative, _) = self.local_path(request.site.path(), relative)?;
        read_snapshot(root, &relative, max_bytes as u64)
    }
}

fn read_snapshot(root: &Dir, relative: &Path, max_bytes: u64) -> Result<Vec<u8>, ResourceError> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        // A non-regular file such as a FIFO must not block opening it for inspection.
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = root.open_with(relative, &options).map_err(resource_error)?;
    let metadata = file.metadata().map_err(resource_error)?;
    if !metadata.is_file() || metadata.len() > max_bytes {
        return Err(ResourceError::Denied);
    }
    let mut bytes = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(resource_error)?;
    if bytes.len() as u64 > max_bytes {
        return Err(ResourceError::Denied);
    }
    Ok(bytes)
}

fn resource_error(error: io::Error) -> ResourceError {
    match error.kind() {
        io::ErrorKind::NotFound => ResourceError::NotFound,
        _ => ResourceError::Denied,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn replacement_directory_does_not_change_the_granted_directory() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("allowed");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("include.iuml"), "component Original").unwrap();
        let (resources, _) = Resources::configure(Grants {
            allow_local: vec![root.clone()],
            ..Grants::default()
        })
        .unwrap_or_else(|_| panic!("expected a local grant"));

        fs::rename(&root, temp.path().join("original")).unwrap();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("include.iuml"), "component Replacement").unwrap();

        let site = SourceFile::new(root.join("entry.puml"), "").full_span();
        let snapshot = resources
            .resolve_resource(ResourceRequest {
                site: &site,
                target: ResourceTarget::LocalFile(Path::new("include.iuml")),
            })
            .unwrap();
        assert_eq!(snapshot.text(), "component Original");
    }
}
