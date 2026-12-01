//! Public PlantUML queries shared by the corpus observer and published examples.
use diagrs::{
    plantuml::{
        ast::{sequence::Command, NodeKind, Visibility},
        ExpandedBlock,
    },
    sequence::{EventKind, Model as SequenceModel, Sequence},
    structural::{ElementKind, Model as StructuralModel, Presentation, Structural, Styled},
    Block, SourceSpan,
};
use serde_json::{json, Map, Value};

#[path = "sequence_facts.rs"]
mod sequence_facts;
use sequence_facts::{activations, messages, participants};

fn styled<T>(style: &Styled<T>, value: impl FnOnce(&T) -> Value) -> Value {
    json!({"value": value(&style.value), "source_span": span(style.origin.location())})
}

fn span(source: &SourceSpan) -> Value {
    let bytes = source.bytes();
    json!({"file": source.path(), "start_byte": bytes.start, "end_byte": bytes.end})
}

pub fn observe(block: &Block, expanded: &ExpandedBlock) -> Value {
    let diagnostics: Vec<_> = block
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            json!({
                "kind": format!("{:?}", diagnostic.kind),
                "message": diagnostic.message,
                "source_span": diagnostic.source.as_ref().map(span),
                "command": diagnostic.source.as_ref().and_then(|location| expanded.authored_slice(location)),
            })
        })
        .collect();
    let input_policy_denials: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic["kind"] == "PolicyDenied"
                && diagnostic["source_span"]["file"] == json!(block.source().path())
        })
        .collect();
    let mut observation = json!({
        "completeness": format!("{:?}", block.completeness()),
        "family": block.family_key(),
        "diagnostics": diagnostics,
        "input_policy_denials": input_policy_denials,
        "source_span": span(block.source()),
        "model": null,
    });
    if let Some(model) = block.model::<Structural>() {
        observe_structural(&mut observation, block, expanded, model);
    }
    if let Some(model) = block.model::<Sequence>() {
        observation["model"] = observe_sequence(model, expanded);
    }
    observation["expansion"]["includes"] = json!(observe_includes(expanded));
    observation["ast"] = observe_ast(expanded);
    if let Some(request) = block.engine_request() {
        observation["presentation"]["layout_request"] = json!({
            "name": request.name, "source_span": span(request.origin.location()),
        });
    }
    observation
}

fn observe_structural(
    observation: &mut Value,
    block: &Block,
    expanded: &ExpandedBlock,
    model: &StructuralModel,
) {
    let mut elements = Map::new();
    let mut components = Map::new();
    let mut groups = Map::new();
    let mut expanded_components = Map::new();
    let mut styles = Map::new();
    let presentation = block.presentation::<Presentation>();
    for element in model.elements() {
        let alias = element.alias.as_deref().unwrap_or(&element.name);
        let count = elements
            .get(alias)
            .and_then(|previous: &Value| previous["count"].as_u64())
            .unwrap_or(0)
            + 1;
        let parent = element.parent.and_then(|id| model.element(id));
        if let Some(style) = presentation.and_then(|p| p.elements.get(&element.id)) {
            let mut properties = Map::new();
            for (name, value) in [
                (
                    "fill",
                    style
                        .fill
                        .as_ref()
                        .map(|style| styled(style, |value| json!(value))),
                ),
                (
                    "stroke",
                    style
                        .stroke
                        .as_ref()
                        .map(|style| styled(style, |value| json!(value))),
                ),
                (
                    "text",
                    style
                        .text
                        .as_ref()
                        .map(|style| styled(style, |value| json!(value))),
                ),
                (
                    "font_size",
                    style
                        .font_size
                        .as_ref()
                        .map(|style| styled(style, |value| json!(value))),
                ),
            ] {
                if let Some(value) = value {
                    properties.insert(name.to_owned(), value);
                }
            }
            styles.insert(alias.to_owned(), Value::Object(properties));
        }
        if element.kind == ElementKind::Package {
            groups.insert(alias.to_owned(), json!({"parent": parent.map(|p| &p.name)}));
        }
        elements.insert(
            alias.to_owned(),
            json!({
                "alias": element.alias,
                "name": element.name,
                "kind": format!("{:?}", element.kind),
                "parent": parent.map(|p| p.alias.as_ref().unwrap_or(&p.name)),
                "command": expanded.authored_slice(element.origin.location()),
                "implicit": element.implicit,
                "role": element.roles.first(),
                "roles": element.roles,
                "count": count,
                "source_span": span(element.origin.location()),
            }),
        );
        if element.kind == ElementKind::Component {
            if let Some(call) = element.origin.invocations.first() {
                let chain: Vec<_> = element.origin.includes.iter().map(span).collect();
                expanded_components.insert(
                    alias.to_owned(),
                    json!({
                        "invocation": span(&call.site), "definition": span(&call.definition),
                        "definition_command": expanded.authored_slice(&call.definition),
                        "include_chain": chain,
                    }),
                );
            }
            components.insert(
                alias.to_owned(),
                json!({
                    "name": element.name, "count": count, "stereotype": element.roles.first(),
                    "parent": parent.map(|parent| &parent.name),
                }),
            );
        }
    }
    let edges: Map<_, _> = model
        .relations()
        .iter()
        .map(|edge| {
            let from = model.element(edge.from).unwrap();
            let to = model.element(edge.to).unwrap();
            let from = from.alias.as_deref().unwrap_or(&from.name);
            let to = to.alias.as_deref().unwrap_or(&to.name);
            (
                format!("{from} -> {to}"),
                json!({
                    "source": from, "target": to, "label": edge.label,
                    "hidden": edge.hidden,
                    "direction": edge.direction.map(|direction| format!("{direction:?}")),
                    "source_span": span(edge.origin.location()),
                }),
            )
        })
        .collect();
    observation["model"] = json!({
        "element_count": model.elements().len(), "relation_count": model.relations().len(),
        "elements": elements, "components": components, "groups": groups, "edges": edges,
    });
    observation["expansion"]["components"] = json!(expanded_components);
    observation["presentation"] = json!({"styles": styles});
}

fn observe_sequence(model: &SequenceModel, expanded: &ExpandedBlock) -> Value {
    let fragments: Vec<_> = model
        .events_in(SequenceModel::ROOT)
        .filter_map(|(_, event)| {
            let EventKind::Alternative(alternative) = &event.kind else {
                return None;
            };
            let &id = alternative.branches.first()?;
            let branch = model.branch(id)?;
            let branch_messages = messages(model, id);
            let kind = expanded
                .authored_slice(event.origin.location())?
                .split_whitespace()
                .next()?;
            Some(json!({"kind": kind, "condition": branch.label, "messages": branch_messages}))
        })
        .collect();
    let branches: Map<_, _> = model
        .events_in(SequenceModel::ROOT)
        .filter_map(|(_, event)| match &event.kind {
            EventKind::Alternative(alternative) => Some(&alternative.branches),
            _ => None,
        })
        .flatten()
        .filter_map(|&id| {
            Some((
                model.branch(id)?.label.clone()?,
                json!({"messages": messages(model, id)}),
            ))
        })
        .collect();
    let parallel_groups: Vec<Vec<_>> = model
        .parallel_groups
        .iter()
        .map(|group| group.events.iter().map(|id| id.0).collect())
        .collect();
    let implicit_participants: Vec<_> = model
        .participants()
        .filter(|(_, participant)| participant.implicit)
        .map(|(_, participant)| &participant.name)
        .collect();
    json!({
        "participant_count": model.participants().count(), "participants": participants(model),
        "implicit_participants": implicit_participants,
        "messages": messages(model, SequenceModel::ROOT), "fragments": fragments,
        "branches": branches, "activations": activations(model), "parallel_groups": parallel_groups,
    })
}

fn observe_includes(expanded: &ExpandedBlock) -> Map<String, Value> {
    let mut includes = Map::new();
    for location in expanded
        .origin_map()
        .iter()
        .flat_map(|entry| &entry.origin.includes)
    {
        if let Some(name) = expanded
            .authored_slice(location)
            .and_then(|command| command.strip_prefix("!include <")?.strip_suffix('>'))
        {
            includes.insert(
                name.to_owned(),
                json!({
                    "kind": "standard_library", "source_span": span(location),
                }),
            );
        }
    }
    includes
}

fn observe_ast(expanded: &ExpandedBlock) -> Value {
    let ast = expanded.parse();
    let mut style_rules = Map::new();
    let mut edges = Map::new();
    let mut arrows = Vec::new();
    let mut commands = Vec::new();
    for node in ast.nodes() {
        let origin = expanded.origin(&node.span);
        commands.push(json!({
            "text": expanded.text().slice(&node.span),
            "source_span": origin.as_ref().map(|origin| span(origin.location())),
        }));
        match &node.kind {
            NodeKind::StyleProperty {
                selectors,
                name,
                value,
            } => {
                let properties = style_rules
                    .entry(selectors.join(" "))
                    .or_insert_with(|| json!({}));
                properties[name] = json!(value);
            }
            NodeKind::Relation(arrow) => {
                edges.insert(format!("{} -> {}", arrow.left.name, arrow.right.name), json!({
                    "hidden": arrow.visibility == Visibility::Hidden,
                    "direction_hint": arrow.direction.map(|direction| format!("{direction:?}").to_lowercase()),
                    "source_span": origin.as_ref().map(|origin| span(origin.location())),
                }));
            }
            NodeKind::Sequence(Command::Message(message)) => {
                arrows.push(json!({
                    "token": expanded.text().slice(&message.arrow_span),
                    "expanded_bytes": [message.arrow_span.bytes().start, message.arrow_span.bytes().end],
                    "parallel_marker": message.parallel_marker.as_ref().and_then(|span| expanded.text().slice(span)),
                    "source_span": origin.as_ref().map(|origin| span(origin.location())),
                }));
            }
            _ => {}
        }
    }
    json!({
        "kind": format!("{:?}", ast.diagram_kind()), "commands": commands,
        "style_rules": style_rules, "edges": edges, "sequence_arrows": arrows,
    })
}
