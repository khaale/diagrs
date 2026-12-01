//! Emit per-block observations from the analysis-only public PlantUML API.
use std::{env, fs, path::Path};

use diagrs::{
    plantuml::{
        ast::NodeKind, BundledLibraries, Document, IncludeResolver, InputOptions, InputPermissions,
        PlantUml, ResourceError, ResourceRequest, ResourceTarget, NOTATION,
    },
    sequence::{EventKind, Message, Model as SequenceModel, Sequence},
    structural::{ElementKind, Structural},
    Application, Block, SourceFile, SourceSpan,
};
use serde_json::{json, Map, Value};

const CASES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../plantuml-baseline/cases");

#[derive(Clone, Copy)]
struct Resolver {
    drop_relation: bool,
}

impl IncludeResolver for Resolver {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        match request.target {
            ResourceTarget::LocalFile(path) if path == Path::new("defs.iuml") => {
                let text = include_str!("../../plantuml-baseline/cases/local-person/defs.iuml");
                Ok(SourceFile::new("defs.iuml", text))
            }
            ResourceTarget::BundledLibrary(name) => {
                let file = BundledLibraries.resolve_resource(request)?;
                if self.drop_relation && name == "C4/C4" {
                    let body = concat!(
                        r#"$getRel("-->>", $from, $to, $label, $techn, $descr, $sprite, $tags, $link)"#,
                        "\n"
                    );
                    assert_eq!(file.text().matches(body).count(), 1);
                    return Ok(SourceFile::new(
                        file.path(),
                        file.text().replace(body, "\n"),
                    ));
                }
                Ok(file)
            }
            _ => Err(ResourceError::Denied),
        }
    }
}

fn span(source: &SourceSpan) -> Value {
    let bytes = source.bytes();
    json!({"file": source.path(), "start_byte": bytes.start, "end_byte": bytes.end})
}

fn observe(block: &Block, source: &SourceFile) -> Value {
    let diagnostics: Vec<_> = block
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            json!({
                "kind": format!("{:?}", diagnostic.kind),
                "message": diagnostic.message,
                "source_span": diagnostic.source.as_ref().map(span),
                "command": diagnostic.source.as_ref().and_then(|location| source.slice(location)),
            })
        })
        .collect();
    let mut observation = json!({
        "completeness": format!("{:?}", block.completeness()),
        "diagnostics": diagnostics,
    });
    if let Some(model) = block.model::<Structural>() {
        let mut elements = Map::new();
        let mut components = Map::new();
        for element in model.elements() {
            let alias = element.alias.as_deref().unwrap_or(&element.name);
            let count = elements
                .get(alias)
                .and_then(|previous: &Value| previous["count"].as_u64())
                .unwrap_or(0)
                + 1;
            elements.insert(
                alias.to_owned(),
                json!({
                    "alias": element.alias,
                    "name": element.name,
                    "kind": format!("{:?}", element.kind),
                    "role": element.roles.first(),
                    "roles": element.roles,
                    "count": count,
                    "source_span": span(element.origin.location()),
                }),
            );
            if element.kind == ElementKind::Component {
                let parent = element.parent.and_then(|id| model.element(id));
                components.insert(
                    alias.to_owned(),
                    json!({
                        "name": element.name,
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
                        "source_span": span(edge.origin.location()),
                    }),
                )
            })
            .collect();
        observation["model"] =
            json!({"elements": elements, "components": components, "edges": edges});
    }
    if let Some(model) = block.model::<Sequence>() {
        let participants: Map<_, _> = model
            .participants()
            .map(|(_, participant)| {
                (
                    participant
                        .alias
                        .as_ref()
                        .unwrap_or(&participant.name)
                        .clone(),
                    json!({"name": participant.name}),
                )
            })
            .collect();
        let messages: Vec<_> = model
            .messages_in(SequenceModel::ROOT)
            .map(|(_, item, _)| message(item, model))
            .collect();
        let fragments: Vec<_> = model
            .events_in(SequenceModel::ROOT)
            .filter_map(|(_, event)| {
                let EventKind::Alternative(alternative) = &event.kind else {
                    return None;
                };
                let &id = alternative.branches.first()?;
                let branch = model.branch(id)?;
                let messages: Vec<_> = model
                    .messages_in(id)
                    .map(|(_, item, _)| message(item, model))
                    .collect();
                let kind = source
                    .slice(event.origin.location())?
                    .split_whitespace()
                    .next()?;
                Some(json!({"kind": kind, "condition": branch.label, "messages": messages}))
            })
            .collect();
        observation["model"] = json!({
            "participant_count": model.participants().count(), "participants": participants,
            "messages": messages, "fragments": fragments,
        });
    }
    observation
}

fn message(item: &Message, model: &SequenceModel) -> Value {
    let name = |endpoint: diagrs::sequence::Endpoint| {
        let participant = model.participant(endpoint.participant()?)?;
        Some(participant.alias.as_ref().unwrap_or(&participant.name))
    };
    json!({"source": name(item.source), "target": name(item.target), "label": item.label})
}

fn main() {
    let mut args = env::args().skip(1);
    let case = args.next().expect("expected a case directory name");
    let mode = args.next();
    assert!(args.next().is_none());
    assert!(matches!(
        mode.as_deref(),
        None | Some("--drop-relation" | "--deny-macros")
    ));
    let resolver = Resolver {
        drop_relation: mode.as_deref() == Some("--drop-relation"),
    };
    let source = SourceFile::new(
        "input.puml",
        fs::read_to_string(Path::new(CASES).join(&case).join("input.puml")).unwrap(),
    );
    let options = InputOptions {
        permissions: InputPermissions {
            local_files: case == "local-person",
            bundled_libraries: case == "c4-container",
            macros_and_procedures: mode.as_deref() != Some("--deny-macros"),
            functions_and_expressions: case == "c4-container",
            conditionals: case == "c4-container",
            loops: case == "c4-container",
            ..Default::default()
        },
        ..Default::default()
    };
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::with_options(resolver, options));
    app.register_family::<Structural>().unwrap();
    app.register_family::<Sequence>().unwrap();
    let document = Document::scan(&source);
    let blocks: Map<_, _> = app
        .analyze(NOTATION, &source)
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, block)| {
            let mut observed = observe(block, &source);
            let expanded = document
                .expand_with_options(index, &resolver, options)
                .unwrap();
            let includes: Map<_, _> = expanded
                .origin_map()
                .iter()
                .flat_map(|entry| &entry.origin.includes)
                .filter_map(|location| {
                    let name = source
                        .slice(location)?
                        .strip_prefix("!include <")?
                        .strip_suffix('>')?;
                    Some((
                        name.to_owned(),
                        json!({
                            "kind": "standard_library", "source_span": span(location),
                        }),
                    ))
                })
                .collect();
            observed["expansion"] = json!({"includes": includes});
            let mut style_rules = Map::new();
            for node in expanded.parse().nodes() {
                if let NodeKind::StyleProperty {
                    selectors,
                    name,
                    value,
                } = &node.kind
                {
                    let properties = style_rules
                        .entry(selectors.join(" "))
                        .or_insert_with(|| json!({}));
                    properties[name] = json!(value);
                }
            }
            observed["ast"] = json!({"style_rules": style_rules});
            ((index + 1).to_string(), observed)
        })
        .collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"blocks": blocks})).unwrap()
    );
}
