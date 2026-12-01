use std::{any::TypeId, collections::HashMap};

use diagrs_core::{Family, Frontend};

#[derive(Default)]
pub struct Application {
    pub(crate) frontends: HashMap<String, Box<dyn Frontend>>,
    pub(crate) families: HashMap<&'static str, TypeId>,
    #[cfg(feature = "render")]
    pub(crate) pipelines: HashMap<&'static str, Box<dyn crate::render::ErasedPipeline>>,
    #[cfg(feature = "render")]
    pub(crate) exporters: HashMap<String, Box<dyn diagrs_graphics::Exporter + Send + Sync>>,
}

impl Application {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_frontend(
        &mut self,
        notation: impl Into<String>,
        frontend: impl Frontend + 'static,
    ) {
        self.frontends.insert(notation.into(), Box::new(frontend));
    }

    /// Registers the type for this key, returning the key if a different family owns it.
    pub fn register_family<F: Family>(&mut self) -> Result<(), &'static str> {
        let registered = self.families.entry(F::KEY).or_insert(TypeId::of::<F>());
        if *registered == TypeId::of::<F>() {
            Ok(())
        } else {
            Err(F::KEY)
        }
    }
}
