use std::collections::BTreeMap;

use diagrs_core::{Block, Family};

use crate::Scene;

/// A view-local identity for an occurrence of a model object.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OccurrenceId(pub usize);

/// A family's view construction, measurement and painting stages.
pub trait Presenter: Send + Sync {
    type Family: Family;
    type View: 'static;
    type Measured;
    type Placement: 'static;

    fn view(&self, model: &<Self::Family as Family>::Model) -> Self::View;

    fn view_with_source(
        &self,
        model: &<Self::Family as Family>::Model,
        _block: &Block,
    ) -> Self::View {
        self.view(model)
    }

    /// Builds the default view or selects an authored view by its identifier.
    fn select_view(
        &self,
        model: &<Self::Family as Family>::Model,
        block: &Block,
        view_id: Option<&str>,
    ) -> Result<Self::View, String> {
        if let Some(id) = view_id {
            return Err(format!(
                "This presenter does not support selecting view {id:?}"
            ));
        }
        Ok(self.view_with_source(model, block))
    }

    fn measure(&self, view: &Self::View) -> Self::Measured;
    /// Recompute a compatible measured view when the engine selects label widths.
    fn measure_with_widths(
        &self,
        view: &Self::View,
        _widths: &BTreeMap<OccurrenceId, f64>,
    ) -> Self::Measured {
        self.measure(view)
    }

    fn paint(&self, view: &Self::View, placement: &Self::Placement) -> Scene;

    fn paint_with_measurements(
        &self,
        view: &Self::View,
        _measured: &Self::Measured,
        placement: &Self::Placement,
    ) -> Scene {
        self.paint(view, placement)
    }
}
