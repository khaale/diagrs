//! Notation-independent participants, interactions and branch queries.

mod model;
mod query;

pub use model::*;

#[cfg(feature = "presentation")]
pub mod presentation;

pub struct Sequence;

pub mod inspection;

impl diagrs_core::Family for Sequence {
    const KEY: &'static str = "diagrs.sequence";
    type Model = Model;

    fn model_projector() -> Option<diagrs_core::inspection::Projection<Model>> {
        use diagrs_core::inspection::{PayloadSchema, Projection};
        Some(Projection::new(
            PayloadSchema::built_in("urn:diagrs:sequence:1", "urn:diagrs:sequence:1")
                .expect("built-in schema URI"),
            inspection::project,
        ))
    }
}
