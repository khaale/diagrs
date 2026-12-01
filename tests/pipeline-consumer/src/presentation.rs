use std::{collections::HashMap, fmt::Write};

use diagrs::{
    graphics::{
        Artifact, ExportError, ExportOptions, Exporter, LayoutEngine, LayoutIssue, LayoutOptions,
        LayoutOutput, Line, OccurrenceId, Point, Presenter, Scene, Size,
    },
    RenderPipeline,
};

use crate::{Inventory, InventoryModel, RelationId};

pub const MEDIA_TYPE: &str = "text/csv";

pub struct InventoryPresenter;

struct ViewNode {
    occurrence: OccurrenceId,
    label: String,
}

struct ViewEdge {
    occurrence: OccurrenceId,
    model_id: RelationId,
    from: OccurrenceId,
    to: OccurrenceId,
}

pub struct InventoryView {
    nodes: Vec<ViewNode>,
    edges: Vec<ViewEdge>,
}

impl InventoryView {
    pub fn relation_at(&self, occurrence: OccurrenceId) -> Option<RelationId> {
        self.edges
            .iter()
            .find(|edge| edge.occurrence == occurrence)
            .map(|edge| edge.model_id)
    }
}

struct MeasuredNode {
    occurrence: OccurrenceId,
    width: f64,
    height: f64,
}

pub struct MeasuredInventory {
    nodes: Vec<MeasuredNode>,
    edges: Vec<(OccurrenceId, OccurrenceId, OccurrenceId)>,
}

pub struct PlacedInventory {
    routes: HashMap<OccurrenceId, (Point, Point)>,
    size: Size,
}

impl Presenter for InventoryPresenter {
    type Family = Inventory;
    type View = InventoryView;
    type Measured = MeasuredInventory;
    type Placement = PlacedInventory;

    fn view(&self, model: &InventoryModel) -> InventoryView {
        let mut occurrences = HashMap::new();
        let nodes = model
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let occurrence = OccurrenceId(index);
                occurrences.insert(node.id, occurrence);
                ViewNode {
                    occurrence,
                    label: node.name.clone(),
                }
            })
            .collect();
        let edges = model
            .relations
            .iter()
            .enumerate()
            .map(|(index, relation)| ViewEdge {
                occurrence: OccurrenceId(model.nodes.len() + index),
                model_id: relation.id,
                from: occurrences[&relation.from],
                to: occurrences[&relation.to],
            })
            .collect();
        InventoryView { nodes, edges }
    }

    fn measure(&self, view: &InventoryView) -> MeasuredInventory {
        MeasuredInventory {
            nodes: view
                .nodes
                .iter()
                .map(|node| MeasuredNode {
                    occurrence: node.occurrence,
                    width: 8.0 * node.label.chars().count() as f64 + 8.0,
                    height: 16.0,
                })
                .collect(),
            edges: view
                .edges
                .iter()
                .map(|edge| (edge.occurrence, edge.from, edge.to))
                .collect(),
        }
    }

    fn paint(&self, view: &InventoryView, placement: &PlacedInventory) -> Scene {
        Scene {
            size: placement.size,
            lines: view
                .edges
                .iter()
                .map(|edge| {
                    let (start, end) = placement.routes[&edge.occurrence];
                    Line {
                        start,
                        end,
                        occurrence: Some(edge.occurrence),
                    }
                })
                .collect(),
            ..Scene::default()
        }
    }
}

pub enum Direction {
    Row,
    Column,
}

impl LayoutEngine<MeasuredInventory, PlacedInventory> for Direction {
    fn place(
        &self,
        measured: &MeasuredInventory,
        options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedInventory>, LayoutIssue> {
        options.validate(self.capabilities())?;
        let mut offset = 0.0;
        let mut anchors = HashMap::new();
        for node in &measured.nodes {
            let (entry, exit, extent) = match self {
                Self::Row => (
                    Point {
                        x: offset,
                        y: node.height / 2.0,
                    },
                    Point {
                        x: offset + node.width,
                        y: node.height / 2.0,
                    },
                    node.width,
                ),
                Self::Column => (
                    Point {
                        x: node.width / 2.0,
                        y: offset,
                    },
                    Point {
                        x: node.width / 2.0,
                        y: offset + node.height,
                    },
                    node.height,
                ),
            };
            anchors.insert(node.occurrence, (entry, exit));
            offset += extent + 12.0;
        }
        let routes = measured
            .edges
            .iter()
            .map(|&(edge, from, to)| (edge, (anchors[&from].1, anchors[&to].0)))
            .collect();
        let size = Size {
            width: anchors.values().map(|(_, p)| p.x).fold(0.0, f64::max) + 10.0,
            height: anchors.values().map(|(_, p)| p.y).fold(0.0, f64::max) + 10.0,
        };
        Ok(LayoutOutput {
            placement: PlacedInventory { routes, size },
            warnings: Vec::new(),
        })
    }
}

pub struct Csv;

impl Exporter for Csv {
    fn export(&self, scene: &Scene, options: &ExportOptions<'_>) -> Result<Artifact, ExportError> {
        options.validate()?;
        let mut csv = String::from("x1,y1,x2,y2\n");
        for line in &scene.lines {
            writeln!(
                csv,
                "{},{},{},{}",
                line.start.x, line.start.y, line.end.x, line.end.y
            )
            .unwrap();
        }
        Ok(Artifact {
            media_type: MEDIA_TYPE.to_owned(),
            bytes: csv.into_bytes(),
        })
    }
}

pub fn pipeline() -> RenderPipeline<InventoryPresenter> {
    let mut pipeline = RenderPipeline::new(InventoryPresenter);
    pipeline.register_engine("row", Direction::Row);
    pipeline.register_engine("column", Direction::Column);
    pipeline.set_default_engine("row");
    pipeline
}
