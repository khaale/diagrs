//! Application composition for caller-defined diagram pipelines.

mod analysis;
mod builder;
pub mod inspection;
#[cfg(feature = "render")]
mod render;

pub use builder::Application;
#[cfg(feature = "activity-render")]
pub use diagrs_activity_layout as activity_layout;
pub use diagrs_behavioral::{activity, state, timing};
pub use diagrs_core::*;
pub use diagrs_data as data;
#[cfg(feature = "structural-render")]
pub use diagrs_elk as elk;
#[cfg(feature = "render")]
pub use diagrs_graphics as graphics;
#[cfg(any(
    feature = "graphviz-rust",
    all(feature = "graphviz", any(target_os = "macos", target_os = "linux"))
))]
pub use diagrs_graphviz as graphviz;
#[cfg(feature = "plantuml")]
pub use diagrs_plantuml as plantuml;
#[cfg(feature = "png")]
pub use diagrs_png as png;
#[cfg(feature = "process-render")]
pub use diagrs_process as process;
pub use diagrs_sequence as sequence;
#[cfg(feature = "sequence-render")]
pub use diagrs_sequence_layout as sequence_layout;
pub use diagrs_structural as structural;
#[cfg(feature = "svg")]
pub use diagrs_svg as svg;
#[cfg(all(feature = "tala", not(target_arch = "wasm32")))]
pub use diagrs_tala as tala;
#[cfg(feature = "activity-render")]
pub use render::activity_pipeline;
#[cfg(feature = "process-render")]
pub use render::process_pipeline;
#[cfg(feature = "sequence-render")]
pub use render::sequence_pipeline;
#[cfg(feature = "structural-render")]
pub use render::structural_pipeline;
#[cfg(feature = "uml-render")]
pub use render::{compound_uml_pipeline, timing_pipeline};
#[cfg(feature = "render")]
pub use render::{Prepared, RenderError, RenderErrorKind, RenderOptions, RenderPipeline, Rendered};
