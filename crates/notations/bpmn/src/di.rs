use diagrs_core::DiagnosticKind;
use diagrs_process::{
    view::{Bounds, Edge, Occurrence, Plane, Shape, Waypoint},
    Model,
};

use crate::{
    ast::{Element, BPMNDI, DC, DI},
    lower::Lowering,
};

impl Lowering<'_> {
    pub(crate) fn diagram(&mut self, diagram: &Element, model: &Model) -> Option<Plane> {
        let id = self.id(diagram, false);
        if id.is_none() && diagram.attribute("id").is_some() {
            return None;
        }
        let mut plane = None;
        for child in self.ast.children(diagram) {
            if child.is(BPMNDI, "BPMNPlane") && plane.is_none() {
                plane = Some(child);
            } else {
                self.unsupported(child);
            }
        }
        let Some(plane) = plane else {
            self.report(
                DiagnosticKind::Analysis,
                "Missing BPMNPlane",
                &diagram.source,
            );
            return None;
        };
        let plane_id = self.id(plane, false);
        if plane_id.is_none() && plane.attribute("id").is_some() {
            return None;
        }
        let process = self.reference(plane, "bpmnElement", "process", |id| {
            model.process(id).is_some()
        })?;
        let mut occurrences = Vec::new();
        for element in self.ast.children(plane) {
            let item = if element.is(BPMNDI, "BPMNShape") {
                self.shape(element, process, model).map(Occurrence::Shape)
            } else if element.is(BPMNDI, "BPMNEdge") {
                self.edge(element, process, model).map(Occurrence::Edge)
            } else {
                self.unsupported(element);
                None
            };
            occurrences.extend(item);
        }
        Some(Plane {
            id: plane_id.map(str::to_owned),
            diagram_id: id.map(str::to_owned),
            diagram_name: diagram.value("name").map(str::to_owned),
            process: process.to_owned(),
            source: plane.source.clone(),
            diagram_source: diagram.source.clone(),
            occurrences,
        })
    }

    fn shape(&mut self, element: &Element, process: &str, model: &Model) -> Option<Shape> {
        let id = self.id(element, false);
        if id.is_none() && element.attribute("id").is_some() {
            return None;
        }
        let node = self.reference(
            element,
            "bpmnElement",
            "node in the plane's process",
            |id| model.node(id).is_some_and(|node| node.process == process),
        )?;
        let mut bounds = None;
        let mut label = None;
        for child in self.ast.children(element) {
            if child.is(DC, "Bounds") && bounds.is_none() {
                bounds = Some(child);
            } else if child.is(BPMNDI, "BPMNLabel") && label.is_none() {
                label = Some(child);
            } else {
                self.unsupported(child);
            }
        }
        let Some(bounds) = bounds else {
            self.report(
                DiagnosticKind::Analysis,
                "Missing shape bounds",
                &element.source,
            );
            return None;
        };
        Some(Shape {
            id: id.map(str::to_owned),
            node: node.to_owned(),
            source: element.source.clone(),
            bounds: self.bounds(bounds)?,
            label_bounds: label.and_then(|label| self.label_bounds(label)),
            marker_visible: self.marker_visible(element),
        })
    }

    fn edge(&mut self, element: &Element, process: &str, model: &Model) -> Option<Edge> {
        let id = self.id(element, false);
        if id.is_none() && element.attribute("id").is_some() {
            return None;
        }
        let flow = self.reference(
            element,
            "bpmnElement",
            "flow in the plane's process",
            |id| model.flow(id).is_some_and(|flow| flow.process == process),
        )?;
        let mut waypoints = Vec::new();
        let mut label = None;
        for child in self.ast.children(element) {
            if child.is(DI, "waypoint") {
                let x = self.number(child, "x", false);
                let y = self.number(child, "y", false);
                waypoints.push(x.zip(y).map(|(x, y)| Waypoint {
                    x,
                    y,
                    source: child.source.clone(),
                }));
            } else if child.is(BPMNDI, "BPMNLabel") && label.is_none() {
                label = Some(child);
            } else {
                self.unsupported(child);
            }
        }
        if waypoints.len() < 2 {
            self.report(
                DiagnosticKind::Analysis,
                "A BPMN edge needs at least two waypoints",
                &element.source,
            );
            return None;
        }
        Some(Edge {
            id: id.map(str::to_owned),
            flow: flow.to_owned(),
            source: element.source.clone(),
            waypoints: waypoints.into_iter().collect::<Option<_>>()?,
            label_bounds: label.and_then(|label| self.label_bounds(label)),
        })
    }

    fn label_bounds(&mut self, label: &Element) -> Option<Bounds> {
        let mut bounds = None;
        for child in self.ast.children(label) {
            if child.is(DC, "Bounds") && bounds.is_none() {
                bounds = Some(child);
            } else {
                self.unsupported(child);
            }
        }
        bounds.and_then(|bounds| self.bounds(bounds))
    }

    fn bounds(&mut self, element: &Element) -> Option<Bounds> {
        let x = self.number(element, "x", false);
        let y = self.number(element, "y", false);
        let width = self.number(element, "width", true);
        let height = self.number(element, "height", true);
        Some(Bounds {
            x: x?,
            y: y?,
            width: width?,
            height: height?,
            source: element.source.clone(),
        })
    }

    fn number(&mut self, element: &Element, name: &str, nonnegative: bool) -> Option<f64> {
        let Some(attribute) = element.attribute(name) else {
            self.report(
                DiagnosticKind::Analysis,
                format!("Missing geometry attribute {name}"),
                &element.source,
            );
            return None;
        };
        if let Ok(value) = attribute.value.trim().parse::<f64>() {
            if value.is_finite() && (!nonnegative || value >= 0.0) {
                return Some(value);
            }
        }
        self.report(
            DiagnosticKind::Analysis,
            format!("Invalid geometry attribute {name}"),
            &attribute.source,
        );
        None
    }

    fn marker_visible(&mut self, element: &Element) -> Option<bool> {
        let attribute = element.attribute("isMarkerVisible")?;
        match attribute.value.trim() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => {
                self.report(
                    DiagnosticKind::Analysis,
                    "Invalid isMarkerVisible value",
                    &attribute.source,
                );
                None
            }
        }
    }
}
