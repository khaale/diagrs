use diagrs::{
    inspection::{InspectionVersion::V2, InspectionView, SCHEMA_V2},
    Application, Block, Completeness, DiagnosticKind, Frontend, Origin, SourceFile,
};
use diagrs_bpmn::{ast::Ast, Bpmn, NOTATION};
use diagrs_process::{
    view::{AuthoredPlanes, Bounds, Occurrence},
    InsertError, Model, Node, NodeKind, Process, ProcessFamily, SequenceFlow, MODEL_SCHEMA,
};
use serde_json::{json, Value};

const BRANCHING: &str = include_str!("../fixtures/branching.bpmn");
const NO_DI: &str = include_str!("../fixtures/branching-no-di.bpmn");
const PREFIXES: &str = include_str!("../fixtures/branching-prefixes.bpmn");
const DANGLING: &str = include_str!("../fixtures/branching-dangling.bpmn");
const TWO_PLANES: &str = include_str!("../fixtures/branching-two-planes.bpmn");

fn application() -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, Bpmn);
    app.register_family::<ProcessFamily>().unwrap();
    app
}

fn analyze(source: &SourceFile) -> Block {
    let (mut blocks, diagnostics) = application().analyze_recovering(NOTATION, source).unwrap();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert_eq!(blocks.len(), 1);
    blocks.pop().unwrap()
}

fn inspect(app: &Application, notation: &str, source: &SourceFile, view: InspectionView) -> Value {
    let wire =
        serde_json::to_value(app.inspect_versioned(notation, source, view, V2).unwrap()).unwrap();
    validate(SCHEMA_V2, &wire);
    wire
}

fn validate(schema: &str, value: &Value) {
    let schema = serde_json::from_str(schema).unwrap();
    jsonschema::draft202012::new(&schema)
        .unwrap()
        .validate(value)
        .unwrap();
}

fn facts(model: &Model) -> Value {
    json!({
        "processes": model.processes().iter().map(|p| (&p.id, &p.name)).collect::<Vec<_>>(),
        "nodes": model.nodes().iter()
            .map(|n| (&n.id, &n.process, n.kind.as_str(), &n.name)).collect::<Vec<_>>(),
        "flows": model.flows().iter()
            .map(|f| (&f.id, &f.process, &f.source, &f.target, &f.name)).collect::<Vec<_>>(),
    })
}

fn wire_slice<'a>(source: &'a SourceFile, range: &Value) -> &'a str {
    assert_eq!(range["source_id"], source.path().to_str().unwrap());
    &source.text()
        [range["start"].as_u64().unwrap() as usize..range["end"].as_u64().unwrap() as usize]
}

fn geometry(bounds: &Bounds) -> (f64, f64, f64, f64) {
    (bounds.x, bounds.y, bounds.width, bounds.height)
}

#[test]
fn branching_model_and_portable_view_use_authored_ids() {
    let source = SourceFile::new("branching.bpmn", BRANCHING);
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<ProcessFamily>().unwrap();
    let kind = NodeKind::as_str;
    assert_eq!(
        facts(model),
        json!({
            "processes": [["Intake", "Review request"]],
            "nodes": [
                ["Start", "Intake", kind(NodeKind::StartEvent), "Reçu"],
                ["Review", "Intake", kind(NodeKind::Task), "Réviser & décider"],
                ["Decision", "Intake", kind(NodeKind::ExclusiveGateway), "Approuvé ?"],
                ["Accepted", "Intake", kind(NodeKind::EndEvent), "Accepté"],
                ["Rejected", "Intake", kind(NodeKind::EndEvent), "Refusé"],
            ],
            "flows": [
                ["Begin", "Intake", "Start", "Review", null],
                ["Evaluate", "Intake", "Review", "Decision", null],
                ["Yes", "Intake", "Decision", "Accepted", "Oui"],
                ["No", "Intake", "Decision", "Rejected", "Non"],
            ],
        })
    );
    assert_eq!(model.nodes_in("Intake").count(), 5);
    assert_eq!(model.flows_in("Intake").count(), 4);
    assert_eq!(model.incoming("Decision").next().unwrap().id, "Evaluate");
    assert_eq!(
        model
            .outgoing("Decision")
            .map(|f| f.id.as_str())
            .collect::<Vec<_>>(),
        ["Yes", "No"]
    );
    let review = model.node("Review").unwrap();
    let process = model.process(&review.process).unwrap();
    assert!(source
        .slice(&process.origin.authored)
        .unwrap()
        .starts_with("<bpmn:process id=\"Intake\""));
    assert!(source
        .slice(&review.origin.authored)
        .unwrap()
        .contains("Réviser &#38; décider"));
    assert_eq!(
        source
            .slice(&model.flow("No").unwrap().origin.authored)
            .unwrap(),
        r#"<bpmn:sequenceFlow id="No" name="Non" sourceRef="Decision" targetRef="Rejected" />"#
    );

    let app = application();
    let wire = inspect(&app, NOTATION, &source, InspectionView::Model);
    let block = &wire["blocks"][0];
    assert_eq!(block["family"], "diagrs.process");
    assert_eq!(
        block["projection"]["schema_id"],
        "urn:diagrs-process:model:1"
    );
    assert_eq!(block["data"]["kind"], "extension");
    let payload = &block["data"]["payload"];
    validate(MODEL_SCHEMA, payload);
    assert_eq!(payload["nodes"][1]["kind"], "task");
    assert_eq!(payload["nodes"][1]["name"], "Réviser & décider");
    assert_eq!(
        wire_slice(&source, &payload["nodes"][1]["origin"]["location"]),
        source.slice(&review.origin.authored).unwrap()
    );
    assert_eq!(payload["flows"][3]["target"], "Rejected");
    assert!(app
        .inspect(NOTATION, &source, InspectionView::Model)
        .unwrap()
        .blocks[0]
        .data
        .is_none());
}

#[test]
fn all_di_occurrences_preserve_geometry_and_source_in_order() {
    let source = SourceFile::new("branching.bpmn", BRANCHING);
    let block = analyze(&source);
    let model = block.model::<ProcessFamily>().unwrap();
    let views = AuthoredPlanes::from_block(&block).unwrap();
    let plane = views.first().unwrap();
    assert!(std::ptr::eq(views.plane("Intake_Plane").unwrap(), plane));
    assert!(views.plane("unknown").is_none());
    assert_eq!(plane.diagram_id.as_deref(), Some("Intake_Diagram"));
    assert_eq!(plane.diagram_name.as_deref(), Some("Intake overview"));
    assert_eq!(plane.process, "Intake");
    assert!(source
        .slice(&plane.source)
        .unwrap()
        .starts_with("<bpmndi:BPMNPlane"));
    assert!(source
        .slice(&plane.diagram_source)
        .unwrap()
        .starts_with("<bpmndi:BPMNDiagram"));
    assert_eq!(plane.occurrences.len(), 9);

    let shapes = [
        ("Start", (100., 152., 36., 36.), Some((85., 195., 66., 14.))),
        ("Review", (185., 130., 120., 80.), None),
        (
            "Decision",
            (355., 145., 50., 50.),
            Some((335., 201., 88., 14.)),
        ),
        (
            "Accepted",
            (505., 82., 36., 36.),
            Some((490., 58., 66., 14.)),
        ),
        (
            "Rejected",
            (505., 222., 36., 36.),
            Some((490., 267., 66., 14.)),
        ),
    ];
    for (item, (id, bounds, label)) in plane.occurrences.iter().zip(shapes) {
        let Occurrence::Shape(shape) = item else {
            panic!("Expected shape for {id}")
        };
        assert_eq!(shape.node, id);
        assert!(model.node(id).is_some());
        assert_eq!(shape.id.as_deref(), Some(format!("{id}_di").as_str()));
        assert_eq!(geometry(&shape.bounds), bounds);
        assert_eq!(shape.label_bounds.as_ref().map(geometry), label);
        assert_eq!(shape.marker_visible, (id == "Decision").then_some(true));
        assert!(source
            .slice(&shape.source)
            .unwrap()
            .contains(&format!(r#"bpmnElement="{id}""#)));
        assert!(source
            .slice(&shape.bounds.source)
            .unwrap()
            .starts_with("<dc:Bounds"));
    }

    let edges: [(_, &[(f64, f64)], _); 4] = [
        ("Begin", &[(136., 170.), (185., 170.)], None),
        ("Evaluate", &[(305., 170.), (355., 170.)], None),
        (
            "Yes",
            &[(380., 145.), (380., 100.), (505., 100.)],
            Some((424., 82., 30., 14.)),
        ),
        (
            "No",
            &[(380., 195.), (380., 240.), (505., 240.)],
            Some((424., 222., 30., 14.)),
        ),
    ];
    for (item, (id, route, label)) in plane.occurrences[5..].iter().zip(edges) {
        let Occurrence::Edge(edge) = item else {
            panic!("Expected edge for {id}")
        };
        assert_eq!(edge.flow, id);
        assert!(model.flow(id).is_some());
        assert_eq!(edge.id.as_deref(), Some(format!("{id}_di").as_str()));
        assert!(source
            .slice(&edge.source)
            .unwrap()
            .contains(&format!(r#"bpmnElement="{id}""#)));
        assert_eq!(
            edge.waypoints
                .iter()
                .map(|p| (p.x, p.y))
                .collect::<Vec<_>>(),
            route
        );
        assert!(edge
            .waypoints
            .iter()
            .all(|p| source.slice(&p.source).unwrap().starts_with("<di:waypoint")));
        assert_eq!(edge.label_bounds.as_ref().map(geometry), label);
    }

    let without_di = SourceFile::new("branching.bpmn", NO_DI);
    let without_di_block = analyze(&without_di);
    without_di_block.validate_strict().unwrap();
    assert!(AuthoredPlanes::from_block(&without_di_block).is_none());
    let app = application();
    let original_wire = inspect(&app, NOTATION, &source, InspectionView::Model);
    let model_only_wire = inspect(&app, NOTATION, &without_di, InspectionView::Model);
    assert_eq!(
        original_wire["blocks"][0]["data"],
        model_only_wire["blocks"][0]["data"]
    );
}

#[test]
fn namespace_prefixes_and_default_model_namespace_preserve_identity_and_utf8_ranges() {
    let original = SourceFile::new("branching.bpmn", BRANCHING);
    let original_block = analyze(&original);
    let facts_before = facts(original_block.model::<ProcessFamily>().unwrap());
    let default_namespace = BRANCHING
        .replace("xmlns:bpmn=", "xmlns=")
        .replace("bpmn:", "");
    let alternate = [
        ("branching-prefixes.bpmn", PREFIXES, "<model:task "),
        ("default.bpmn", &default_namespace, "<task "),
    ];
    let app = application();
    for (path, xml, task_tag) in alternate {
        let source = SourceFile::new(path, xml);
        let ast = Ast::parse(&source).unwrap();
        let task = ast.elements().iter().find(|e| e.name == "task").unwrap();
        let name = task.attribute("name").unwrap();
        assert_eq!(name.value, "Réviser & décider");
        assert_eq!(source.slice(&name.source), Some("Réviser &#38; décider"));
        assert!(source.slice(&task.source).unwrap().starts_with(task_tag));
        let block = ast.analyze();
        block.validate_strict().unwrap();
        assert_eq!(facts(block.model::<ProcessFamily>().unwrap()), facts_before);
        assert_eq!(
            AuthoredPlanes::from_block(&block)
                .unwrap()
                .first()
                .unwrap()
                .occurrences
                .len(),
            9
        );

        let wire = inspect(&app, NOTATION, &source, InspectionView::Ast);
        assert_eq!(
            wire["blocks"][0]["projection"]["schema_id"],
            "urn:diagrs-bpmn:xml-ast:1"
        );
        let payload = &wire["blocks"][0]["data"]["payload"];
        validate(diagrs_bpmn::ast::SCHEMA, payload);
        let elements = payload["elements"].as_array().unwrap();
        let task = elements.iter().find(|e| e["name"] == "task").unwrap();
        assert_eq!(
            elements[task["parent"].as_u64().unwrap() as usize]["name"],
            "process"
        );
        let name = task["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == "name")
            .unwrap();
        assert_eq!(
            wire_slice(&source, &name["source"]),
            "Réviser &#38; décider"
        );
    }

    let qname = SourceFile::new(
        "qname.bpmn",
        BRANCHING
            .replace(
                "xmlns:bpmn=",
                r#"xmlns:local="https://diagrs.example/bpmn" xmlns:bpmn="#,
            )
            .replace(r#"targetRef="Accepted""#, r#"targetRef="local:Accepted""#)
            .replace(">Yes</bpmn:outgoing>", ">local:Yes</bpmn:outgoing>")
            .replace(r#"bpmnElement="Intake""#, r#"bpmnElement="local:Intake""#),
    );
    analyze(&qname).validate_strict().unwrap();
}

#[test]
fn dangling_reference_reports_value_and_preserves_valid_graph_and_di() {
    let source = SourceFile::new("branching-dangling.bpmn", DANGLING);
    let block = analyze(&source);
    assert_eq!(block.completeness(), Completeness::Partial);
    let model = block.model::<ProcessFamily>().unwrap();
    assert_eq!(model.nodes().len(), 5);
    assert_eq!(model.flows().len(), 3);
    assert!(model.flow("Yes").is_some());
    assert!(model.flow("No").is_none());
    assert!(model.node("Rejected").is_some());
    assert!(model.node("Missing_é").is_none());
    let plane = AuthoredPlanes::from_block(&block).unwrap().first().unwrap();
    assert_eq!(plane.occurrences.len(), 8);
    assert_eq!(
        block
            .diagnostics()
            .iter()
            .map(|d| (d.kind, source.slice(d.source.as_ref().unwrap()).unwrap()))
            .collect::<Vec<_>>(),
        [
            (DiagnosticKind::Resolution, "Missing_é"),
            (DiagnosticKind::Resolution, "No"),
            (DiagnosticKind::Resolution, "No"),
            (DiagnosticKind::Resolution, "No")
        ]
    );
    let wire = inspect(&application(), NOTATION, &source, InspectionView::Model);
    let block = &wire["blocks"][0];
    assert_eq!(block["completeness"], "partial");
    assert_eq!(block["projection"]["status"], "available");
    assert_eq!(
        wire_slice(&source, &block["diagnostics"][0]["source"]),
        "Missing_é"
    );
}

#[test]
fn authored_node_references_are_checked_without_changing_sequence_flow_endpoints() {
    let xml = BRANCHING
        .replace(">Evaluate</bpmn:outgoing>", "> Missing_é </bpmn:outgoing>")
        .replace(">Begin</bpmn:incoming>", ">Evaluate</bpmn:incoming>");
    let source = SourceFile::new("inconsistent.bpmn", xml);
    let block = analyze(&source);
    assert_eq!(block.completeness(), Completeness::Partial);
    let model = block.model::<ProcessFamily>().unwrap();
    assert_eq!(model.incoming("Review").next().unwrap().id, "Begin");
    assert_eq!(model.outgoing("Review").next().unwrap().id, "Evaluate");
    assert_eq!(model.flows().len(), 4);
    assert_eq!(
        block
            .diagnostics()
            .iter()
            .map(|d| (d.kind, source.slice(d.source.as_ref().unwrap()).unwrap()))
            .collect::<Vec<_>>(),
        [
            (DiagnosticKind::Resolution, "Evaluate"),
            (DiagnosticKind::Resolution, "Missing_é")
        ]
    );
    let wire = inspect(&application(), NOTATION, &source, InspectionView::Ast);
    let payload = &wire["blocks"][0]["data"]["payload"];
    let missing = payload["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|element| &element["flow_reference"])
        .find(|reference| reference["value"] == "Missing_é")
        .unwrap();
    assert_eq!(wire_slice(&source, &missing["source"]), "Missing_é");
}

#[test]
fn attribute_spans_handle_long_xml_names_and_whitespace_before_the_value() {
    let long_name = "é".repeat(33_000);
    let gap = " ".repeat(300);
    let xml = BRANCHING.replace(
        r#"id="Review" name="Réviser &#38; décider""#,
        &format!("id=\"Review\" {long_name}='unused' name{gap}= 'Réviser &#38; décider'"),
    );
    let source = SourceFile::new("long-attributes.bpmn", xml);
    let ast = Ast::parse(&source).unwrap();
    let task = ast
        .elements()
        .iter()
        .find(|element| element.name == "task")
        .unwrap();
    assert_eq!(
        source.slice(&task.attribute(&long_name).unwrap().source),
        Some("unused")
    );
    let name = task.attribute("name").unwrap();
    assert_eq!(name.value, "Réviser & décider");
    assert_eq!(source.slice(&name.source), Some("Réviser &#38; décider"));
}

#[test]
fn two_planes_bind_the_same_process_with_distinct_authored_occurrences() {
    let source = SourceFile::new("branching-two-planes.bpmn", TWO_PLANES);
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let views = AuthoredPlanes::from_block(&block).unwrap();
    assert_eq!(views.planes.len(), 2);
    let first = views.first().unwrap();
    let alternate = views.plane("Intake_Plane_Alternate").unwrap();
    assert_eq!(first.id.as_deref(), Some("Intake_Plane"));
    assert_eq!(first.process, alternate.process);
    assert_eq!(
        alternate.diagram_id.as_deref(),
        Some("Intake_Diagram_Alternate")
    );
    assert_eq!(alternate.occurrences.len(), 9);
    let shapes = [
        (
            "Start",
            (-225., 52., 36., 36.),
            Some((-247.5, 95., 66., 14.)),
        ),
        ("Review", (-97.5, 30., 120., 80.), None),
        (
            "Decision",
            (157.5, 45., 50., 50.),
            Some((127.5, 101., 88., 14.)),
        ),
        (
            "Accepted",
            (382.5, -18., 36., 36.),
            Some((360., -42., 66., 14.)),
        ),
        (
            "Rejected",
            (382.5, 122., 36., 36.),
            Some((360., 167., 66., 14.)),
        ),
    ];
    for (item, (id, bounds, label)) in alternate.occurrences.iter().zip(shapes) {
        let Occurrence::Shape(shape) = item else {
            panic!("Expected alternate shape for {id}")
        };
        assert_eq!(shape.node, id);
        assert_eq!(
            shape.id.as_deref(),
            Some(format!("{id}_di_Alternate").as_str())
        );
        assert_eq!(geometry(&shape.bounds), bounds);
        assert_eq!(shape.label_bounds.as_ref().map(geometry), label);
    }

    let edges: [(_, &[(f64, f64)], _); 4] = [
        ("Begin", &[(-189., 70.), (-97.5, 70.)], None),
        ("Evaluate", &[(22.5, 70.), (157.5, 70.)], None),
        (
            "Yes",
            &[(182.5, 45.), (182.5, 0.), (382.5, 0.)],
            Some((261., -18., 30., 14.)),
        ),
        (
            "No",
            &[(182.5, 95.), (182.5, 140.), (382.5, 140.)],
            Some((261., 122., 30., 14.)),
        ),
    ];
    for (item, (id, route, label)) in alternate.occurrences[5..].iter().zip(edges) {
        let Occurrence::Edge(edge) = item else {
            panic!("Expected alternate edge for {id}")
        };
        assert_eq!(edge.flow, id);
        assert_eq!(
            edge.id.as_deref(),
            Some(format!("{id}_di_Alternate").as_str())
        );
        assert_eq!(
            edge.waypoints
                .iter()
                .map(|p| (p.x, p.y))
                .collect::<Vec<_>>(),
            route
        );
        assert_eq!(edge.label_bounds.as_ref().map(geometry), label);
    }
}

#[test]
fn unsupported_constructs_and_invalid_geometry_recover_without_resolving_imports() {
    let xml = BRANCHING
        .replace("<bpmn:process", r#"<bpmn:import location="file:///unused.bpmn" importType="http://www.omg.org/spec/BPMN/20100524/MODEL" namespace="urn:external" /><bpmn:process"#)
        .replace("<bpmn:outgoing>Evaluate</bpmn:outgoing>", r#"<ext:task xmlns:ext="urn:vendor" id="Foreign" />"#)
        .replace("x=\"380\" y=\"100\"", "x=\"NaN\" y=\"100\"");
    let source = SourceFile::new("recovery.bpmn", xml);
    let block = analyze(&source);
    let model = block.model::<ProcessFamily>().unwrap();
    assert_eq!(model.nodes().len(), 5);
    assert_eq!(model.flows().len(), 4);
    let views = AuthoredPlanes::from_block(&block).unwrap();
    assert_eq!(views.first().unwrap().occurrences.len(), 8);
    let diagnostics = block
        .diagnostics()
        .iter()
        .map(|d| (d.kind, source.slice(d.source.as_ref().unwrap()).unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), 3);
    assert!(diagnostics.contains(&(DiagnosticKind::Analysis, "NaN")));
    assert!(diagnostics.iter().any(
        |(kind, text)| *kind == DiagnosticKind::Unsupported && text.starts_with("<bpmn:import")
    ));
    assert!(diagnostics
        .iter()
        .any(|(kind, text)| *kind == DiagnosticKind::Unsupported && text.starts_with("<ext:task")));
}

#[test]
fn malformed_xml_and_dtd_are_document_diagnostics() {
    let app = application();
    let dtd = BRANCHING.replace(
        "<bpmn:definitions",
        "<!-- é: <!DOCTYPE in a comment -->\n<!DOCTYPE definitions SYSTEM 'file:///unused.dtd'>\n<bpmn:definitions",
    );
    let invalid = BRANCHING.replace("</bpmn:task>", "</bpmn:endEvent>");
    for (xml, expected) in [
        (dtd, DiagnosticKind::Unsupported),
        (invalid, DiagnosticKind::Syntax),
    ] {
        let source = SourceFile::new("invalid.bpmn", xml);
        let (blocks, diagnostics) = app.analyze_recovering(NOTATION, &source).unwrap();
        assert!(blocks.is_empty());
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].kind, expected);
        assert!(source
            .slice(diagnostics[0].source.as_ref().unwrap())
            .is_some());
        let wire = inspect(&app, NOTATION, &source, InspectionView::Model);
        assert!(wire["blocks"].as_array().unwrap().is_empty());
        assert_eq!(wire["diagnostics"].as_array().unwrap().len(), 1);
        if expected == DiagnosticKind::Unsupported {
            let range = &wire["diagnostics"][0]["source"];
            assert_eq!(wire_slice(&source, range), "<!DOCTYPE");
            assert_eq!(range["start"], source.text().rfind("<!DOCTYPE").unwrap());
        }
    }
}

#[test]
fn separately_constructed_model_uses_the_same_registered_projector() {
    struct PlainProcess;
    impl Frontend for PlainProcess {
        fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, diagrs::Diagnostic> {
            let origin = Origin::direct(source.full_span());
            let mut model = Model::default();
            for id in ["A", "B"] {
                model
                    .insert_process(Process {
                        id: id.into(),
                        name: None,
                        origin: origin.clone(),
                    })
                    .unwrap();
            }
            for (id, process) in [("start", "A"), ("task", "A"), ("elsewhere", "B")] {
                model
                    .insert_node(Node {
                        id: id.into(),
                        process: process.into(),
                        name: None,
                        kind: if id == "start" {
                            NodeKind::StartEvent
                        } else {
                            NodeKind::Task
                        },
                        origin: origin.clone(),
                    })
                    .unwrap();
            }
            let mut flow = SequenceFlow {
                id: "route".into(),
                process: "A".into(),
                name: None,
                source: "start".into(),
                target: "elsewhere".into(),
                origin: origin.clone(),
            };
            assert_eq!(
                model.insert_flow(flow.clone()),
                Err(InsertError::InvalidTarget)
            );
            flow.target = "task".into();
            model.insert_flow(flow.clone()).unwrap();
            assert_eq!(model.insert_flow(flow), Err(InsertError::DuplicateId));
            Ok(vec![Block::new::<ProcessFamily>(source.full_span(), model)])
        }
    }

    let mut app = Application::new();
    app.register_frontend("plain", PlainProcess);
    app.register_family::<ProcessFamily>().unwrap();
    let source = SourceFile::new("plain", "A: start -> task");
    let wire = inspect(&app, "plain", &source, InspectionView::Model);
    let payload = &wire["blocks"][0]["data"]["payload"];
    validate(MODEL_SCHEMA, payload);
    assert_eq!(payload["flows"][0]["target"], "task");
    assert_eq!(payload["flows"].as_array().unwrap().len(), 1);
    assert_eq!(
        wire_slice(&source, &payload["flows"][0]["origin"]["authored"]),
        "A: start -> task"
    );
}
