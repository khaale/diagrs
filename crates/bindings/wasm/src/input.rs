use std::{collections::BTreeMap, path::Path, sync::Arc};

use diagrs::{
    plantuml::{
        BundledLibraries, ExpansionLimits, IncludeResolver, InputOptions, InputPermissions,
        ResourceError, ResourceRequest, ResourceTarget, UrlResourceError,
    },
    SourceFile,
};
use serde::Deserialize;

use crate::urls::UrlSnapshots;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub text: String,
}

impl Source {
    pub fn into_file(self) -> Result<SourceFile, &'static str> {
        if !is_canonical(&self.id) {
            return Err("Source id must be a canonical relative virtual path outside <stdlib>");
        }
        Ok(SourceFile::new(self.id, self.text))
    }
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Input {
    permissions: Permissions,
    limits: Limits,
    files: BTreeMap<String, String>,
    images: BTreeMap<String, Vec<u8>>,
}

impl Input {
    pub fn into_options(self) -> Result<(VirtualFiles, InputOptions), &'static str> {
        if !self
            .files
            .keys()
            .chain(self.images.keys())
            .all(|id| is_canonical(id))
        {
            return Err("File keys must be canonical relative virtual paths outside <stdlib>");
        }
        let defaults = ExpansionLimits::default();
        let limits = ExpansionLimits {
            max_depth: self.limits.max_depth.unwrap_or(defaults.max_depth),
            max_operations: self
                .limits
                .max_operations
                .unwrap_or(defaults.max_operations),
            max_output_bytes: self
                .limits
                .max_output_bytes
                .unwrap_or(defaults.max_output_bytes),
        };
        let permissions = InputPermissions {
            local_files: self.permissions.local_files,
            bundled_libraries: self.permissions.bundled_libraries,
            urls: self.permissions.urls,
            macros_and_procedures: self.permissions.macros_and_procedures,
            functions_and_expressions: self.permissions.functions_and_expressions,
            conditionals: self.permissions.conditionals,
            loops: self.permissions.loops,
        };
        Ok((
            VirtualFiles {
                sources: Arc::new(self.files),
                images: Arc::new(self.images),
                urls: None,
            },
            InputOptions {
                permissions,
                limits,
            },
        ))
    }
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Permissions {
    local_files: bool,
    bundled_libraries: bool,
    urls: bool,
    macros_and_procedures: bool,
    functions_and_expressions: bool,
    conditionals: bool,
    loops: bool,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Limits {
    max_depth: Option<usize>,
    max_operations: Option<usize>,
    max_output_bytes: Option<usize>,
}

#[derive(Clone)]
pub struct VirtualFiles {
    sources: Arc<BTreeMap<String, String>>,
    images: Arc<BTreeMap<String, Vec<u8>>>,
    pub urls: Option<Arc<UrlSnapshots>>,
}

fn relative_key(request: ResourceRequest<'_>, relative: &Path) -> Result<String, ResourceError> {
    let including = request.site.path().to_str().ok_or(ResourceError::Denied)?;
    let relative = relative.to_str().ok_or(ResourceError::Denied)?;
    let parent = including.rsplit_once('/').map_or("", |(parent, _)| parent);
    virtual_path(parent, relative)
        .filter(|path| is_canonical(path))
        .ok_or(ResourceError::Denied)
}

impl IncludeResolver for VirtualFiles {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        match request.target {
            ResourceTarget::LocalFile(relative) => {
                let key = relative_key(request, relative)?;
                self.sources
                    .get(&key)
                    .map(|text| SourceFile::new(Path::new(&key), text))
                    .ok_or(ResourceError::NotFound)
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
        Some(match (request.target, &self.urls) {
            (ResourceTarget::Url(url), Some(snapshots)) => snapshots.resolve(url, max_bytes),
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
        let key = relative_key(request, relative)?;
        let bytes = self.images.get(&key).ok_or(ResourceError::NotFound)?;
        if bytes.len() > max_bytes {
            return Err(ResourceError::Denied);
        }
        Ok(bytes.clone())
    }
}

fn is_canonical(id: &str) -> bool {
    id.split('/').next() != Some(BundledLibraries::SOURCE_ROOT)
        && virtual_path("", id).as_deref() == Some(id)
}

fn virtual_path(parent: &str, relative: &str) -> Option<String> {
    if relative.starts_with('/') || relative.contains(['\\', '\0', ':']) {
        return None;
    }
    let mut segments = Vec::new();
    for segment in parent.split('/').chain(relative.split('/')) {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            name => segments.push(name),
        }
    }
    (!segments.is_empty()).then(|| segments.join("/"))
}
