mod adapter;

use diagrs::{
    Application, Block, RenderOptions, SourceFile,
    graphics::{
        ExportOptions, Exporter, LayoutEngine, LayoutOptions, Point, Presenter, Rect, Scene, Size,
    },
    plantuml::{BundledLibraries, InputOptions, InputPermissions, NOTATION, PlantUml},
    structural::{
        Structural,
        presentation::{MeasuredGraph, PlacedGraph, StructuralPresenter, View},
    },
};
use serde_json::{Value, json};

pub const FONT: &[u8] = include_bytes!(env!("DIAGRS_EVAL_FONT"));

pub struct Fixture {
    pub measured: MeasuredGraph,
    app: Application,
    block: Block,
    view: View,
    presenter: StructuralPresenter,
}

impl Fixture {
    pub fn parse(name: &str, text: String, bundled: bool) -> Result<Self, String> {
        let options = InputOptions {
            permissions: InputPermissions {
                bundled_libraries: bundled,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut app = Application::new();
        app.register_frontend(NOTATION, PlantUml::with_options(BundledLibraries, options));
        app.register_family::<Structural>()?;
        let mut blocks = app
            .analyze(NOTATION, &SourceFile::new(name, text))
            .map_err(|error| format!("{error:?}"))?;
        if blocks.len() != 1 {
            return Err(format!("expected one block, got {}", blocks.len()));
        }
        let block = blocks.pop().unwrap();
        block
            .validate_strict()
            .map_err(|diagnostics| format!("{diagnostics:?}"))?;
        let model = block
            .model::<Structural>()
            .ok_or("expected Component model")?;
        let font = diagrs::graphics::Font::new(FONT)?;
        let presenter = StructuralPresenter::new(font.clone());
        app.register_pipeline(diagrs::structural_pipeline(font))?;
        let view = presenter.view_with_source(model, &block);
        // Same initial measurement as the explicit production Component ELK path.
        let width = diagrs::plantuml::component_elk_label_width(&block);
        let widths = view.edges.iter().map(|edge| (edge.id, width)).collect();
        let measured = presenter.measure_with_widths(&view, &widths);
        Ok(Self {
            measured,
            app,
            block,
            view,
            presenter,
        })
    }

    pub fn production_elk_svg(&self) -> Result<Vec<u8>, String> {
        let options = RenderOptions {
            engine: Some("elk"),
            ..Default::default()
        };
        let prepared = self
            .app
            .prepare(&self.block, options)
            .map_err(|error| format!("{error:?}"))?;
        svg(&prepared.scene)
    }

    pub fn paint(&self, placed: &PlacedGraph, fit: bool) -> Scene {
        if !fit {
            return self
                .presenter
                .paint_measured(&self.view, &self.measured, placed);
        }
        let mut canvas = placed.clone();
        let mut left: f64 = 0.0;
        let mut top: f64 = 0.0;
        let mut right = placed.size.width;
        let mut bottom = placed.size.height;
        let mut include = |origin: Point, size: Size| {
            const MARGIN: f64 = 12.0;
            left = left.min(origin.x - MARGIN);
            top = top.min(origin.y - MARGIN);
            right = right.max(origin.x + size.width + MARGIN);
            bottom = bottom.max(origin.y + size.height + MARGIN);
        };
        for node in &self.measured.nodes {
            let item = &placed.nodes[&node.id];
            include(item.bounds.origin, item.bounds.size);
            for (origin, label) in item.labels.iter().zip(&node.labels) {
                include(*origin, label.size);
            }
        }
        for edge in &self.measured.edges {
            if let Some(item) = placed.edges.get(&edge.id) {
                for &point in &item.route {
                    include(point, Size::default());
                }
                if let Some((origin, label)) = item.label.zip(edge.label.as_ref()) {
                    include(origin, label.size);
                }
            }
        }
        canvas.include_bounds(Rect {
            origin: Point { x: left, y: top },
            size: Size {
                width: right - left,
                height: bottom - top,
            },
        });
        self.presenter
            .paint_measured(&self.view, &self.measured, &canvas)
    }
}

pub struct Layout {
    pub placed: PlacedGraph,
    pub warnings: Vec<String>,
    pub frozen_max_delta: Option<f64>,
}

#[derive(Clone, Copy)]
pub enum Variant {
    Elk,
    Dot,
    Tala,
    Hybrid,
}

impl Variant {
    pub const ALL: [Self; 4] = [Self::Elk, Self::Dot, Self::Tala, Self::Hybrid];

    pub fn name(self) -> &'static str {
        match self {
            Self::Elk => "elk",
            Self::Dot => "dot",
            Self::Tala => "tala",
            Self::Hybrid => "hybrid",
        }
    }

    pub fn fit(self) -> bool {
        matches!(self, Self::Tala | Self::Hybrid)
    }

    pub fn place(self, measured: &MeasuredGraph, elk: Option<&Layout>) -> Result<Layout, String> {
        match self {
            Self::Elk | Self::Dot => {
                let output = match self {
                    Self::Elk => diagrs::elk::PlantUml.place(measured, LayoutOptions::default()),
                    _ => diagrs::graphviz::RustGraphviz.place(measured, LayoutOptions::default()),
                }
                .map_err(|issue| issue.message)?;
                Ok(Layout {
                    placed: output.placement,
                    warnings: output
                        .warnings
                        .into_iter()
                        .map(|issue| issue.message)
                        .collect(),
                    frozen_max_delta: None,
                })
            }
            Self::Tala | Self::Hybrid => {
                let frozen = match self {
                    Self::Hybrid => Some(&elk.ok_or("requires successful ELK placement")?.placed),
                    _ => None,
                };
                let result = adapter::Input::new(measured, frozen)?.place(measured, frozen)?;
                Ok(Layout {
                    placed: result.placement,
                    warnings: result.warnings,
                    frozen_max_delta: result.frozen_max_delta,
                })
            }
        }
    }
}

pub fn svg(scene: &Scene) -> Result<Vec<u8>, String> {
    Ok(diagrs::svg::Svg
        .export(scene, &ExportOptions::default())
        .map_err(|error| error.to_string())?
        .bytes)
}

fn point(value: Point) -> [f64; 2] {
    [value.x, value.y]
}
fn rect(value: Rect) -> [f64; 4] {
    [
        value.origin.x,
        value.origin.y,
        value.size.width,
        value.size.height,
    ]
}

pub fn geometry(graph: &MeasuredGraph, placed: &PlacedGraph) -> Result<Value, String> {
    if placed.nodes.len() != graph.nodes.len() || placed.ports.len() != graph.ports.len() {
        return Err("engine changed the node or port inventory".into());
    }
    let mut nodes = Vec::new();
    for node in &graph.nodes {
        let item = placed
            .nodes
            .get(&node.id)
            .ok_or_else(|| format!("missing node {}", node.id.0))?;
        if item.labels.len() != node.labels.len() {
            return Err(format!(
                "label band inventory changed on node {}",
                node.id.0
            ));
        }
        let labels: Vec<_> = item
            .labels
            .iter()
            .zip(&node.labels)
            .map(|(&origin, label)| {
                rect(Rect {
                    origin,
                    size: label.size,
                })
            })
            .collect();
        nodes.push(
            json!({"id": node.id.0, "parent": node.parent.map(|id| id.0),
            "bounds": rect(item.bounds), "labels": labels, "glyph": node.glyph_size().is_some()}),
        );
    }
    let mut ports = Vec::new();
    for port in &graph.ports {
        let item = placed
            .ports
            .get(&port.id)
            .ok_or_else(|| format!("missing port {}", port.id.0))?;
        ports.push(
            json!({"id": port.id.0, "owner": port.owner.0, "anchor": point(item.anchor),
            "side": format!("{:?}", port.side.value), "bounds": rect(item.bounds)}),
        );
    }
    let mut edges = Vec::new();
    for edge in graph.edges.iter().filter(|edge| !edge.hidden) {
        let item = placed
            .edges
            .get(&edge.id)
            .ok_or_else(|| format!("missing edge {}", edge.id.0))?;
        if item.route.len() < 2
            || !item
                .route
                .iter()
                .all(|p| p.x.is_finite() && p.y.is_finite())
        {
            return Err(format!("invalid route {}", edge.id.0));
        }
        let paths = match placed.edge_curves.get(&edge.id) {
            Some(curves) => curves
                .iter()
                .map(|path| path.sample().into_iter().map(point).collect())
                .collect::<Vec<Vec<_>>>(),
            None => vec![item.route.iter().copied().map(point).collect()],
        };
        let label = match (item.label, &edge.label) {
            (Some(origin), Some(label)) => Some(rect(Rect {
                origin,
                size: label.size,
            })),
            (None, Some(_)) => return Err(format!("missing relation label {}", edge.id.0)),
            _ => None,
        };
        edges.push(
            json!({"id": edge.id.0, "source": edge.from.0, "target": edge.to.0,
            "paths": paths, "label": label,
            "anchors": [point(item.route[0]), point(*item.route.last().unwrap())],
            "curved": placed.edge_curves.contains_key(&edge.id)}),
        );
    }
    let notes: Vec<_> = placed
        .notes
        .iter()
        .map(|(id, note)| {
            json!({"id": id, "bounds": rect(note.bounds),
            "leader": note.leader.iter().copied().map(point).collect::<Vec<_>>()})
        })
        .collect();
    Ok(json!({"nodes": nodes, "ports": ports, "edges": edges, "notes": notes}))
}

// The host checks a zero status for parsing, both layout paths, inventory,
// exact frozen delta, and SVG export.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn evaluate() -> u32 {
    for (index, input) in [
        include_str!("fixtures/layered.puml"),
        include_str!("fixtures/nested.puml"),
    ]
    .into_iter()
    .enumerate()
    {
        let offset = index as u32 * 10;
        let Ok(fixture) = Fixture::parse("wasm-control.puml", input.into(), false) else {
            return offset + 1;
        };
        let Ok(elk) = Variant::Elk.place(&fixture.measured, None) else {
            return offset + 2;
        };
        for (variant, code) in [(Variant::Tala, 3), (Variant::Hybrid, 6)] {
            let Ok(layout) = variant.place(&fixture.measured, Some(&elk)) else {
                return offset + code;
            };
            if geometry(&fixture.measured, &layout.placed).is_err()
                || (matches!(variant, Variant::Hybrid) && layout.frozen_max_delta != Some(0.0))
            {
                return offset + code + 1;
            }
            if svg(&fixture.paint(&layout.placed, true)).map_or(true, |s| !s.starts_with(b"<svg "))
            {
                return offset + code + 2;
            }
        }
    }
    0
}
