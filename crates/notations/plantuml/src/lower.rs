use std::collections::{HashMap, HashSet};

use diagrs_core::{Block, Diagnostic, DiagnosticKind, EngineRequest, Family, Origin};
use diagrs_structural::{
    ComponentStyle, Declaration as ElementDeclaration, Direction, ElementId, ElementKind,
    LabelAlignment, Model, PortKind, Presentation, Relation, RelationId, RelationKind, Sockets,
    Structural, Symbol,
};

use diagrs_core::{Styled, VisualGroup};

use crate::{
    ast::{
        shared::Command, Arrow, ArrowHeads, Ast, Declaration, DeclarationKind, DiagramKind,
        Endpoint, Node, NodeKind, Visibility,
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
        crate::images::resolve(
            self.lower(),
            &crate::BundledLibraries,
            crate::InputPermissions::default(),
            &mut crate::preprocess::Budget::new(crate::ExpansionLimits::default()),
        )
    }

    pub(crate) fn lower(&self) -> Block {
        let (selector, diagnostics) = self.expanded.layout_comments.selector(self.expanded);
        self.lower_block()
            .with_notation(crate::NOTATION)
            .with_source_engine_override(selector)
            .with_diagnostics(diagnostics)
    }

    fn lower_block(&self) -> Block {
        let expanded = self.expanded;
        if let Some(annotation) = crate::creole::catalog_document(expanded) {
            let mut presentation = Presentation::default();
            presentation.document.annotations.push(annotation);
            return Block::new::<Structural>(expanded.source.clone(), Model::default())
                .with_presentation(presentation)
                .with_diagnostics(expanded.diagnostics.clone());
        }
        let (family, kind, message) = match self.diagram_kind() {
            DiagramKind::Component => return Lowerer::new(expanded).lower(self),
            DiagramKind::Sequence => return crate::sequence_lower::lower(self),
            DiagramKind::Activity | DiagramKind::State | DiagramKind::Timing => {
                return crate::behavioral::lower(self);
            }
            DiagramKind::Class
            | DiagramKind::Object
            | DiagramKind::UseCase
            | DiagramKind::Deployment => {
                return crate::structural_uml::lower(self);
            }
            DiagramKind::OtherStructural => (
                Some(Structural::KEY),
                DiagnosticKind::Unsupported,
                "The structural block is outside the component subset",
            ),
            DiagramKind::Unknown
                if self.nodes.iter().any(|node| {
                    matches!(
                        node.kind,
                        NodeKind::Shared(Command::Annotation {
                            kind: diagrs_core::AnnotationKind::Note,
                            ..
                        })
                    )
                }) && self
                    .nodes
                    .iter()
                    .all(|node| !matches!(node.kind, NodeKind::Recovery { .. })) =>
            {
                return Lowerer::new(expanded).lower(self);
            }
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
    scopes: Vec<bool>,
    groups: Vec<VisualGroup<ElementId>>,
    inline: HashMap<ElementId, (String, Origin)>,
    component_style: Option<Styled<ComponentStyle>>,
    legacy_arrow_stroke: diagrs_core::ElementStyle,
}

impl<'a> Lowerer<'a> {
    fn new(expanded: &'a ExpandedBlock) -> Self {
        Self {
            expanded,
            model: Model::default(),
            presentation: Presentation {
                default_direction: Some(Direction::Down),
                ..Presentation::default()
            },
            diagnostics: expanded.diagnostics.clone(),
            names: HashMap::new(),
            containers: Vec::new(),
            scopes: Vec::new(),
            groups: Vec::new(),
            inline: HashMap::new(),
            component_style: None,
            legacy_arrow_stroke: diagrs_core::ElementStyle::default(),
        }
    }

    fn lower(mut self, ast: &Ast) -> Block {
        self.diagnostics.extend(recovery_diagnostics(ast));
        self.presentation.conventional_layout = Some(crate::ast::conventional_layout(ast));
        self.presentation.styles = crate::styles::rules(ast);
        self.legacy_arrow_stroke = crate::styles::legacy_arrow_stroke(&self.presentation.styles);
        self.presentation.relation_style =
            crate::styles::resolve(&self.presentation.styles, "componentdiagram", "arrow", &[]);
        self.presentation.relation_style.fill =
            crate::styles::edge_background(&self.presentation.styles, "componentdiagram");
        self.presentation.relation_style.fill_end = None;
        use crate::visibility::{self, Selector};
        let mut engine_request = None;
        let mut package_declarations = Vec::new();
        let mut visibility_rules = Vec::new();
        self.presentation.sideways = ast.nodes().iter().rev().find_map(|node| {
            if let NodeKind::Shared(Command::Orientation { sideways }) = node.kind {
                Some(Styled {
                    value: sideways,
                    origin: ast.expanded.origin(&node.span).unwrap().clone(),
                })
            } else {
                None
            }
        });
        let note_aliases = crate::shared::NoteAliases::new(ast);
        let mut note_links = Vec::new();
        let mut relationship_positions = std::collections::BTreeMap::new();
        let mut entity_positions = std::collections::BTreeMap::new();
        for node in &ast.nodes {
            let Node { span, kind, .. } = node;
            let origin = node.origin(self.expanded).unwrap();
            let parent = self.containers.last().copied().flatten();
            let usable_scope = self.containers.is_empty() || parent.is_some();
            match kind {
                NodeKind::Declaration(declaration) => {
                    let element = if usable_scope {
                        self.declare(declaration, parent, origin)
                    } else {
                        None
                    };
                    if let Some(id) = element {
                        entity_positions.insert(span.bytes().start, id);
                        if declaration.kind == DeclarationKind::Package
                            && declaration.opens_container
                        {
                            package_declarations.push((id, origin));
                        }
                        let rich = crate::creole::label(
                            self.expanded,
                            span,
                            &declaration.name,
                            false,
                            true,
                        );
                        if crate::creole::styled(&rich, &declaration.name) {
                            self.presentation.rich_elements.insert(id, rich);
                        }
                        if !matches!(
                            declaration.kind,
                            DeclarationKind::Port
                                | DeclarationKind::PortIn
                                | DeclarationKind::PortOut
                        ) {
                            let rectangle = declaration.kind == DeclarationKind::Rectangle;
                            if let Some(bands) =
                                crate::shared::label_bands(&declaration.name, rectangle)
                            {
                                self.presentation.label_bands.insert(id, bands);
                            }
                        }
                        if let Some(group) = self.groups.last_mut() {
                            if !group.members.contains(&id) {
                                group.members.push(id);
                            }
                        }
                        if let Some(color) = &declaration.color {
                            self.inline.insert(id, (color.clone(), origin.clone()));
                        }
                    }
                    if declaration.opens_container {
                        self.scopes.push(false);
                        self.containers.push(element);
                    }
                }
                NodeKind::CloseContainer => match self.scopes.pop() {
                    Some(true) => self
                        .presentation
                        .document
                        .groups
                        .push(self.groups.pop().unwrap()),
                    Some(false) => {
                        self.containers.pop();
                    }
                    None => {}
                },
                NodeKind::Relation(arrow) if usable_scope => {
                    if arrow.label.is_none() {
                        let sideways = self
                            .presentation
                            .sideways
                            .as_ref()
                            .is_some_and(|side| side.value);
                        if let Some(link) = note_aliases.link(
                            &arrow.left.name,
                            &arrow.right.name,
                            &arrow.token,
                            sideways,
                        ) {
                            note_links.push((link, origin));
                            continue;
                        }
                    }
                    let index = self.model.relations().len();
                    let element_count = self.model.elements().len();
                    self.relate(parent, arrow, origin);
                    if let Some(element) = self
                        .model
                        .elements()
                        .last()
                        .filter(|_| self.model.elements().len() > element_count)
                    {
                        entity_positions.insert(span.bytes().start, element.id);
                    }
                    if self.model.relations().len() > index {
                        relationship_positions.insert(span.bytes().start, index);
                        if let Some(label) = &arrow.label {
                            let rich = crate::creole::relation_label(self.expanded, span, label);
                            if crate::creole::styled(&rich, label) {
                                self.presentation
                                    .rich_relations
                                    .insert(RelationId(index), rich);
                            }
                        }
                    }
                }
                NodeKind::LayoutRequest(name) => {
                    engine_request = Some(EngineRequest {
                        name: name.clone(),
                        origin: origin.clone(),
                    });
                }
                NodeKind::Shared(Command::SkinParam { scope, name, value })
                    if scope.is_empty() && name.eq_ignore_ascii_case("componentStyle") =>
                {
                    self.component_style = Some(Styled {
                        value: match value.to_ascii_lowercase().as_str() {
                            "uml1" => ComponentStyle::Uml1,
                            "rectangle" => ComponentStyle::Rectangle,
                            _ => ComponentStyle::Uml2,
                        },
                        origin: origin.clone(),
                    });
                }
                NodeKind::Shared(Command::Visibility {
                    show,
                    selector,
                    entity_only,
                }) => {
                    let selector = Selector::parse(selector, *entity_only);
                    if let Selector::Portion { target, portion } = selector {
                        if visibility::stereotype_portion(portion)
                            && !target.is_empty()
                            && visibility::role(target).is_none()
                            && !visibility::is_classifier_kind(target, false)
                            && !visibility::portion_name(target)
                                .is_some_and(|name| self.names.contains_key(name))
                        {
                            self.problem(
                                DiagnosticKind::Resolution,
                                "Unknown stereotype portion selector",
                                origin,
                            );
                            continue;
                        }
                    }
                    visibility_rules.push((*show, selector, origin));
                }
                NodeKind::Shared(Command::Orientation { .. }) => {}
                NodeKind::Shared(Command::GroupStart {
                    label,
                    sequence: false,
                    ..
                }) => {
                    self.scopes.push(true);
                    self.groups.push(VisualGroup {
                        label: label.clone(),
                        members: Vec::new(),
                        origin: origin.clone(),
                    });
                }
                NodeKind::Shared(
                    Command::GroupStart { sequence: true, .. } | Command::GroupEnd,
                ) => {
                    self.problem(
                        DiagnosticKind::Unsupported,
                        "Sequence box in structural diagram",
                        origin,
                    );
                }
                _ => {}
            }
        }
        for group in &self.groups {
            self.diagnostics.push(Diagnostic::located(
                DiagnosticKind::Syntax,
                "Missing end for together group",
                group.origin.location().clone(),
            ));
        }
        (
            self.presentation.document.canvas,
            self.presentation.document.canvas_decoration,
        ) = crate::styles::canvas(&self.presentation.styles, "componentdiagram");
        let compounds: HashSet<_> = self
            .model
            .elements()
            .iter()
            .filter_map(|element| element.parent)
            .collect();
        for element in self.model.elements() {
            if let Some(label) = crate::shared::label_override(&element.name) {
                self.presentation.element_labels.insert(element.id, label);
            }
            let kind = match element.kind {
                ElementKind::Component => "component",
                ElementKind::Package => "package",
                ElementKind::Interface => "interface",
                ElementKind::Rectangle => "rectangle",
                ElementKind::Symbol(Symbol::ActorBusiness) => "actor",
                ElementKind::Symbol(Symbol::UseCaseBusiness) => "usecase",
                ElementKind::Symbol(symbol) => symbol.key(),
                ElementKind::Port(_) => "port",
            };
            let aliased = element
                .alias
                .as_deref()
                .is_some_and(|alias| alias != element.name);
            let compound = compounds.contains(&element.id);
            let (mut effective, alignment) = crate::styles::description_style(
                &self.presentation.styles,
                kind,
                &element.roles,
                aliased,
                compound,
            );
            if element.kind == ElementKind::Package
                || element.kind == ElementKind::Symbol(Symbol::Folder) && compound
            {
                let folder = diagrs_core::Styled {
                    value: diagrs_core::PackageShape::Folder,
                    origin: element.origin.clone(),
                };
                if element.kind == ElementKind::Package && !compound {
                    effective.package_shape = Some(folder);
                } else {
                    effective.package_shape.get_or_insert(folder);
                }
            }
            let alignment = alignment.or_else(|| {
                matches!(
                    element.kind,
                    ElementKind::Component | ElementKind::Rectangle | ElementKind::Symbol(_)
                )
                .then_some(LabelAlignment::Center)
                .or_else(|| {
                    (compound
                        && element.kind == ElementKind::Package
                        && effective
                            .package_shape
                            .as_ref()
                            .is_some_and(|shape| !shape.value.has_tab()))
                    .then_some(LabelAlignment::Center)
                })
            });
            if let Some(alignment) = alignment {
                self.presentation
                    .label_alignments
                    .insert(element.id, alignment);
            }
            if let Some((token, origin)) = self.inline.remove(&element.id) {
                if let Err(diagnostic) =
                    crate::styles::inline_colors(&mut effective, &token, &origin)
                {
                    self.diagnostics.push(diagnostic);
                }
            }
            if effective.fill.is_some()
                || effective.transparent_fill.is_some()
                || effective.stroke_width.is_some()
                || effective.dash.is_some()
                || effective.corner_radius.is_some()
                || effective.diagonal_corner.is_some()
                || effective.shadow.is_some()
                || effective.wrap_width.is_some()
                || effective.minimum_width.is_some()
                || effective.font_emphasis.is_some()
                || effective.hyperlink_paint().is_some()
                || effective.package_shape.is_some()
                || effective.stroke.is_some()
                || effective.has_transparent_stroke()
                || effective.text.is_some()
                || effective.font_size.is_some()
                || effective.font_name.is_some()
                || effective.stereotype_text.is_some()
                || effective.stereotype_size.is_some()
            {
                self.presentation.elements.insert(element.id, effective);
            }
        }
        for (index, relation) in self.model.relations().iter().enumerate() {
            if let Some(label) = relation
                .label
                .as_deref()
                .filter(|label| !label.contains("__"))
                .and_then(crate::shared::label_override)
            {
                self.presentation
                    .relation_labels
                    .insert(RelationId(index), label);
            }
        }
        crate::shared::collect(
            ast,
            &mut self.presentation.document,
            |_, name| self.names.get(name).map(|named| named.id),
            &mut self.diagnostics,
            &self.presentation.styles,
            "componentdiagram",
        );
        crate::shared::bind_relationship_notes(
            ast,
            &mut self.presentation.document,
            &relationship_positions,
            &mut self.diagnostics,
        );
        crate::shared::bind_recent_entity_notes(
            ast,
            &mut self.presentation.document,
            &entity_positions,
            &mut self.diagnostics,
        );
        for (link, origin) in note_links {
            if let Some(target) = self.names.get(link.target) {
                link.bind(&mut self.presentation.document, target.id);
            } else {
                self.problem(
                    DiagnosticKind::Resolution,
                    "Unknown named note link target",
                    origin,
                );
            }
        }
        let note_targets = self
            .presentation
            .document
            .annotations
            .iter()
            .filter(|note| note.kind == diagrs_core::AnnotationKind::Note)
            .flat_map(|note| note.targets.iter().copied());
        let edge_targets = self
            .model
            .relations()
            .iter()
            .flat_map(|edge| [edge.from, edge.to]);
        let mut linked = HashSet::new();
        for id in note_targets.chain(edge_targets) {
            linked.insert(id);
            linked.extend(self.model.ancestors(id).map(|element| element.id));
        }
        for (show, selector, origin) in visibility_rules {
            match selector {
                Selector::Portion { target, portion }
                    if visibility::stereotype_portion(portion) =>
                {
                    let role = visibility::role(target);
                    if target.is_empty() || role.is_some() {
                        for element in self
                            .model
                            .elements()
                            .iter()
                            .filter(|element| !element.roles.is_empty())
                        {
                            visibility::apply_label_rule(
                                self.presentation
                                    .visible_roles
                                    .entry(element.id)
                                    .or_insert_with(|| element.roles.clone()),
                                &element.roles,
                                role,
                                show,
                            );
                        }
                    }
                }
                Selector::Portion { .. } | Selector::Unsupported => self.problem(
                    DiagnosticKind::Unsupported,
                    "Unsupported structural visibility selector",
                    origin,
                ),
                Selector::Tag => {}
                selector => {
                    for element in self.model.elements() {
                        let name = element.alias.as_deref().unwrap_or(&element.name);
                        if selector.entity_matches(
                            name,
                            &element.roles,
                            linked.contains(&element.id),
                        ) {
                            if show {
                                self.presentation.hidden.remove(&element.id);
                            } else {
                                self.presentation.hidden.insert(element.id);
                            }
                        }
                    }
                }
            }
        }
        for (subject, declaration) in package_declarations {
            for (hint, span) in self
                .expanded
                .layout_comments
                .for_package(self.expanded, declaration)
            {
                let settings = self
                    .presentation
                    .package_placement
                    .entry(subject)
                    .or_default();
                if let Err(diagnostic) =
                    crate::layout_directives::apply_hint(settings, hint, span, |name| {
                        crate::layout_directives::resolve_component_package(
                            &self.model,
                            subject,
                            name,
                        )
                    })
                {
                    self.presentation
                        .package_layout_diagnostics
                        .push(diagnostic);
                }
            }
        }
        Block::new::<Structural>(self.expanded.source.clone(), self.model)
            .with_presentation(self.presentation)
            .with_engine_request(engine_request)
            .with_diagnostics(self.diagnostics)
    }

    fn declare(&mut self, declaration: &Declaration, parent: Scope, origin: &Origin) -> Scope {
        let kind = match declaration.kind {
            DeclarationKind::Package => ElementKind::Package,
            DeclarationKind::Component => ElementKind::Component,
            DeclarationKind::Rectangle => ElementKind::Rectangle,
            DeclarationKind::Interface => ElementKind::Interface,
            DeclarationKind::Symbol(symbol) => ElementKind::Symbol(symbol),
            DeclarationKind::Port => ElementKind::Port(PortKind::Bidirectional),
            DeclarationKind::PortIn => ElementKind::Port(PortKind::Input),
            DeclarationKind::PortOut => ElementKind::Port(PortKind::Output),
        };
        let key = declaration.alias.as_ref().unwrap_or(&declaration.name);
        let name = match kind {
            ElementKind::Rectangle => rectangle_title(&declaration.name),
            _ => &declaration.name,
        };
        if let Some(named) = self.names.get(key).copied() {
            if !named.bracketed_placeholder {
                if let ElementKind::Symbol(symbol) = kind {
                    if self.model.bind_implicit_symbol(named.id, symbol, parent) {
                        self.model.declare_implicit(
                            named.id,
                            name.to_owned(),
                            declaration.alias.clone(),
                            declaration.stereotypes.clone(),
                            origin.clone(),
                        );
                        return Some(named.id);
                    }
                }
            }
            let element = self.model.element(named.id).unwrap();
            if element.kind == kind {
                if named.bracketed_placeholder {
                    self.model.declare_implicit(
                        named.id,
                        name.to_owned(),
                        declaration.alias.clone(),
                        declaration.stereotypes.clone(),
                        origin.clone(),
                    );
                    self.names.get_mut(key).unwrap().bracketed_placeholder = false;
                    return Some(named.id);
                }
                if !element.implicit
                    && element.name == name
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
            name.to_owned(),
            ElementDeclaration::Explicit {
                alias: declaration.alias.clone(),
                roles: declaration.stereotypes.clone(),
            },
            origin.clone(),
        );
        if let Some(id) = id {
            self.set_component_style(id, kind);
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

    fn set_component_style(&mut self, id: ElementId, kind: ElementKind) {
        if kind == ElementKind::Component {
            if let Some(style) = &self.component_style {
                self.presentation.component_styles.insert(id, style.clone());
            }
        }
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
        let direction = arrow.direction.map(|direction| {
            crate::ast::placement_direction(
                direction,
                self.presentation
                    .sideways
                    .as_ref()
                    .is_some_and(|hint| hint.value),
                arrow.heads == ArrowHeads::Left,
            )
        });
        let id = RelationId(self.model.relations().len());
        let bold = arrow.label.as_deref().and_then(whole_bold);
        if self.model.add_relation(Relation {
            from,
            to,
            kind,
            label: bold.or(arrow.label.as_deref()).map(str::to_owned),
            hidden: arrow.visibility == Visibility::Hidden,
            direction,
            origin: origin.clone(),
        }) {
            let sideways = self
                .presentation
                .sideways
                .as_ref()
                .is_some_and(|hint| hint.value);
            self.presentation.relation_tracks.insert(
                id,
                crate::ast::link_track(
                    arrow.shaft_length,
                    arrow.direction,
                    sideways,
                    arrow.heads == ArrowHeads::Left,
                ),
            );
            if arrow.style.has_overrides() {
                let mut style = self.presentation.relation_style.clone();
                arrow
                    .style
                    .apply_structural(&mut style, &self.legacy_arrow_stroke, origin);
                self.presentation.relation_styles.insert(id, style);
            }
            if bold.is_some() {
                self.presentation.bold_relations.insert(id);
            }
            if arrow.left_socket || arrow.right_socket {
                self.presentation.sockets.insert(
                    id,
                    Sockets {
                        from: arrow.left_socket,
                        to: arrow.right_socket,
                    },
                );
            }
        }
    }

    fn endpoint(&mut self, scope: Scope, endpoint: &Endpoint, origin: &Origin) -> ElementId {
        if let Some(named) = self.names.get(&endpoint.name) {
            return named.id;
        }
        let kind = if endpoint.bracketed {
            ElementKind::Component
        } else if let Some(symbol) = endpoint.symbol {
            ElementKind::Symbol(symbol)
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
        self.set_component_style(id, kind);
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

fn whole_bold(label: &str) -> Option<&str> {
    label
        .strip_prefix("**")?
        .strip_suffix("**")
        .filter(|text| !text.contains("**"))
}

/// The first Creole heading supplies the title of a labeled rectangle. C4
/// emits an optional sprite line above it and technology/description below it.
fn rectangle_title(label: &str) -> &str {
    let mut lines = label.split(r"\n");
    let first = lines.next().unwrap();
    let heading = if first.starts_with("<$") && first.ends_with('>') {
        lines.next().unwrap_or(first)
    } else {
        first
    };
    heading.strip_prefix("== ").unwrap_or(label)
}
