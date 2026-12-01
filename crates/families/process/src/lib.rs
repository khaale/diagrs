//! Notation-independent process identity, control flow and authored views.

mod inspection;
mod model;
#[cfg(feature = "presentation")]
pub mod presentation;
pub mod view;

pub use model::*;

use diagrs_core::{inspection::Projection, Family};

pub struct ProcessFamily;

impl Family for ProcessFamily {
    const KEY: &'static str = "diagrs.process";
    type Model = Model;

    fn model_projector() -> Option<Projection<Model>> {
        Some(inspection::projector())
    }
}

/// Draft 2020-12 schema for the process payload inside the v2 extension envelope.
pub const MODEL_SCHEMA: &str = include_str!("process-v1.schema.json");
