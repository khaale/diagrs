//! Application composition for caller-defined diagram pipelines.

mod analysis;
mod builder;
pub mod inspection;
#[cfg(feature = "render")]
mod render;

pub use builder::Application;
#[cfg(feature = "activity-render")]
pub use diagrs_activity_layout as activity_layout;
#[cfg(feature = "activity-render")]
pub use render::activity_pipeline;
pub use diagrs_behavioral::{activity, state, timing};
pub use diagrs_core::*;
#[cfg(feature = "structural-render")]
pub use diagrs_elk as elk;
#[cfg(feature = "render")]
pub use diagrs_graphics as graphics;
pub use diagrs_plantuml as plantuml;
#[cfg(feature = "png")]
pub use diagrs_png as png;
pub use diagrs_sequence as sequence;
#[cfg(feature = "sequence-render")]
pub use diagrs_sequence_layout as sequence_layout;
pub use diagrs_structural as structural;
#[cfg(feature = "svg")]
pub use diagrs_svg as svg;
#[cfg(feature = "sequence-render")]
pub use render::sequence_pipeline;
#[cfg(feature = "structural-render")]
pub use render::structural_pipeline;
#[cfg(feature = "render")]
pub use render::{Prepared, RenderError, RenderErrorKind, RenderOptions, RenderPipeline, Rendered};
