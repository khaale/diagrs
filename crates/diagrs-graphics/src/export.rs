use crate::{Font, Scene};

pub struct ExportOptions<'a> {
    pub scale: f64,
    pub fonts: &'a [Font],
}

impl Default for ExportOptions<'_> {
    fn default() -> Self {
        Self {
            scale: 1.0,
            fonts: &[],
        }
    }
}

impl ExportOptions<'_> {
    pub fn validate(&self) -> Result<(), ExportError> {
        if self.scale.is_finite() && self.scale > 0.0 {
            Ok(())
        } else {
            Err(ExportError(
                "Export scale must be finite and positive".into(),
            ))
        }
    }
}

pub trait Exporter {
    fn export(&self, scene: &Scene, options: &ExportOptions<'_>) -> Result<Artifact, ExportError>;
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExportError(pub String);

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ExportError {}

pub struct Artifact {
    pub media_type: String,
    pub bytes: Vec<u8>,
}
