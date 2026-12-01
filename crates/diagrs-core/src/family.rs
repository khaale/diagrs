/// Identifies a semantic family and the concrete model returned by its frontends.
pub trait Family: 'static {
    /// An application-wide key, which should be qualified by its owner.
    const KEY: &'static str;
    type Model: Send + Sync + 'static;
}
