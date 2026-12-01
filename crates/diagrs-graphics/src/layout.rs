use std::collections::BTreeMap;

use crate::OccurrenceId;
use diagrs_core::Origin;

#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutOptions {
    pub rank_spacing: Option<f64>,
    pub node_spacing: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutCapabilities {
    pub rank_spacing: bool,
    pub node_spacing: bool,
}

impl LayoutOptions {
    pub fn validate(self, capabilities: LayoutCapabilities) -> Result<(), LayoutIssue> {
        for (name, value, supported) in [
            ("rank spacing", self.rank_spacing, capabilities.rank_spacing),
            ("node spacing", self.node_spacing, capabilities.node_spacing),
        ] {
            if let Some(value) = value {
                if !supported {
                    return Err(LayoutIssue::new(format!("Unsupported setting: {name}")));
                }
                if !value.is_finite() || value < 0.0 {
                    return Err(LayoutIssue::new(format!("Invalid {name}: {value}")));
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Strength {
    Preference,
    Required,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayoutIssue {
    pub message: String,
    pub origin: Option<Box<Origin>>,
}

impl LayoutIssue {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            origin: None,
        }
    }

    pub fn at(mut self, origin: &Origin) -> Self {
        self.origin = Some(Box::new(origin.clone()));
        self
    }
}

pub struct LayoutOutput<P> {
    pub placement: P,
    pub warnings: Vec<LayoutIssue>,
}

/// Places measured input in the view's root coordinate frame.
pub trait LayoutEngine<Measured, Placement>: Send + Sync {
    fn capabilities(&self) -> LayoutCapabilities {
        LayoutCapabilities::default()
    }

    /// Widths chosen by provisional placement, in logical pixels and keyed by occurrence.
    /// The pipeline remeasures and places again using these widths.
    fn label_widths(&self, _placement: &Placement) -> BTreeMap<OccurrenceId, f64> {
        BTreeMap::new()
    }

    fn place(
        &self,
        measured: &Measured,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<Placement>, LayoutIssue>;
}
