use std::collections::HashMap;

use diagrs_core::{Block, Diagnostic, DiagnosticKind, EngineRequest, Family, Origin};
use diagrs_structural::{
    Declaration as ElementDeclaration, Direction, ElementId, ElementKind, Model, PortKind,
    Presentation, Relation, RelationKind, Structural, StyleProperty,
};

use crate::{
    ast::{
        Arrow, ArrowHeads, Ast, Declaration, DeclarationKind, DirectionHint, Endpoint, Node,
        NodeKind, Visibility,
    },
    ExpandedBlock,
};

impl ExpandedBlock {
    pub fn analyze(&self) -> Block {
        self.parse().analyze()
    }
}

impl Ast<'_> {
    /// Analyze the syntax, recovering the structural inventory wherever possible.
    pub fn analyze(&self) -> Block {
        let expanded = self.expanded;
        let (family, kind, message) = match self.diagram_kind() {
            DiagramKind::Component => return Lowerer::new(expanded).lower(self),
            DiagramKind::Sequence => (
                Some("diagrs.sequence"),
                DiagnosticKind::Unsupported,
                "Sequence analysis is outside the component subset",
            ),
            DiagramKind::OtherStructural => (
                Some(Structural::KEY),
                DiagnosticKind::Unsupported,
                "The structural block is outside the component subset",
            ),
            DiagramKind::Unknown => (
                None,
                DiagnosticKind::Unrecognized,
                "Could not identify the diagram family",
            ),
        };
        Block::unavailable(
            family,
            expanded.source.clone(),
            Diagnostic::located(kind, message, expanded.source.clone()),
        )
        .with_diagnostics(
            expanded
                .diagnostics
                .iter()
                .cloned()
                .chain(recovery_diagnostics(self)),
        )
    }

    fn diagram_kind(&self) -> DiagramKind {
        let mut sequence = false;
        let mut structural = false;
        for node in self.nodes() {
            match &node.kind {
                NodeKind::Declaration(_) => return DiagramKind::Component,
                NodeKind::Relation(arrow) if arrow.left.bracketed || arrow.right.bracketed => {
                    return DiagramKind::Component
                }
                NodeKind::Relation(arrow)
                    if arrow.direction.is_none()
                        && arrow.heads != ArrowHeads::None
                        && !arrow.token.contains('.') =>
                {
                    sequence = true
                }
                NodeKind::Relation(_) => structural = true,
                NodeKind::Recovery { .. } => {
                    let line = self.expanded.text.slice(&node.span).unwrap();
                    let keyword = line.split_whitespace().next().unwrap_or_default();
                    match keyword {
                        "component" | "package" | "interface" | "()" | "port" | "portin"
                        | "portout" => {
                            return DiagramKind::Component;
                        }
                        "class" | "object" | "rectangle" | "node" | "usecase" | "database" => {
                            structural = true
                        }
                        "participant" | "boundary" | "control" | "activate" | "deactivate"
                        | "alt" | "loop" => {
                            sequence = true;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        if structural {
            DiagramKind::OtherStructural
        } else if sequence {
            DiagramKind::Sequence
        } else {
            DiagramKind::Unknown
        }
    }
}

enum DiagramKind {
    Component,
    Sequence,
    OtherStructural,
    Unknown,
}

fn recovery_diagnostics<'a>(ast: &'a Ast<'_>) -> impl Iterator<Item = Diagnostic> + 'a {
    ast.nodes.iter().filter_map(|node| match &node.kind {
        NodeKind::Recovery { diagnostic } => Some(diagnostic.clone()),
        _ => None,
    })
}

type Scope = Option<ElementId>;

#[derive(Clone, Copy)]
struct NamedElement {
    id: ElementId,
    bracketed_placeholder: bool,
}

struct Lowerer<'a> {
    expanded: &'a ExpandedBlock,
    model: Model,
    presentation: Presentation,
    diagnostics: Vec<Diagnostic>,
    names: HashMap<String, NamedElement>,
    containers: Vec<Scope>,
}

impl<'a> Lowerer<'a> {
    fn new(expanded: &'a ExpandedBlock) -> Self {
        Self {
            expanded,
            model: Model::default(),
            presentation: Presentation::default(),
            diagnostics: expanded.diagnostics.clone(),
            names: HashMap::new(),
            containers: Vec::new(),
        }
    }

    fn lower(mut self, ast: &Ast) -> Block {
        self.diagnostics.extend(recovery_diagnostics(ast));
        let mut engine_request = None;
        for Node { span, kind } in &ast.nodes {
            let origin = self.expanded.origin(span).unwrap();
            let parent = self.containers.last().copied().flatten();
            let usable_scope = self.containers.is_empty() || parent.is_some();
            match kind {
                NodeKind::Declaration(declaration) => {
                    let element = if usable_scope {
                        self.declare(declaration, parent, origin)
                    } else {
                        None
                    };
                    if declaration.opens_container {
                        self.containers.push(element);
                    }
                }
                NodeKind::CloseContainer => {
                    self.containers.pop();
                }
                NodeKind::Relation(arrow) if usable_scope => self.relate(parent, arrow, origin),
                NodeKind::LayoutRequest(name) => {
                    engine_request = Some(EngineRequest {
                        name: name.clone(),
                        origin: origin.clone(),
                    });
                }
                NodeKind::StyleProperty {
                    selectors,
                    name,
                    value,
                } => {
                    self.presentation.styles.push(StyleProperty {
                        selectors: selectors.clone(),
                        name: name.clone(),
                        value: value.clone(),
                        origin: origin.clone(),
                    });
                }
                _ => {}
            }
        }
        crate::styles::resolve(&self.model, &mut self.presentation);
        Block::new::<Structural>(self.expanded.source.clone(), self.model)
            .with_presentation(self.presentation)
            .with_engine_request(engine_request)
            .with_diagnostics(self.diagnostics)
    }

    fn declare(&mut self, declaration: &Declaration, parent: Scope, origin: &Origin) -> Scope {
        let kind = match declaration.kind {
            DeclarationKind::Package => ElementKind::Package,
            DeclarationKind::Component => ElementKind::Component,
            DeclarationKind::Interface => ElementKind::Interface,
            DeclarationKind::Port => ElementKind::Port(PortKind::Bidirectional),
            DeclarationKind::PortIn => ElementKind::Port(PortKind::Input),
            DeclarationKind::PortOut => ElementKind::Port(PortKind::Output),
        };
        let key = declaration.alias.as_ref().unwrap_or(&declaration.name);
        if let Some(named) = self.names.get(key).copied() {
            let element = self.model.element(named.id).unwrap();
            if element.kind == kind {
                if named.bracketed_placeholder {
                    self.model.declare_implicit(
                        named.id,
                        declaration.name.clone(),
                        declaration.alias.clone(),
                        declaration.stereotypes.clone(),
                        origin.clone(),
                    );
                    self.names.get_mut(key).unwrap().bracketed_placeholder = false;
                    return Some(named.id);
                }
                if !element.implicit
                    && element.name == declaration.name
                    && element.alias == declaration.alias
                    && element.roles == declaration.stereotypes
                {
                    return Some(named.id);
                }
            }
            self.problem(
                DiagnosticKind::Resolution,
                format!("Conflicting declaration of {key}"),
                origin,
            );
            return None;
        }
        let id = self.model.add_element(
            kind,
            parent,
            declaration.name.clone(),
            ElementDeclaration::Explicit {
                alias: declaration.alias.clone(),
                roles: declaration.stereotypes.clone(),
            },
            origin.clone(),
        );
        if let Some(id) = id {
            self.names.insert(
                key.clone(),
                NamedElement {
                    id,
                    bracketed_placeholder: false,
                },
            );
        } else {
            self.problem(
                DiagnosticKind::Resolution,
                format!("Invalid owner for {key}"),
                origin,
            );
        }
        id
    }

    fn relate(&mut self, scope: Scope, arrow: &Arrow, origin: &Origin) {
        let left = self.endpoint(scope, &arrow.left, origin);
        let right = self.endpoint(scope, &arrow.right, origin);
        let (from, to, kind) = match arrow.heads {
            ArrowHeads::None => (left, right, RelationKind::Link),
            ArrowHeads::Left => (right, left, RelationKind::Dependency),
            ArrowHeads::Right => (left, right, RelationKind::Dependency),
            ArrowHeads::Both => (left, right, RelationKind::Bidirectional),
        };
        let direction =
            arrow.direction.map(
                |direction| match (direction, arrow.heads == ArrowHeads::Left) {
                    (DirectionHint::Left, false) | (DirectionHint::Right, true) => Direction::Left,
                    (DirectionHint::Right, false) | (DirectionHint::Left, true) => Direction::Right,
                    (DirectionHint::Up, false) | (DirectionHint::Down, true) => Direction::Up,
                    (DirectionHint::Down, false) | (DirectionHint::Up, true) => Direction::Down,
                },
            );
        self.model.add_relation(Relation {
            from,
            to,
            kind,
            label: arrow.label.clone(),
            hidden: arrow.visibility == Visibility::Hidden,
            direction,
            origin: origin.clone(),
        });
    }

    fn endpoint(&mut self, scope: Scope, endpoint: &Endpoint, origin: &Origin) -> ElementId {
        if let Some(named) = self.names.get(&endpoint.name) {
            return named.id;
        }
        let kind = if endpoint.bracketed {
            ElementKind::Component
        } else {
            ElementKind::Interface
        };
        let id = self
            .model
            .add_element(
                kind,
                scope,
                endpoint.name.clone(),
                ElementDeclaration::Implicit,
                origin.clone(),
            )
            .unwrap();
        self.names.insert(
            endpoint.name.clone(),
            NamedElement {
                id,
                bracketed_placeholder: endpoint.bracketed,
            },
        );
        id
    }

    fn problem(&mut self, kind: DiagnosticKind, message: impl Into<String>, origin: &Origin) {
        self.diagnostics.push(Diagnostic::located(
            kind,
            message,
            origin.location().clone(),
        ));
    }
}
