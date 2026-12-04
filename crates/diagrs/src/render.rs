use std::{any::Any, collections::HashMap};

use diagrs_core::{Block, Completeness, Family, SourceSpan};
use diagrs_graphics::{
    Artifact, ExportError, ExportOptions, Exporter, LayoutEngine, LayoutIssue, LayoutOptions,
    LayoutOutput, Presenter, Scene,
};

use crate::Application;

type Engine<P> = dyn LayoutEngine<<P as Presenter>::Measured, <P as Presenter>::Placement>;

struct ExplicitNotationEngine<P: Presenter> {
    notation: &'static str,
    key: &'static str,
    engine: Box<Engine<P>>,
    measure: fn(&P, &P::View, &Block) -> P::Measured,
}

/// The compatible engines and defaults for one presenter.
pub struct RenderPipeline<P: Presenter> {
    presenter: P,
    engines: HashMap<String, Box<Engine<P>>>,
    default_engine: Option<String>,
    library_engine: Option<String>,
    notation_default: Option<(&'static str, &'static str)>,
    explicit_notation_engine: Option<ExplicitNotationEngine<P>>,
}

impl<P: Presenter> RenderPipeline<P> {
    pub fn new(presenter: P) -> Self {
        Self {
            presenter,
            engines: HashMap::new(),
            default_engine: None,
            library_engine: None,
            notation_default: None,
            explicit_notation_engine: None,
        }
    }

    /// Engine keys are matched case-insensitively for ASCII letters.
    pub fn register_engine(
        &mut self,
        name: impl Into<String>,
        engine: impl LayoutEngine<P::Measured, P::Placement> + 'static,
    ) {
        let name = name.into().to_ascii_lowercase();
        if self
            .explicit_notation_engine
            .as_ref()
            .is_some_and(|explicit| explicit.key == name)
        {
            self.explicit_notation_engine = None;
        }
        self.engines.insert(name, Box::new(engine));
    }

    pub fn set_default_engine(&mut self, name: impl Into<String>) {
        self.default_engine = Some(name.into());
    }

    /// Replaces the built-in library default, including any notation-specific default.
    pub fn set_library_engine(&mut self, name: impl Into<String>) {
        self.library_engine = Some(name.into());
        self.notation_default = None;
    }

    fn place(
        &self,
        engine: &Engine<P>,
        view: &P::View,
        measured: &P::Measured,
        options: LayoutOptions,
    ) -> Result<(LayoutOutput<P::Placement>, Option<P::Measured>), LayoutIssue> {
        let output = engine.place(measured, options)?;
        let widths = engine.label_widths(&output.placement);
        if widths.is_empty() {
            return Ok((output, None));
        }
        if widths
            .values()
            .any(|width| !width.is_finite() || *width <= 0.0)
        {
            return Err(LayoutIssue::new("Invalid layout label width"));
        }
        let remeasured = self.presenter.measure_with_widths(view, &widths);
        let output = engine.place(&remeasured, options)?;
        let final_widths = engine.label_widths(&output.placement);
        if !final_widths.is_empty() && final_widths != widths {
            return Err(LayoutIssue::new(
                "Layout label widths changed after remeasurement",
            ));
        }
        Ok((output, Some(remeasured)))
    }
}

#[derive(Clone, Copy, Default)]
pub struct RenderOptions<'a> {
    pub engine: Option<&'a str>,
    pub layout: LayoutOptions,
}

#[derive(Debug, Eq, PartialEq)]
pub enum RenderErrorKind {
    MissingPresenter,
    IncompatibleFamily,
    View { message: String },
    MissingEngine { requested: Option<String> },
    Layout { engine: String, message: String },
    Export(ExportError),
}

#[derive(Debug)]
pub struct RenderError {
    pub kind: RenderErrorKind,
    pub family: Option<&'static str>,
    pub block: SourceSpan,
    /// Finest available location, which can be a source request or constraint.
    pub source: SourceSpan,
}

impl RenderError {
    fn new(block: &Block, source: Option<SourceSpan>, kind: RenderErrorKind) -> Self {
        Self {
            kind,
            family: block.family_key(),
            block: block.source().clone(),
            source: source.unwrap_or_else(|| block.source().clone()),
        }
    }
}

pub struct Prepared {
    view: Box<dyn Any>,
    placement: Box<dyn Any>,
    pub scene: Scene,
    /// Completeness of the analyzed block used to build this preview.
    pub completeness: Completeness,
    pub engine: String,
    pub warnings: Vec<LayoutIssue>,
}

impl Prepared {
    pub fn view<V: 'static>(&self) -> Option<&V> {
        self.view.downcast_ref()
    }

    pub fn placement<P: 'static>(&self) -> Option<&P> {
        self.placement.downcast_ref()
    }

    /// Retained for compatibility. Built-in layout selection no longer substitutes engines.
    pub fn automatic_fallback(&self) -> Option<&LayoutIssue> {
        None
    }
}

pub struct Rendered {
    pub prepared: Prepared,
    pub artifact: Artifact,
}

impl std::ops::Deref for Rendered {
    type Target = Prepared;

    fn deref(&self) -> &Prepared {
        &self.prepared
    }
}

impl Application {
    /// Registers the Files outline and structured-data table pipelines.
    #[cfg(feature = "data-render")]
    pub fn register_data_pipelines(
        &mut self,
        font: diagrs_graphics::Font,
    ) -> Result<(), &'static str> {
        use diagrs_data::presentation::{
            OutlineLayout, OutlinePresenter, TableLayout, TablePresenter,
        };

        let mut files = RenderPipeline::new(OutlinePresenter::files(font.clone()));
        files.register_engine("outline", OutlineLayout);
        files.set_library_engine("outline");
        self.register_pipeline(files)?;

        let mut data = RenderPipeline::new(TablePresenter::new(font));
        data.register_engine("outline", TableLayout);
        data.set_library_engine("outline");
        self.register_pipeline(data)
    }

    pub fn register_pipeline<P: Presenter + 'static>(
        &mut self,
        pipeline: RenderPipeline<P>,
    ) -> Result<(), &'static str> {
        self.register_family::<P::Family>()?;
        self.pipelines.insert(P::Family::KEY, Box::new(pipeline));
        Ok(())
    }

    pub fn register_exporter(
        &mut self,
        name: impl Into<String>,
        exporter: impl Exporter + Send + Sync + 'static,
    ) {
        self.exporters.insert(name.into(), Box::new(exporter));
    }

    /// Export an existing scene using an adapter registered with this application.
    pub fn export(
        &self,
        scene: &Scene,
        name: &str,
        options: &ExportOptions<'_>,
    ) -> Result<Artifact, ExportError> {
        self.exporters
            .get(name)
            .ok_or_else(|| ExportError(format!("No exporter registered for {name}")))?
            .export(scene, options)
    }

    /// Build a scene independently of the output format.
    pub fn prepare(
        &self,
        block: &Block,
        options: RenderOptions<'_>,
    ) -> Result<Prepared, RenderError> {
        self.prepare_view(block, None, options)
    }

    /// Build a scene for an explicit authored view, or use the presenter's default.
    pub fn prepare_view(
        &self,
        block: &Block,
        view_id: Option<&str>,
        options: RenderOptions<'_>,
    ) -> Result<Prepared, RenderError> {
        block
            .family_key()
            .and_then(|key| self.pipelines.get(key))
            .ok_or_else(|| RenderError::new(block, None, RenderErrorKind::MissingPresenter))?
            .prepare(block, view_id, options)
    }

    /// Renders an existing analysis block with an optional one-call engine selection.
    pub fn render(
        &self,
        block: &Block,
        engine_override: Option<&str>,
        exporter: &dyn Exporter,
    ) -> Result<Rendered, RenderError> {
        self.render_with_options(
            block,
            RenderOptions {
                engine: engine_override,
                ..RenderOptions::default()
            },
            exporter,
            &ExportOptions::default(),
        )
    }

    pub fn render_with_options(
        &self,
        block: &Block,
        options: RenderOptions<'_>,
        exporter: &dyn Exporter,
        export_options: &ExportOptions<'_>,
    ) -> Result<Rendered, RenderError> {
        self.render_view(block, None, options, exporter, export_options)
    }

    /// Render a selected authored view with the supplied layout and export options.
    pub fn render_view(
        &self,
        block: &Block,
        view_id: Option<&str>,
        options: RenderOptions<'_>,
        exporter: &dyn Exporter,
        export_options: &ExportOptions<'_>,
    ) -> Result<Rendered, RenderError> {
        let prepared = self.prepare_view(block, view_id, options)?;
        let artifact = exporter
            .export(&prepared.scene, export_options)
            .map_err(|error| RenderError::new(block, None, RenderErrorKind::Export(error)))?;
        Ok(Rendered { prepared, artifact })
    }
}

/// Configures the library structural renderer. Callers can add compatible
/// engines or set their own family default before registering the pipeline.
#[cfg(feature = "structural-render")]
pub fn structural_pipeline(
    font: diagrs_graphics::Font,
) -> RenderPipeline<diagrs_structural::presentation::StructuralPresenter> {
    let mut pipeline = RenderPipeline::new(
        diagrs_structural::presentation::StructuralPresenter::new(font),
    );
    pipeline.register_engine("elk", diagrs_elk::Elk::default());
    #[cfg(feature = "plantuml")]
    {
        pipeline.explicit_notation_engine = Some(ExplicitNotationEngine {
            notation: diagrs_plantuml::NOTATION,
            key: "elk",
            engine: Box::new(diagrs_elk::PlantUml),
            measure: |presenter, view, block| {
                let width = diagrs_plantuml::component_elk_label_width(block);
                let widths = view.edges.iter().map(|edge| (edge.id, width)).collect();
                presenter.measure_with_widths(view, &widths)
            },
        });
    }
    pipeline.set_library_engine("elk");
    #[cfg(all(feature = "tala", not(target_arch = "wasm32")))]
    pipeline.register_engine("tala", diagrs_tala::Tala);
    #[cfg(all(feature = "graphviz", any(target_os = "macos", target_os = "linux")))]
    pipeline.register_engine("graphviz", diagrs_graphviz::Graphviz);
    #[cfg(feature = "graphviz-rust")]
    pipeline.register_engine("graphviz-rust", diagrs_graphviz::RustGraphviz);
    #[cfg(all(feature = "graphviz-rust", feature = "plantuml"))]
    {
        pipeline.notation_default = Some((diagrs_plantuml::NOTATION, "graphviz-rust"));
    }
    pipeline
}

/// Configures the library sequence renderer with its replaceable built-in engine.
#[cfg(feature = "sequence-render")]
pub fn sequence_pipeline(
    font: diagrs_graphics::Font,
) -> RenderPipeline<diagrs_sequence::presentation::SequencePresenter> {
    let mut pipeline =
        RenderPipeline::new(diagrs_sequence::presentation::SequencePresenter::new(font));
    pipeline.register_engine("sequence", diagrs_sequence_layout::SequenceLayout);
    pipeline.set_library_engine("sequence");
    pipeline
}

/// Configures the process presenter with the authored-plane placement adapter.
#[cfg(feature = "process-render")]
pub fn process_pipeline(
    font: diagrs_graphics::Font,
) -> RenderPipeline<diagrs_process::presentation::ProcessPresenter> {
    use diagrs_process::presentation::{AuthoredPlacement, ProcessPresenter};

    let mut pipeline = RenderPipeline::new(ProcessPresenter::new(font));
    pipeline.register_engine("authored", AuthoredPlacement);
    pipeline.set_library_engine("authored");
    pipeline
}

/// Configures the Activity renderer with its replaceable built-in engine.
#[cfg(feature = "activity-render")]
pub fn activity_pipeline(
    font: diagrs_graphics::Font,
) -> RenderPipeline<diagrs_behavioral::activity::presentation::ActivityPresenter> {
    let mut pipeline = RenderPipeline::new(
        diagrs_behavioral::activity::presentation::ActivityPresenter::new(font),
    );
    pipeline.register_engine("activity", diagrs_activity_layout::ActivityLayout);
    pipeline.set_library_engine("activity");
    pipeline
}

/// Configures a typed compound UML presenter with the eligible graph engines.
#[cfg(feature = "uml-render")]
pub fn compound_uml_pipeline<F>(
    font: diagrs_graphics::Font,
) -> RenderPipeline<diagrs_structural::presentation::uml::CompoundPresenter<F>>
where
    F: diagrs_structural::presentation::uml::CompoundFamily,
{
    let mut pipeline =
        RenderPipeline::new(diagrs_structural::presentation::uml::CompoundPresenter::new(font));
    pipeline.register_engine("elk", diagrs_elk::Elk::default());
    pipeline.set_library_engine("elk");
    #[cfg(all(feature = "tala", not(target_arch = "wasm32")))]
    pipeline.register_engine("tala", diagrs_tala::Tala);
    #[cfg(any(
        feature = "graphviz-rust",
        all(feature = "graphviz", any(target_os = "macos", target_os = "linux"))
    ))]
    {
        use diagrs_behavioral::state::StateMachine;
        use diagrs_core::Family;
        use diagrs_structural::uml::{
            class::Class, deployment::Deployment, object::Object, use_case::UseCase,
        };

        if [
            Class::KEY,
            Object::KEY,
            UseCase::KEY,
            Deployment::KEY,
            StateMachine::KEY,
        ]
        .contains(&F::KEY)
        {
            #[cfg(all(feature = "graphviz", any(target_os = "macos", target_os = "linux")))]
            pipeline.register_engine("graphviz", diagrs_graphviz::Graphviz);
            #[cfg(feature = "graphviz-rust")]
            pipeline.register_engine("graphviz-rust", diagrs_graphviz::RustGraphviz);
            #[cfg(all(feature = "graphviz-rust", feature = "plantuml"))]
            {
                pipeline.notation_default = Some((diagrs_plantuml::NOTATION, "graphviz-rust"));
            }
        }
    }
    pipeline
}

/// Configures the Timing presenter with its replaceable shared-axis engine.
#[cfg(feature = "uml-render")]
pub fn timing_pipeline(
    font: diagrs_graphics::Font,
) -> RenderPipeline<diagrs_behavioral::timing::presentation::TimingPresenter> {
    use diagrs_behavioral::timing::presentation::{TimingLayout, TimingPresenter};

    let mut pipeline = RenderPipeline::new(TimingPresenter::new(font));
    pipeline.register_engine("timing", TimingLayout);
    pipeline.set_library_engine("timing");
    pipeline
}

#[cfg(feature = "uml-render")]
impl Application {
    /// Registers the Class, Object, Use Case, Deployment, State and Timing renderers.
    pub fn register_uml_renderers(
        &mut self,
        font: &diagrs_graphics::Font,
    ) -> Result<(), &'static str> {
        use diagrs_behavioral::state::StateMachine;
        use diagrs_structural::uml::{
            class::Class, deployment::Deployment, object::Object, use_case::UseCase,
        };

        self.register_pipeline(compound_uml_pipeline::<Class>(font.clone()))?;
        self.register_pipeline(compound_uml_pipeline::<Object>(font.clone()))?;
        self.register_pipeline(compound_uml_pipeline::<UseCase>(font.clone()))?;
        self.register_pipeline(compound_uml_pipeline::<Deployment>(font.clone()))?;
        self.register_pipeline(compound_uml_pipeline::<StateMachine>(font.clone()))?;
        self.register_pipeline(timing_pipeline(font.clone()))
    }
}

pub(crate) trait ErasedPipeline: Send + Sync {
    fn prepare(
        &self,
        block: &Block,
        view_id: Option<&str>,
        options: RenderOptions<'_>,
    ) -> Result<Prepared, RenderError>;
}

impl<P: Presenter> ErasedPipeline for RenderPipeline<P> {
    fn prepare(
        &self,
        block: &Block,
        view_id: Option<&str>,
        options: RenderOptions<'_>,
    ) -> Result<Prepared, RenderError> {
        let model = block
            .model::<P::Family>()
            .ok_or_else(|| RenderError::new(block, None, RenderErrorKind::IncompatibleFamily))?;
        let source = block
            .source_engine_override()
            .or_else(|| block.engine_request())
            .filter(|_| options.engine.is_none());
        let selected = options
            .engine
            .or(source.map(|request| request.name.as_str()))
            .or(self.default_engine.as_deref())
            .or_else(|| {
                self.notation_default
                    .filter(|&(notation, _)| block.notation() == Some(notation))
                    .map(|(_, engine)| engine)
            })
            .or(self.library_engine.as_deref());
        let (name, engine) = selected
            .and_then(|name| self.engines.get_key_value(&name.to_ascii_lowercase()))
            .ok_or_else(|| {
                RenderError::new(
                    block,
                    source.map(|request| request.origin.location().clone()),
                    RenderErrorKind::MissingEngine {
                        requested: selected.map(str::to_owned),
                    },
                )
            })?;
        let explicit = self.explicit_notation_engine.as_ref().filter(|explicit| {
            (options.engine.is_some() || source.is_some())
                && block.notation() == Some(explicit.notation)
                && explicit.key == name
        });
        let engine = explicit.map_or(engine, |explicit| &explicit.engine);

        let located = |issue: LayoutIssue| {
            let location = issue
                .origin
                .map(|origin| origin.location().clone())
                .or_else(|| source.map(|request| request.origin.location().clone()));
            RenderError::new(
                block,
                location,
                RenderErrorKind::Layout {
                    engine: name.clone(),
                    message: issue.message,
                },
            )
        };
        options
            .layout
            .validate(engine.capabilities())
            .map_err(located)?;
        let view = self
            .presenter
            .select_view(model, block, view_id)
            .map_err(|message| RenderError::new(block, None, RenderErrorKind::View { message }))?;
        let measured = match explicit {
            Some(explicit) => (explicit.measure)(&self.presenter, &view, block),
            None => self.presenter.measure(&view),
        };
        let (output, remeasured) = self
            .place(engine.as_ref(), &view, &measured, options.layout)
            .map_err(located)?;
        let scene = self.presenter.paint_with_measurements(
            &view,
            remeasured.as_ref().unwrap_or(&measured),
            &output.placement,
        );
        Ok(Prepared {
            view: Box::new(view),
            placement: Box::new(output.placement),
            scene,
            completeness: block.completeness(),
            engine: name.clone(),
            warnings: output.warnings,
        })
    }
}
