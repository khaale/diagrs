use diagrs_core::Family;

use crate::Scene;

/// A view-local identity for an occurrence of a model object.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct OccurrenceId(pub usize);

/// A family's view construction, measurement and painting stages.
pub trait Presenter {
    type Family: Family;
    type View: 'static;
    type Measured;
    type Placement;

    fn view(&self, model: &<Self::Family as Family>::Model) -> Self::View;
    fn measure(&self, view: &Self::View) -> Self::Measured;
    fn paint(&self, view: &Self::View, placement: &Self::Placement) -> Scene;
}
