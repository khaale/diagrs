use std::path::Path;

use diagrs_core::{SourceFile, SourceSpan};

/// Independent grants for PlantUML input effects. Every grant defaults to off.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InputPermissions {
    pub local_files: bool,
    pub bundled_libraries: bool,
    pub urls: bool,
    pub macros_and_procedures: bool,
    pub functions_and_expressions: bool,
    pub conditionals: bool,
    pub loops: bool,
}

/// Upper bounds shared by all expansions in one input request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExpansionLimits {
    /// Simultaneously active include and evaluation frames, capped at 32.
    pub max_depth: usize,
    /// Resolver attempts, procedure calls and bounded TIM evaluation operations.
    pub max_operations: usize,
    /// Byte ceiling for expanded commands and intermediate TIM text values.
    /// The same ceiling independently bounds the total retained URL text.
    pub max_output_bytes: usize,
}

impl Default for ExpansionLimits {
    fn default() -> Self {
        Self {
            max_depth: 32,
            max_operations: 10_000,
            max_output_bytes: 8 * 1024 * 1024,
        }
    }
}

/// Caller-owned settings for a PlantUML input request.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InputOptions {
    pub permissions: InputPermissions,
    pub limits: ExpansionLimits,
}

/// How ordinary local includes select a body from a resolved snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalIncludeSelection {
    /// Honor named and zero-based selectors, as documented by PlantUML.
    Documented,
    /// Ignore block suffixes and expand the first body, as in Java PlantUML 1.2026.2.
    FirstBlock,
}

/// The class of resource whose permission has been checked by the frontend.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceTarget<'a> {
    /// Path within the embedding host's local snapshot policy. PlantUML selectors
    /// are evaluated by the frontend after resolution.
    LocalFile(&'a Path),
    BundledLibrary(&'a str),
    Url(&'a str),
}

#[derive(Clone, Copy, Debug)]
pub struct ResourceRequest<'a> {
    pub target: ResourceTarget<'a>,
    /// Authored request. Its path identifies the including snapshot.
    pub site: &'a SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceError {
    NotFound,
    Denied,
}

/// Failure to obtain a permitted HTTP(S) snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UrlResourceError {
    NotFound,
    Denied,
    LimitExceeded,
}

impl From<ResourceError> for UrlResourceError {
    fn from(error: ResourceError) -> Self {
        match error {
            ResourceError::NotFound => Self::NotFound,
            ResourceError::Denied => Self::Denied,
        }
    }
}

/// Supplies resource snapshots for explicitly permitted operations.
pub trait IncludeResolver: Send + Sync {
    /// Supplies authorized binary image bytes without navigating hyperlinks.
    /// The caller sets the maximum response size before any read.
    fn resolve_image(
        &self,
        _request: ResourceRequest<'_>,
        _max_bytes: usize,
    ) -> Result<Vec<u8>, ResourceError> {
        Err(ResourceError::NotFound)
    }

    /// Supplies a granted HTTP(S) text resource. The target excludes the
    /// PlantUML selector. Bound the response before reading it and return
    /// the canonical final URL as its source identity.
    ///
    /// Return `None` to use the original `resolve_resource` contract,
    /// including verbatim URL paths that contain a literal `!`.
    fn resolve_url(
        &self,
        _request: ResourceRequest<'_>,
        _max_bytes: usize,
    ) -> Option<Result<SourceFile, UrlResourceError>> {
        None
    }

    /// Supplies a relative include for callers using the original path-based interface.
    fn resolve(&self, _including: &Path, _relative: &Path) -> Option<SourceFile> {
        None
    }

    /// Validate destinations against caller-owned roots or identifiers before any read.
    /// Check canonical paths and every redirect, and refuse a change of resource class.
    /// Return the snapshot with its resolved identity for nested requests and cycle checks.
    /// Use the canonical absolute HTTP(S) URL as the identity of a remote snapshot.
    /// Relative child directives then stay in the URL class. Built-in bundled
    /// snapshots use an identity under `<stdlib>/`.
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        match request.target {
            ResourceTarget::LocalFile(relative) => self
                .resolve(request.site.path(), relative)
                .ok_or(ResourceError::NotFound),
            _ => Err(ResourceError::NotFound),
        }
    }
}

impl<F> IncludeResolver for F
where
    F: Fn(&Path, &Path) -> Option<SourceFile> + Send + Sync,
{
    fn resolve(&self, including: &Path, relative: &Path) -> Option<SourceFile> {
        self(including, relative)
    }
}
