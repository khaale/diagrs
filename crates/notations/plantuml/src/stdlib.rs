use diagrs_core::SourceFile;

use crate::{IncludeResolver, ResourceError, ResourceRequest, ResourceTarget};

/// Resolves the embedded, versioned subset of the PlantUML standard library.
/// An application can delegate to this resolver after checking its own allowlist.
#[derive(Clone, Copy, Debug, Default)]
pub struct BundledLibraries;

impl BundledLibraries {
    /// Top-level source ID segment reserved for the embedded standard library.
    pub const SOURCE_ROOT: &'static str = "<stdlib>";
}

impl IncludeResolver for BundledLibraries {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        let ResourceTarget::BundledLibrary(name) = request.target else {
            return Err(ResourceError::NotFound);
        };
        let (path, text) = match name {
            "themes/toy" => (
                "themes/puml-theme-toy.puml",
                include_str!("../stdlib/themes/puml-theme-toy.puml"),
            ),
            "themes/cerulean" => (
                "themes/puml-theme-cerulean.puml",
                include_str!("../stdlib/themes/puml-theme-cerulean.puml"),
            ),
            "C4/C4" => ("C4/C4.puml", include_str!("../stdlib/c4/C4.puml")),
            "C4/C4_Context" => (
                "C4/C4_Context.puml",
                include_str!("../stdlib/c4/C4_Context.puml"),
            ),
            "C4/C4_Container" => (
                "C4/C4_Container.puml",
                include_str!("../stdlib/c4/C4_Container.puml"),
            ),
            _ => return Err(ResourceError::NotFound),
        };
        Ok(SourceFile::new(
            format!("{}/{path}", Self::SOURCE_ROOT),
            text,
        ))
    }
}
