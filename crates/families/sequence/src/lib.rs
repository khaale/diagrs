//! Notation-independent participants, interactions and branch queries.

mod model;
mod query;

pub use model::*;

#[cfg(feature = "presentation")]
pub mod presentation;

pub struct Sequence;

impl diagrs_core::Family for Sequence {
    const KEY: &'static str = "diagrs.sequence";
    type Model = Model;
}
