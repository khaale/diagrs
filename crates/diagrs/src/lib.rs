//! Application composition for caller-defined diagram pipelines.

mod analysis;
mod builder;
#[cfg(feature = "render")]
mod render;

pub use builder::Application;
pub use diagrs_core::*;
#[cfg(feature = "render")]
pub use diagrs_graphics as graphics;
pub use diagrs_plantuml as plantuml;
pub use diagrs_structural as structural;
#[cfg(feature = "render")]
pub use render::{RenderError, RenderErrorKind, RenderPipeline, Rendered};
