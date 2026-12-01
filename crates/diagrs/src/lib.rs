//! Application composition for caller-defined diagram pipelines.

mod analysis;
mod builder;
#[cfg(feature = "render")]
mod render;

pub use builder::Application;
pub use diagrs_core::{Block, Diagnostic, Family, Frontend, SourceFile, SourceSpan};
#[cfg(feature = "render")]
pub use diagrs_graphics as graphics;
#[cfg(feature = "render")]
pub use render::{RenderError, RenderErrorKind, RenderPipeline, Rendered};
