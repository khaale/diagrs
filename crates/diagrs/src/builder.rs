use std::{any::TypeId, collections::HashMap};

use diagrs_core::{
    inspection::{BlockProjector, Projection, SyntaxProjector},
    Family, Frontend,
};

pub(crate) struct RegisteredFrontend {
    pub frontend: Box<dyn Frontend>,
    pub projector: Option<BlockProjector>,
}

pub(crate) struct RegisteredFamily {
    pub kind: TypeId,
    pub projector: Option<BlockProjector>,
}

#[derive(Default)]
pub struct Application {
    pub(crate) frontends: HashMap<String, RegisteredFrontend>,
    pub(crate) families: HashMap<&'static str, RegisteredFamily>,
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
        let projector = frontend
            .syntax_projector()
            .map(SyntaxProjector::into_block_projector);
        self.frontends.insert(
            notation.into(),
            RegisteredFrontend {
                frontend: Box::new(frontend),
                projector,
            },
        );
    }

    /// Registers the file and structured-data analysis families.
    pub fn register_data_families(&mut self) -> Result<(), &'static str> {
        self.register_family::<diagrs_data::Files>()?;
        self.register_family::<diagrs_data::StructuredData>()
    }

    /// Registers the type for this key, returning the key if a different family owns it.
    pub fn register_family<F: Family>(&mut self) -> Result<(), &'static str> {
        self.family_registration::<F>(|| F::model_projector().map(BlockProjector::model::<F>))
            .map(|_| ())
    }

    fn family_registration<F: Family>(
        &mut self,
        default_projector: impl FnOnce() -> Option<BlockProjector>,
    ) -> Result<&mut RegisteredFamily, &'static str> {
        let registered = self
            .families
            .entry(F::KEY)
            .or_insert_with(|| RegisteredFamily {
                kind: TypeId::of::<F>(),
                projector: default_projector(),
            });
        if registered.kind == TypeId::of::<F>() {
            Ok(registered)
        } else {
            Err(F::KEY)
        }
    }

    /// Registers the family and installs an application-selected model projector.
    /// A conflicting family type leaves the existing registration intact.
    pub fn register_model_projector<F: Family>(
        &mut self,
        projector: Projection<F::Model>,
    ) -> Result<(), &'static str> {
        self.family_registration::<F>(|| None)?.projector =
            Some(BlockProjector::model::<F>(projector));
        Ok(())
    }
}
