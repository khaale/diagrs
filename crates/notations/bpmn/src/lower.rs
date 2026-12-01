use std::collections::HashMap;

use diagrs_core::{Block, Diagnostic, DiagnosticKind, Origin, SourceSpan};
use diagrs_process::{
    view::AuthoredPlanes, Model, Node, NodeKind, Process, ProcessFamily, SequenceFlow,
};

use crate::ast::{Ast, Element, BPMNDI, MODEL};

pub(crate) fn analyze(ast: &Ast) -> Block {
    let mut lower = Lowering::new(ast);
    let mut model = Model::default();
    let mut flows = Vec::new();
    let mut diagrams = Vec::new();

    for element in ast.children(ast.root()) {
        if element.is(MODEL, "process") {
            lower.process(element, &mut model, &mut flows);
        } else if element.is(BPMNDI, "BPMNDiagram") {
            diagrams.push(element);
        } else if !element.is(MODEL, "documentation") {
            lower.unsupported(element);
        }
    }
    for (process, element) in flows {
        lower.flow(process, element, &mut model);
    }
    lower.validate_node_references(&model);
    let planes: Vec<_> = diagrams
        .into_iter()
        .filter_map(|diagram| lower.diagram(diagram, &model))
        .collect();
    let block = Block::new::<ProcessFamily>(ast.root().source.clone(), model)
        .with_diagnostics(lower.diagnostics);
    if planes.is_empty() {
        block
    } else {
        block.with_presentation(AuthoredPlanes { planes })
    }
}

pub(crate) struct Lowering<'a> {
    pub(crate) ast: &'a Ast,
    ids: HashMap<&'a str, usize>,
    node_references: Vec<(&'a str, &'a Element)>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Lowering<'a> {
    fn new(ast: &'a Ast) -> Self {
        let mut ids = HashMap::new();
        for attribute in ast
            .elements()
            .iter()
            .filter(|element| matches!(element.namespace.as_deref(), Some(MODEL | BPMNDI)))
            .filter_map(|element| element.attribute("id"))
        {
            *ids.entry(attribute.value.trim()).or_insert(0) += 1;
        }
        Self {
            ast,
            ids,
            node_references: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    fn process(
        &mut self,
        element: &'a Element,
        model: &mut Model,
        flows: &mut Vec<(&'a str, &'a Element)>,
    ) {
        let Some(id) = self.id(element, true) else {
            return;
        };
        model
            .insert_process(Process {
                id: id.into(),
                name: element.value("name").map(str::to_owned),
                origin: Origin::direct(element.source.clone()),
            })
            .expect("validated process identity");
        for child in self.ast.children(element) {
            if child.is(MODEL, "sequenceFlow") {
                flows.push((id, child));
            } else if let Some(kind) = node_kind(child) {
                self.node(id, child, kind, model);
            } else if !child.is(MODEL, "documentation") {
                self.unsupported(child);
            }
        }
    }

    fn node(&mut self, process: &str, element: &'a Element, kind: NodeKind, model: &mut Model) {
        self.report_children(element, &["incoming", "outgoing", "documentation"]);
        let Some(id) = self.id(element, true) else {
            return;
        };
        model
            .insert_node(Node {
                id: id.into(),
                process: process.into(),
                kind,
                name: element.value("name").map(str::to_owned),
                origin: Origin::direct(element.source.clone()),
            })
            .expect("validated node identity and process");
        self.node_references.extend(
            self.ast
                .children(element)
                .filter(|child| child.flow_reference.is_some())
                .map(|child| (id, child)),
        );
    }

    fn flow(&mut self, process: &str, element: &Element, model: &mut Model) {
        self.report_children(element, &["documentation"]);
        let id = self.id(element, true);
        let in_process = |id: &str| model.node(id).is_some_and(|node| node.process == process);
        let source = self.reference(element, "sourceRef", "node in the same process", in_process);
        let target = self.reference(element, "targetRef", "node in the same process", in_process);
        let (Some(id), Some(source), Some(target)) = (id, source, target) else {
            return;
        };
        model
            .insert_flow(SequenceFlow {
                id: id.into(),
                process: process.into(),
                source: source.into(),
                target: target.into(),
                name: element.value("name").map(str::to_owned),
                origin: Origin::direct(element.source.clone()),
            })
            .expect("validated flow identity and endpoints");
    }

    fn report_children(&mut self, element: &Element, supported: &[&str]) {
        for child in self.ast.children(element) {
            if child.namespace.as_deref() != Some(MODEL)
                || !supported.contains(&child.name.as_str())
            {
                self.unsupported(child);
            }
        }
    }

    fn validate_node_references(&mut self, model: &Model) {
        for (node_id, element) in std::mem::take(&mut self.node_references) {
            self.report_children(element, &[]);
            let reference = element
                .flow_reference
                .as_ref()
                .expect("BPMN flow reference");
            let incoming = element.name == "incoming";
            let flow = self
                .local_reference(&reference.value, reference.reference_namespace.as_deref())
                .and_then(|id| model.flow(id));
            if flow.is_none_or(|flow| {
                let endpoint = if incoming { &flow.target } else { &flow.source };
                endpoint != node_id
            }) {
                self.report(
                    DiagnosticKind::Resolution,
                    format!(
                        "{} {:?} does not resolve to an {} sequence flow for {node_id:?}",
                        element.name, reference.value, element.name,
                    ),
                    &reference.source,
                );
            }
        }
    }

    pub(crate) fn id<'e>(&mut self, element: &'e Element, required: bool) -> Option<&'e str> {
        if let Some(attribute) = element.attribute("id") {
            let id = attribute.value.trim();
            let message = if id.is_empty() {
                "Empty BPMN id".to_owned()
            } else if self.ids[id] > 1 {
                format!("Duplicate BPMN id {id:?}")
            } else {
                return Some(id);
            };
            self.report(DiagnosticKind::Analysis, message, &attribute.source);
        } else if required {
            self.report(DiagnosticKind::Analysis, "Missing BPMN id", &element.source);
        }
        None
    }

    pub(crate) fn reference<'e>(
        &mut self,
        element: &'e Element,
        name: &str,
        expected: &str,
        resolves: impl FnOnce(&str) -> bool,
    ) -> Option<&'e str> {
        let Some(attribute) = element.attribute(name) else {
            self.report(
                DiagnosticKind::Resolution,
                format!("Missing {name}"),
                &element.source,
            );
            return None;
        };
        let value = attribute.value.trim();
        let local = self.local_reference(value, attribute.reference_namespace.as_deref());
        if let Some(id) = local.filter(|id| resolves(id)) {
            return Some(id);
        }
        self.report(
            DiagnosticKind::Resolution,
            format!("{name} {value:?} does not resolve to a {expected}"),
            &attribute.source,
        );
        None
    }

    fn local_reference<'e>(&self, value: &'e str, namespace: Option<&str>) -> Option<&'e str> {
        match value.split_once(':') {
            None => Some(value),
            Some((_, local)) => namespace
                .filter(|uri| Some(*uri) == self.ast.root().value("targetNamespace").map(str::trim))
                .map(|_| local),
        }
    }

    pub(crate) fn unsupported(&mut self, element: &Element) {
        self.report(
            DiagnosticKind::Unsupported,
            format!("Unsupported BPMN XML element {}", element.name),
            &element.source,
        );
    }

    pub(crate) fn report(
        &mut self,
        kind: DiagnosticKind,
        message: impl Into<String>,
        span: &SourceSpan,
    ) {
        self.diagnostics
            .push(Diagnostic::located(kind, message, span.clone()));
    }
}

fn node_kind(element: &Element) -> Option<NodeKind> {
    if element.namespace.as_deref() != Some(MODEL) {
        return None;
    }
    match element.name.as_str() {
        "startEvent" => Some(NodeKind::StartEvent),
        "endEvent" => Some(NodeKind::EndEvent),
        "task" => Some(NodeKind::Task),
        "exclusiveGateway" => Some(NodeKind::ExclusiveGateway),
        _ => None,
    }
}
