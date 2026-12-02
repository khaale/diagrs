use serde_json::{json, Value};

use crate::ast::{self, sequence as seq, shared::Command, NodeKind, OwnedSyntax};

use diagrs_core::{
    inspection::{origin, InspectionVersion, LocatedDiagnostic},
    AnnotationKind, Diagnostic, DiagnosticKind, Origin,
};
use diagrs_sequence::inspection as model;

pub(super) fn project(syntax: &OwnedSyntax, version: InspectionVersion) -> Value {
    let diagram_kind = match (syntax.diagram_kind, version) {
        (ast::DiagramKind::Component, _) => "component",
        (ast::DiagramKind::Sequence, _) => "sequence",
        (ast::DiagramKind::OtherStructural, _) => "other_structural",
        (ast::DiagramKind::Class, InspectionVersion::V2) => "class",
        (ast::DiagramKind::Object, InspectionVersion::V2) => "object",
        (ast::DiagramKind::UseCase, InspectionVersion::V2) => "use_case",
        (ast::DiagramKind::Deployment, InspectionVersion::V2) => "deployment",
        (kind, InspectionVersion::V1) if ast::structural_uml::recognizes(kind) => {
            "other_structural"
        }
        (ast::DiagramKind::Activity, InspectionVersion::V2) => "activity",
        (ast::DiagramKind::State, InspectionVersion::V2) => "state",
        (ast::DiagramKind::Timing, InspectionVersion::V2) => "timing",
        _ => "unknown",
    };
    let nodes: Vec<_> = syntax
        .nodes
        .iter()
        .map(|node| {
            let expanded = &syntax.expanded;
            let location = node.origin(expanded);
            json!({
                "text": expanded.text().slice(node.command_span()),
                "origin": location.map(origin),
                "syntax": node_kind(&node.kind, version, location),
            })
        })
        .collect();
    json!({"kind": "plantuml_ast", "diagram_kind": diagram_kind, "nodes": nodes})
}

fn node_kind(node: &NodeKind, version: InspectionVersion, origin: Option<&Origin>) -> Value {
    match node {
        NodeKind::Declaration(item)
            if version == InspectionVersion::V1
                && matches!(item.kind, ast::DeclarationKind::Symbol(_)) =>
        {
            let diagnostic = Diagnostic {
                kind: DiagnosticKind::Unsupported,
                message: "Component symbol syntax requires inspection schema v2".to_owned(),
                source: origin.map(|origin| origin.location().clone()),
            };
            json!({"kind": "recovery", "diagnostic": LocatedDiagnostic::from(&diagnostic)})
        }
        NodeKind::Declaration(item) => {
            use ast::DeclarationKind::*;
            let kind = match item.kind {
                Package => "package",
                Component => "component",
                Rectangle => "rectangle",
                Interface => "interface",
                Symbol(symbol) => symbol.key(),
                Port => "port",
                PortIn => "port_in",
                PortOut => "port_out",
            };
            let mut value = json!({
                "kind": "declaration", "declaration_kind": kind, "name": item.name,
                "alias": item.alias, "stereotypes": item.stereotypes, "opens_container": item.opens_container,
            });
            if version == InspectionVersion::V2 {
                value["color"] = json!(item.color);
            }
            value
        }
        NodeKind::Sequence(seq::Command::Delay { .. } | seq::Command::Return { .. })
            if version == InspectionVersion::V1 =>
        {
            let diagnostic = Diagnostic {
                kind: DiagnosticKind::Unsupported,
                message: "Sequence delay and return syntax requires inspection schema v2"
                    .to_owned(),
                source: origin.map(|origin| origin.location().clone()),
            };
            json!({"kind": "recovery", "diagnostic": LocatedDiagnostic::from(&diagnostic)})
        }
        NodeKind::Sequence(command) => sequence_command(command, version),
        NodeKind::Shared(command) if version == InspectionVersion::V2 => {
            json!({"kind": "shared", "command": shared_command(command)})
        }
        NodeKind::Activity(command) if version == InspectionVersion::V2 => {
            json!({"kind": "activity", "command": command})
        }
        NodeKind::State(command) if version == InspectionVersion::V2 => {
            json!({"kind": "state", "command": command})
        }
        NodeKind::Timing(command) if version == InspectionVersion::V2 => {
            json!({"kind": "timing", "command": command})
        }
        NodeKind::StructuralUml(command) if version == InspectionVersion::V2 => {
            json!({"kind": "structural_uml", "command": command})
        }
        NodeKind::Shared(_)
        | NodeKind::Activity(_)
        | NodeKind::State(_)
        | NodeKind::Timing(_)
        | NodeKind::StructuralUml(_) => {
            // V1 has a closed node union. Preserve the command text and origin
            // while indicating the wire format cannot describe its syntax.
            let diagnostic = Diagnostic {
                kind: DiagnosticKind::Unsupported,
                message: match node {
                    NodeKind::Shared(_) => "Shared PlantUML command requires inspection schema v2",
                    NodeKind::StructuralUml(_) => {
                        "Structural UML command requires inspection schema v2"
                    }
                    _ => "Behavioral PlantUML command requires inspection schema v2",
                }
                .to_owned(),
                source: origin.map(|origin| origin.location().clone()),
            };
            json!({"kind": "recovery", "diagnostic": LocatedDiagnostic::from(&diagnostic)})
        }
        NodeKind::CloseContainer => json!({"kind": "close_container"}),
        NodeKind::Relation(arrow) => {
            let heads = match arrow.heads {
                ast::ArrowHeads::None => "none",
                ast::ArrowHeads::Left => "left",
                ast::ArrowHeads::Right => "right",
                ast::ArrowHeads::Both => "both",
            };
            let direction = arrow.direction.map(|value| match value {
                ast::DirectionHint::Left => "left",
                ast::DirectionHint::Right => "right",
                ast::DirectionHint::Up => "up",
                ast::DirectionHint::Down => "down",
            });
            json!({
                "kind": "relation", "left": structural_endpoint(&arrow.left, version),
                "right": structural_endpoint(&arrow.right, version), "token": arrow.token, "heads": heads,
                "hidden": arrow.visibility == ast::Visibility::Hidden, "direction": direction,
                "label": arrow.label,
            })
        }
        NodeKind::LayoutRequest(name) => json!({"kind": "layout_request", "name": name}),
        NodeKind::StyleStart => json!({"kind": "style_start"}),
        NodeKind::StyleEnd => json!({"kind": "style_end"}),
        NodeKind::StyleSelectorStart(selector) => {
            json!({"kind": "style_selector_start", "selector": selector})
        }
        NodeKind::StyleSelectorEnd => json!({"kind": "style_selector_end"}),
        NodeKind::StyleProperty {
            selectors,
            name,
            value,
        } => json!({
            "kind": "style_property", "selectors": selectors, "name": name, "value": value,
        }),
        NodeKind::Recovery { diagnostic } => json!({
            "kind": "recovery", "diagnostic": LocatedDiagnostic::from(diagnostic),
        }),
    }
}

fn shared_command(command: &Command) -> Value {
    match command {
        Command::Annotation {
            kind,
            placement,
            targets,
            color,
            text,
            ..
        } => {
            let annotation_kind = match kind {
                AnnotationKind::Title => "title",
                AnnotationKind::Caption => "caption",
                AnnotationKind::Header => "header",
                AnnotationKind::Footer => "footer",
                AnnotationKind::Legend => "legend",
                AnnotationKind::Note => "note",
            };
            let mut value = json!({
                "kind": "annotation", "annotation_kind": annotation_kind,
                "placement": placement, "targets": targets, "text": text,
            });
            if let Some(color) = color {
                value["color"] = json!(color);
            }
            value
        }
        Command::Sprite { name, format, .. } => {
            json!({"kind": "sprite", "name": name, "format": format})
        }
        Command::TextLine(text) => json!({"kind": "text_line", "text": text}),
        Command::EndText => json!({"kind": "end_text"}),
        Command::SkinParam { scope, name, value } => {
            json!({"kind": "skin_param", "scope": scope, "name": name, "value": value})
        }
        Command::SkinStart(scope) => json!({"kind": "skin_start", "scope": scope}),
        Command::SkinEnd => json!({"kind": "skin_end"}),
        Command::Visibility {
            show,
            selector,
            entity_only,
        } => {
            let mut command = json!({"kind": "visibility", "show": show, "selector": selector});
            if *entity_only {
                command["entity_only"] = json!(true);
            }
            command
        }
        Command::Orientation { sideways } => json!({"kind": "orientation", "sideways": sideways}),
        Command::GroupStart {
            label,
            sequence,
            color,
        } => {
            let mut value = json!({"kind": "group_start", "label": label, "sequence": sequence});
            if let Some(color) = color {
                value["color"] = json!(color);
            }
            value
        }
        Command::GroupEnd => json!({"kind": "group_end"}),
        Command::Link { target } => json!({"kind": "link", "target": target}),
    }
}

fn structural_endpoint(endpoint: &ast::Endpoint, version: InspectionVersion) -> Value {
    let mut value = json!({"name": endpoint.name, "bracketed": endpoint.bracketed});
    if let Some(symbol) = endpoint.symbol.filter(|_| version == InspectionVersion::V2) {
        value["symbol"] = json!(symbol.key());
    }
    value
}

fn sequence_command(command: &seq::Command, version: InspectionVersion) -> Value {
    match command {
        seq::Command::Participant(item) | seq::Command::CreateParticipant(item) => {
            let mut value = json!({
                "kind": "participant", "participant_kind": model::participant_kind(item.kind),
                "name": item.name, "alias": item.alias,
            });
            if matches!(command, seq::Command::CreateParticipant(_)) {
                value["create"] = json!(true);
            }
            if version == InspectionVersion::V2 {
                value["color"] = json!(item.color);
                value["stereotypes"] = json!(item.stereotypes);
            }
            value
        }
        seq::Command::Message(item) => {
            let mut value = json!({
                "kind": "message", "left": sequence_endpoint(&item.left), "right": sequence_endpoint(&item.right),
                "arrow": item.arrow, "points_left": item.points_left, "line": model::line(item.line),
                "head": model::head(item.head), "parallel": item.parallel_marker.is_some(),
                "changes": item.changes.iter().copied().map(model::activation_kind).collect::<Vec<_>>(),
                "label": item.label,
            });
            if let (InspectionVersion::V2, Some(color)) = (version, &item.color) {
                value["color"] = json!(color);
            }
            if let Some(details) = model::arrow_details(item.arrow_details) {
                value["arrow_details"] = details;
            }
            value
        }
        seq::Command::Divider { label, .. } => json!({"kind": "divider", "label": label}),
        seq::Command::Delay { label, .. } => json!({"kind": "delay", "label": label}),
        seq::Command::Return {
            label,
            color,
            parallel,
        } => {
            let mut value = json!({"kind": "return", "label": label});
            if let Some(color) = color {
                value["color"] = json!(color);
            }
            if *parallel {
                value["parallel"] = json!(true);
            }
            value
        }
        seq::Command::Activation {
            participant, kind, ..
        } => json!({
            "kind": "activation", "participant": participant, "activation_kind": model::activation_kind(*kind),
        }),
        seq::Command::DeactivateCurrent => json!({"kind": "deactivate-current"}),
        seq::Command::Autoactivate(enabled) => json!({"kind": "autoactivate", "enabled": enabled}),
        seq::Command::Autonumber(command) => {
            use crate::ast::sequence_numbering::Command;
            let mut value = json!({"kind": "autonumber"});
            let (step, format) = match command {
                Command::Start {
                    counter,
                    step,
                    format,
                } => {
                    value["start"] = counter
                        .scalar()
                        .map_or_else(|| json!(counter.text()), |start| json!(start));
                    (step, format)
                }
                Command::Resume { step, format } => {
                    value["action"] = json!("resume");
                    (step, format)
                }
                Command::Stop => return json!({"kind": "autonumber", "action": "stop"}),
                Command::Increment(position) => {
                    value["action"] = json!("inc");
                    if let Some(position) = position {
                        value["position"] = json!(position);
                    }
                    return value;
                }
            };
            if let Some(step) = step {
                value["step"] = json!(step);
            }
            if let Some(format) = format {
                value["format"] = json!(format.pattern);
            }
            value
        }
        seq::Command::Alt(label) => json!({"kind": "alt", "label": label}),
        seq::Command::Opt(label) => json!({"kind": "opt", "label": label}),
        seq::Command::Else(label) => json!({"kind": "else", "label": label}),
        seq::Command::Fragment {
            kind,
            title,
            branch,
            tab_color,
            parallel,
        } => {
            let keyword = match kind {
                diagrs_sequence::FragmentKind::Alternative => "alt",
                diagrs_sequence::FragmentKind::Optional => "opt",
                diagrs_sequence::FragmentKind::Loop => "loop",
                diagrs_sequence::FragmentKind::Group => "group",
                diagrs_sequence::FragmentKind::Parallel => "par",
                diagrs_sequence::FragmentKind::Parallel2 => "par2",
                diagrs_sequence::FragmentKind::Break => "break",
                diagrs_sequence::FragmentKind::Critical => "critical",
                diagrs_sequence::FragmentKind::Partition => "partition",
            };
            let mut value = branch_header(keyword, branch, version);
            if *parallel {
                value["parallel"] = json!(true);
            }
            if version == InspectionVersion::V2 {
                if let Some(title) = title {
                    value["title"] = json!(title);
                }
                if let Some(color) = tab_color {
                    value["tab_color"] = json!(color);
                }
            }
            value
        }
        seq::Command::Branch { also, header } => {
            branch_header(if *also { "also" } else { "else" }, header, version)
        }
        seq::Command::End => json!({"kind": "end"}),
        seq::Command::Teoz(enabled) => json!({"kind": "teoz", "enabled": enabled}),
    }
}

fn branch_header(kind: &str, branch: &seq::BranchHeader, version: InspectionVersion) -> Value {
    let mut value = json!({"kind": kind, "label": branch.label});
    if let (InspectionVersion::V2, Some(color)) = (version, &branch.color) {
        value["color"] = json!(color);
    }
    value
}

fn sequence_endpoint(endpoint: &seq::Endpoint) -> Value {
    match endpoint {
        seq::Endpoint::Named(name) => json!({"kind": "named", "name": name}),
        seq::Endpoint::Aliased { name, alias } => {
            json!({"kind": "named", "name": name, "alias": alias})
        }
        seq::Endpoint::External(side) => json!({"kind": "external", "side": model::side(*side)}),
    }
}
