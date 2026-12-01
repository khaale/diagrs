/// Places measured input in the view's root coordinate frame.
pub trait LayoutEngine<Measured, Placement> {
    fn place(&self, measured: &Measured) -> Placement;
}
