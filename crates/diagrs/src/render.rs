use std::{any::Any, collections::HashMap};

use diagrs_core::{Block, Family, SourceSpan};
use diagrs_graphics::{Artifact, Exporter, LayoutEngine, Presenter, Scene};

use crate::Application;

/// The compatible engines and application default for one presenter.
pub struct RenderPipeline<P: Presenter> {
    presenter: P,
    engines: HashMap<String, Box<dyn LayoutEngine<P::Measured, P::Placement>>>,
    default_engine: Option<String>,
}

impl<P: Presenter> RenderPipeline<P> {
    pub fn new(presenter: P) -> Self {
        Self {
            presenter,
            engines: HashMap::new(),
            default_engine: None,
        }
    }

    pub fn register_engine(
        &mut self,
        name: impl Into<String>,
        engine: impl LayoutEngine<P::Measured, P::Placement> + 'static,
    ) {
        self.engines.insert(name.into(), Box::new(engine));
    }

    pub fn set_default_engine(&mut self, name: impl Into<String>) {
        self.default_engine = Some(name.into());
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum RenderErrorKind {
    MissingPresenter,
    IncompatibleFamily,
    MissingEngine { requested: Option<String> },
}

#[derive(Debug)]
pub struct RenderError {
    pub kind: RenderErrorKind,
    pub family: Option<&'static str>,
    pub block: SourceSpan,
}

pub struct Rendered {
    view: Box<dyn Any>,
    pub scene: Scene,
    pub artifact: Artifact,
}

impl Rendered {
    /// Retrieves the concrete view produced by the registered family presenter.
    pub fn view<V: 'static>(&self) -> Option<&V> {
        self.view.downcast_ref()
    }
}

impl Application {
    pub fn register_pipeline<P: Presenter + 'static>(
        &mut self,
        pipeline: RenderPipeline<P>,
    ) -> Result<(), &'static str> {
        self.register_family::<P::Family>()?;
        self.pipelines.insert(P::Family::KEY, Box::new(pipeline));
        Ok(())
    }

    /// Renders an existing analysis block with an optional one-call engine selection.
    pub fn render(
        &self,
        block: &Block,
        engine_override: Option<&str>,
        exporter: &dyn Exporter,
    ) -> Result<Rendered, RenderError> {
        let result = block
            .family_key()
            .and_then(|key| self.pipelines.get(key))
            .ok_or(RenderErrorKind::MissingPresenter)
            .and_then(|pipeline| pipeline.render(block, engine_override, exporter));

        result.map_err(|kind| RenderError {
            kind,
            family: block.family_key(),
            block: block.source().clone(),
        })
    }
}

pub(crate) trait ErasedPipeline {
    fn render(
        &self,
        block: &Block,
        engine_override: Option<&str>,
        exporter: &dyn Exporter,
    ) -> Result<Rendered, RenderErrorKind>;
}

impl<P: Presenter> ErasedPipeline for RenderPipeline<P> {
    fn render(
        &self,
        block: &Block,
        engine_override: Option<&str>,
        exporter: &dyn Exporter,
    ) -> Result<Rendered, RenderErrorKind> {
        let model = block
            .model::<P::Family>()
            .ok_or(RenderErrorKind::IncompatibleFamily)?;
        let selected = engine_override.or(self.default_engine.as_deref());
        let engine = selected
            .and_then(|name| self.engines.get(name))
            .ok_or_else(|| RenderErrorKind::MissingEngine {
                requested: selected.map(str::to_owned),
            })?;

        let view = self.presenter.view(model);
        let measured = self.presenter.measure(&view);
        let placement = engine.place(&measured);
        let scene = self.presenter.paint(&view, &placement);
        let artifact = exporter.export(&scene);
        Ok(Rendered {
            view: Box::new(view),
            scene,
            artifact,
        })
    }
}
