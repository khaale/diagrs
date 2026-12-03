use diagrs_core::{Block, UmlNodeKey, UmlPresentation};
use diagrs_graphics::OccurrenceId as Id;

use super::{CompoundFamily, Diagram, Edge, Ending, Glyph, Label};
use crate::{
    uml::{class, deployment, object, use_case, Element, Graph, Id as ModelId, Relation},
    Direction, Symbol,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClassObject {
    Classifier(class::ClassifierId),
    Package(class::PackageId),
    Member(class::MemberId),
    Relation(class::RelationId),
    EnclosureRelation(class::EnclosureRelationId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphObject<K, R> {
    Element(ModelId<K>),
    Relation(ModelId<R>),
}

impl CompoundFamily for class::Class {
    type Object = ClassObject;
    fn member_key(object: &Self::Object) -> Option<UmlNodeKey> {
        match object {
            ClassObject::Member(id) => Some(UmlNodeKey::Member(id.index())),
            _ => None,
        }
    }

    fn compound(model: &class::Model) -> Diagram<Self::Object> {
        Diagram::class(model, None)
    }

    fn compound_with_source(model: &class::Model, block: &Block) -> Diagram<Self::Object> {
        Diagram::class(model, Self::authored_presentation(block))
    }
}

impl Diagram<ClassObject> {
    fn class(model: &class::Model, source: Option<&UmlPresentation>) -> Self {
        let mut diagram = Self::default();
        let mut packages = Vec::new();
        for package in model.packages() {
            let parent = package.parent.map(|id| packages[id.0]);
            let id = diagram.node(
                parent,
                Glyph::Package,
                &package.origin,
                ClassObject::Package(package.id),
                vec![(
                    heading(&package.name, &package.origin),
                    ClassObject::Package(package.id),
                )],
            );
            diagram
                .node_keys
                .insert(id, UmlNodeKey::Package(package.id.index()));
            packages.push(id);
        }
        let mut elements = Vec::new();
        for classifier in model.graph().elements() {
            use class::ClassifierKind::*;
            let association = ClassObject::Classifier(classifier.id);
            let icon_size = source.and_then(|source| source.class_member_icon_size);
            let default_spot = match classifier.kind {
                Class => Some(('C', [0xad, 0xd1, 0xb2])),
                AbstractClass => Some(('A', [0xa9, 0xdc, 0xdf])),
                Interface => Some(('I', [0xb4, 0xa7, 0xe5])),
                Enum => Some(('E', [0xeb, 0x93, 0x7f])),
                Entity => Some(('E', [0xad, 0xd1, 0xb2])),
                _ => None,
            };
            let class_header = icon_size.is_some() && default_spot.is_some();
            let member_icon_size = icon_size.filter(|&size| size > 0.0 && default_spot.is_some());
            let row = |member: &class::Member| {
                let mut label = member_label(member, member_icon_size, icon_size == Some(0.0));
                label.member = Some(member.id);
                label.natural_width = class_header
                    && matches!(classifier.kind, Class | AbstractClass | Entity)
                    && member.kind != class::MemberKind::Separator;
                label
            };
            let hide_methods = source
                .is_some_and(|source| source.hidden_class_methods.contains(&classifier.id.into()));
            let members = || {
                model
                    .members_of(classifier.id)
                    .filter(|member| !hide_methods || member.kind != class::MemberKind::Operation)
            };
            let mut labels = vec![(heading(&classifier.name, &classifier.origin), association)];
            let title = &mut labels[0].0;
            title.centered = classifier.kind != Component;
            title.italic =
                classifier.kind == AbstractClass || class_header && classifier.kind == Interface;
            if class_header {
                title.bold = false;
            }
            let spot = model.spot(classifier.id);
            let stereotype = match (classifier.kind, spot, class_header) {
                (Interface, None, false) => Some("«interface»"),
                (Enum, None, false) => Some("«enumeration»"),
                _ => None,
            };
            if let Some(stereotype) = stereotype {
                let mut label = Label::new(stereotype, &classifier.origin);
                label.centered = true;
                labels.insert(0, (label, association));
            }
            if classifier.kind == Entity {
                for (index, member) in members().enumerate() {
                    let mut label = row(member);
                    label.divider = label.section_rule.is_none()
                        && (index == 0 || member.kind == class::MemberKind::Separator);
                    if member.kind == class::MemberKind::Attribute
                        && member.visibility.is_none()
                        && member.details.required
                    {
                        label.entity_field_required = Some(true);
                    }
                    labels.push((label, ClassObject::Member(member.id)));
                }
                for compartment in labels[1..].chunk_by_mut(|_, (next, _)| {
                    !next.divider && next.section_rule.is_none()
                }) {
                    let required = compartment
                        .iter()
                        .any(|(label, _)| label.entity_field_required == Some(true));
                    let visibility = compartment
                        .iter()
                        .any(|(label, _)| label.member_icon.is_some());
                    for (label, _) in compartment {
                        label.member_icon_gutter = visibility;
                        if required && !label.centered && !label.text.is_empty() {
                            label.entity_field_required.get_or_insert(false);
                        }
                    }
                }
            } else if matches!(classifier.kind, Map | Object)
                || members().any(|member| {
                    matches!(
                        member.kind,
                        class::MemberKind::Separator | class::MemberKind::TextRow
                    )
                })
            {
                for (index, member) in members().enumerate() {
                    let mut label = row(member);
                    label.divider =
                        (index == 0 || classifier.kind == Map) && label.section_rule.is_none();
                    labels.push((label, ClassObject::Member(member.id)));
                }
            } else {
                for kind in [
                    class::MemberKind::EnumLiteral,
                    class::MemberKind::Attribute,
                    class::MemberKind::Operation,
                ] {
                    for (index, member) in
                        members().filter(|member| member.kind == kind).enumerate()
                    {
                        let mut label = row(member);
                        label.divider = index == 0;
                        labels.push((label, ClassObject::Member(member.id)));
                    }
                }
            }
            let id = diagram.node(
                model.package_of(classifier.id).map(|id| packages[id.0]),
                match classifier.kind {
                    Component => Glyph::Component,
                    Rectangle => Glyph::Boundary,
                    Queue => Glyph::Symbol(Symbol::Queue),
                    Agent => Glyph::Symbol(Symbol::Agent),
                    Action => Glyph::Symbol(Symbol::Action),
                    Database => Glyph::Symbol(Symbol::Database),
                    Node => Glyph::Deployment,
                    State => Glyph::State,
                    Object => Glyph::Instance,
                    _ => Glyph::Classifier,
                },
                &classifier.origin,
                association,
                labels,
            );
            let node = &mut diagram.nodes.last_mut().unwrap().1;
            node.class_header = class_header;
            if !source.is_some_and(|p| p.hidden_class_spots.contains(&classifier.id.into())) {
                node.spot = spot.cloned().or_else(|| {
                    default_spot
                        .filter(|_| class_header || classifier.kind == Entity)
                        .map(|(letter, color)| class::Spot { letter, color })
                });
            }
            if let Some(size) = member_icon_size {
                if node.bands.iter().any(|(_, row)| row.member_icon.is_some()) {
                    node.member_icon_size = size;
                    if classifier.kind != Entity {
                        for (_, row) in &mut node.bands {
                            row.member_icon_gutter = true;
                        }
                    }
                }
            }
            diagram.node_keys.insert(id, classifier.id.into());
            elements.push(id);
        }
        let occurrence = |endpoint| match endpoint {
            class::Endpoint::Classifier(id) => elements[id.index()],
            class::Endpoint::Package(id) => packages[id.index()],
        };
        use class::RelationKind::*;
        for (key, link) in model.links().enumerate() {
            let (kind, from, to, origin, label, object, details) = match link {
                class::Link::Classifier(relation) => (
                    relation.kind,
                    class::Endpoint::Classifier(relation.from),
                    class::Endpoint::Classifier(relation.to),
                    &relation.origin,
                    &relation.label,
                    ClassObject::Relation(relation.id),
                    model.relation_details(relation.id),
                ),
                class::Link::Enclosure(relation) => (
                    relation.kind,
                    relation.from,
                    relation.to,
                    &relation.origin,
                    &relation.label,
                    ClassObject::EnclosureRelation(relation.id),
                    None,
                ),
            };
            let (ending, dashed) = match kind {
                Association | Composition | Aggregation => (Ending::None, false),
                DirectedAssociation | BidirectionalAssociation => (Ending::Arrow, false),
                Inheritance => (Ending::Triangle, false),
                Realization => (Ending::Triangle, true),
                EntityRelationship => (
                    details
                        .and_then(|details| details.to.cardinality)
                        .map_or(Ending::None, Ending::Cardinality),
                    false,
                ),
            };
            let id = diagram.edge(
                Edge {
                    from: occurrence(from),
                    to: occurrence(to),
                    label: label.clone().unwrap_or_default(),
                    ending,
                    dashed,
                    stereotype: None,
                },
                origin,
                object,
            );
            diagram.set_relation_key(id, key);
            let start = match kind {
                BidirectionalAssociation => Ending::Arrow,
                Composition => Ending::Diamond { filled: true },
                Aggregation => Ending::Diamond { filled: false },
                _ => details
                    .and_then(|details| details.from.cardinality)
                    .map_or(Ending::None, Ending::Cardinality),
            };
            let multiplicities = details.map_or([None, None], |details| {
                [
                    details.from.multiplicity.clone(),
                    details.to.multiplicity.clone(),
                ]
            });
            if !matches!(start, Ending::None) || multiplicities.iter().any(Option::is_some) {
                diagram.edge_ends.insert(
                    id,
                    super::EdgeEnds {
                        start,
                        multiplicities,
                    },
                );
            }
        }
        diagram
    }
}

fn member_label(member: &class::Member, icon_size: Option<f64>, text_mode: bool) -> Label {
    let mut label = Label::new(
        signature(member, icon_size.is_some(), text_mode),
        &member.origin,
    );
    if icon_size.is_some() {
        label.member_icon = member
            .visibility
            .map(|visibility| (visibility, member.kind == class::MemberKind::Operation));
    }
    label.italic = member.details.is_abstract;
    label.underline = member.details.is_static;
    label.section_rule = member.details.section_rule;
    label.centered = label.section_rule.is_some();
    label
}

fn signature(member: &class::Member, icons: bool, text_mode: bool) -> String {
    use class::{MemberKind, Visibility};
    let visibility = match (member.visibility, icons, text_mode) {
        (None, _, _) | (_, true, _) => "",
        (Some(Visibility::Public), _, true) => "+",
        (Some(Visibility::Private), _, true) => "-",
        (Some(Visibility::Protected), _, true) => "#",
        (Some(Visibility::Package), _, true) => "~",
        (Some(Visibility::Public), _, false) => "+ ",
        (Some(Visibility::Private), _, false) => "− ",
        (Some(Visibility::Protected), _, false) => "# ",
        (Some(Visibility::Package), _, false) => "~ ",
    };
    let mut label = format!("{visibility}{}", member.name);
    if member.kind == MemberKind::Operation {
        label.push('(');
        for (index, parameter) in member.parameters.iter().enumerate() {
            if index != 0 {
                label.push_str(", ");
            }
            label.push_str(&format!("{} : {}", parameter.name, parameter.type_name));
        }
        label.push(')');
    }
    if let Some(ty) = &member.type_name {
        label.push_str(" : ");
        label.push_str(ty);
    }
    if let Some(value) = &member.details.value {
        label.push_str(if member.kind == MemberKind::MapEntry {
            "   "
        } else {
            " = "
        });
        label.push_str(value);
    }
    for role in &member.details.stereotypes {
        label.push_str(&format!(" «{role}»"));
    }
    label
}

impl CompoundFamily for object::Object {
    type Object = GraphObject<object::ElementKind, object::RelationKind>;
    fn compound(model: &object::Model) -> Diagram<Self::Object> {
        let mut diagram = graph(
            model.graph(),
            |element| {
                let mut labels = vec![heading(&element.name, &element.origin)];
                for (index, field) in model.fields_of(element.id).enumerate() {
                    let mut label = Label::new(field.display(), &field.origin);
                    label.divider = index == 0;
                    labels.push(label);
                }
                let glyph = match element.kind {
                    object::ElementKind::Package => Glyph::Package,
                    object::ElementKind::Instance => Glyph::Instance,
                };
                (glyph, labels)
            },
            |relation| {
                use object::RelationKind::*;
                let ending = match relation.kind {
                    Link | Composition | Aggregation => Ending::None,
                    DirectedLink | DirectedComposition | DirectedAggregation => Ending::Arrow,
                };
                (
                    ending,
                    false,
                    relation.label.clone().unwrap_or_default(),
                    None,
                )
            },
        );
        let nodes: std::collections::HashMap<_, _> =
            diagram.nodes.iter().map(|(id, node)| (id, node)).collect();
        for ((id, edge), relation) in diagram.edges.iter().zip(model.graph().relations()) {
            use object::RelationKind::*;
            if let Some(members) = model.endpoint_members(relation.id) {
                let resolve = |(owner, occurrence), index: usize| {
                    let name = members[index].as_deref()?;
                    let index = model
                        .fields_of(owner)
                        .position(|field| field.name == name)?;
                    Some(nodes[&occurrence].bands[index + 1].0)
                };
                let ends = [
                    resolve((relation.from, edge.from), 0),
                    resolve((relation.to, edge.to), 1),
                ];
                if ends.iter().any(Option::is_some) {
                    diagram.edge_rows.insert(*id, ends);
                }
            }
            let start = match relation.kind {
                Composition | DirectedComposition => Ending::Diamond { filled: true },
                Aggregation | DirectedAggregation => Ending::Diamond { filled: false },
                Link | DirectedLink => Ending::None,
            };
            let labels = model.multiplicities(relation.id);
            if labels.is_some() || !matches!(start, Ending::None) {
                diagram.edge_ends.insert(
                    *id,
                    super::EdgeEnds {
                        start,
                        multiplicities: labels.cloned().unwrap_or_default(),
                    },
                );
            }
        }
        diagram
    }
}

impl CompoundFamily for use_case::UseCase {
    type Object = GraphObject<use_case::ElementKind, use_case::RelationKind>;
    fn compound(model: &use_case::Model) -> Diagram<Self::Object> {
        let mut diagram = graph(
            model.graph(),
            |element| {
                let glyph = match element.kind {
                    use_case::ElementKind::Actor => Glyph::Actor,
                    use_case::ElementKind::UseCase => Glyph::UseCase,
                    use_case::ElementKind::Boundary => Glyph::Boundary,
                };
                (glyph, vec![Label::new(&element.name, &element.origin)])
            },
            |relation| {
                use use_case::RelationKind::*;
                let stereotype = match relation.kind {
                    Include => "«include»",
                    Extend => "«extend»",
                    Association | DirectedAssociation => {
                        let ending = if relation.kind == DirectedAssociation {
                            Ending::Arrow
                        } else {
                            Ending::None
                        };
                        return (
                            ending,
                            false,
                            relation.label.clone().unwrap_or_default(),
                            None,
                        );
                    }
                };
                let label = match relation.label.as_deref() {
                    Some(detail)
                        if !["include", "extend", "extends"]
                            .iter()
                            .any(|name| detail.eq_ignore_ascii_case(name)) =>
                    {
                        detail.to_owned()
                    }
                    _ => String::new(),
                };
                (Ending::Arrow, true, label, Some(stereotype))
            },
        );
        diagram.direction = Some(Direction::Right);
        diagram
    }
}

impl CompoundFamily for deployment::Deployment {
    type Object = GraphObject<deployment::ElementKind, deployment::RelationKind>;
    fn compound(model: &deployment::Model) -> Diagram<Self::Object> {
        graph(
            model.graph(),
            |element| {
                let glyph = match element.kind {
                    deployment::ElementKind::Node => Glyph::Deployment,
                    deployment::ElementKind::Artifact => Glyph::Artifact,
                };
                (glyph, vec![Label::new(&element.name, &element.origin)])
            },
            |relation| {
                let ending = match relation.kind {
                    deployment::RelationKind::Connection => Ending::None,
                    deployment::RelationKind::DirectedConnection => Ending::Arrow,
                };
                (
                    ending,
                    false,
                    relation.label.clone().unwrap_or_default(),
                    None,
                )
            },
        )
    }
}

fn heading(name: &str, origin: &diagrs_core::Origin) -> Label {
    let mut label = Label::new(name, origin);
    label.bold = true;
    label
}

fn graph<K, R>(
    graph: &Graph<K, R>,
    node: impl Fn(&Element<K>) -> (Glyph, Vec<Label>),
    edge: impl Fn(&Relation<K, R>) -> (Ending, bool, String, Option<&'static str>),
) -> Diagram<GraphObject<K, R>> {
    let mut diagram = Diagram::default();
    let mut elements = Vec::new();
    for element in graph.elements() {
        let parent = element.parent.map(|id| elements[id.0]);
        let (glyph, labels) = node(element);
        let labels = labels
            .into_iter()
            .map(|label| (label, GraphObject::Element(element.id)))
            .collect();
        let id = diagram.node(
            parent,
            glyph,
            &element.origin,
            GraphObject::Element(element.id),
            labels,
        );
        diagram.node_keys.insert(id, element.id.into());
        elements.push(id);
    }
    relations(&mut diagram, &elements, graph, GraphObject::Relation, edge);
    diagram
}

fn relations<K, R, O>(
    diagram: &mut Diagram<O>,
    elements: &[Id],
    graph: &Graph<K, R>,
    object: impl Fn(ModelId<R>) -> O,
    edge: impl Fn(&Relation<K, R>) -> (Ending, bool, String, Option<&'static str>),
) {
    for relation in graph.relations() {
        let (ending, dashed, label, stereotype) = edge(relation);
        let id = diagram.edge(
            Edge {
                from: elements[relation.from.0],
                to: elements[relation.to.0],
                label,
                ending,
                dashed,
                stereotype,
            },
            &relation.origin,
            object(relation.id),
        );
        diagram.set_relation_key(id, relation.id.index());
    }
}
