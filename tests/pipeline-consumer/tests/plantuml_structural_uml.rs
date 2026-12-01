#[path = "../support/structural_uml_facts.rs"]
mod structural_uml_facts;
#[path = "../support/structural_uml_models.rs"]
mod structural_uml_models;

use diagrs::{
    inspection::{InspectionVersion::V2, InspectionView, SCHEMA_V2},
    plantuml::{self, ast::DiagramKind},
    structural::uml::{class, deployment, object, use_case},
    Application, Family, SourceFile,
};
use serde_json::{json, Value};

const CLASS: &str = include_str!("../../plantuml-baseline/cases/m7p-class/input.puml");
const OBJECT: &str = include_str!("../../plantuml-baseline/cases/m7p-object/input.puml");
const USE_CASE: &str = include_str!("../../plantuml-baseline/cases/m7p-use-case/input.puml");
const DEPLOYMENT: &str = include_str!("../../plantuml-baseline/cases/m7p-deployment/input.puml");
const MIXED: &str = include_str!("../../plantuml-baseline/cases/m7p-mixed/input.puml");

fn application(frontend: plantuml::PlantUml) -> Application {
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, frontend);
    app.register_family::<class::Class>().unwrap();
    app.register_family::<object::Object>().unwrap();
    app.register_family::<use_case::UseCase>().unwrap();
    app.register_family::<deployment::Deployment>().unwrap();
    app.register_family::<diagrs::sequence::Sequence>().unwrap();
    app.register_family::<diagrs::structural::Structural>()
        .unwrap();
    app.register_family::<diagrs::state::StateMachine>()
        .unwrap();
    app
}

fn inspect(app: &Application, source: &SourceFile, view: InspectionView) -> Value {
    serde_json::to_value(
        app.inspect_versioned(plantuml::NOTATION, source, view, V2)
            .unwrap(),
    )
    .unwrap()
}

fn slice<'a>(source: &'a SourceFile, span: &Value) -> &'a str {
    assert_eq!(span["source_id"], source.path().to_str().unwrap());
    let start = span["start"].as_u64().unwrap() as usize;
    let end = span["end"].as_u64().unwrap() as usize;
    &source.text()[start..end]
}

#[test]
fn unchanged_inputs_match_independently_constructed_models_and_navigate_to_source() {
    let app = application(plantuml::PlantUml::default());
    let oracle = structural_uml_models::application();
    let expected: Value = serde_json::from_str(structural_uml_facts::EXPECTED).unwrap();
    let schema = jsonschema::draft202012::new(&serde_json::from_str(SCHEMA_V2).unwrap()).unwrap();
    let fixtures = [
        (
            "class",
            CLASS,
            class::Class::KEY,
            DiagramKind::Class,
            "class.diagram",
            structural_uml_models::CLASS,
            &[1, 4, 5, 8, 9, 10, 2, 6][..],
        ),
        (
            "object",
            OBJECT,
            object::Object::KEY,
            DiagramKind::Object,
            "object.diagram",
            structural_uml_models::OBJECT,
            &[1, 5, 6, 2, 3][..],
        ),
        (
            "use_case",
            USE_CASE,
            use_case::UseCase::KEY,
            DiagramKind::UseCase,
            "use-case.diagram",
            structural_uml_models::USE_CASE,
            &[1, 2, 3, 4, 5, 7, 8, 9][..],
        ),
        (
            "deployment",
            DEPLOYMENT,
            deployment::Deployment::KEY,
            DiagramKind::Deployment,
            "deployment.diagram",
            structural_uml_models::DEPLOYMENT,
            &[1, 2, 3, 6, 7, 9][..],
        ),
    ];
    for (kind, input, family, diagram_kind, other_name, other_input, fact_lines) in fixtures {
        let source = SourceFile::new(format!("{kind}.puml"), input);
        let document = plantuml::Document::scan(&source);
        let expanded = document.expand(0, &plantuml::BundledLibraries).unwrap();
        let ast = expanded.parse();
        assert_eq!(ast.diagram_kind(), diagram_kind);
        assert!(ast
            .nodes()
            .iter()
            .all(|node| matches!(node.kind, plantuml::ast::NodeKind::StructuralUml(_))));

        let model = inspect(&app, &source, InspectionView::Model);
        schema.validate(&model).unwrap();
        let block = &model["blocks"][0];
        assert_eq!(block["family"], family);
        assert_eq!(block["diagnostics"], json!([]));
        assert_eq!(block["completeness"], "complete");
        assert_eq!(
            block["projection"],
            json!({"status": "available", "schema_id": "urn:diagrs-structural:uml:1"})
        );
        let data = &block["data"];
        assert_eq!(data["kind"], "extension");
        let payload = &data["payload"];
        assert_eq!(payload["kind"], kind);
        let facts = structural_uml_facts::facts(payload);
        assert_eq!(facts, expected[kind]);
        let independent = oracle
            .inspect_versioned(
                structural_uml_models::NOTATION,
                &SourceFile::new(other_name, other_input),
                InspectionView::Model,
                V2,
            )
            .unwrap();
        let independent = independent.blocks[0].block.data.as_ref().unwrap();
        assert_eq!(facts, structural_uml_facts::facts(&independent["payload"]));

        let lines: Vec<_> = input.lines().map(str::trim).collect();
        let commands: Vec<_> = ["elements", "relations", "members", "fields"]
            .iter()
            .filter_map(|&inventory| payload[inventory].as_array())
            .flatten()
            .map(|fact| {
                let origin = &fact["origin"];
                assert_eq!(origin["authored"], origin["location"]);
                assert_eq!(origin["includes"], json!([]));
                assert_eq!(origin["invocations"], json!([]));
                slice(&source, &origin["authored"])
            })
            .collect();
        assert_eq!(
            commands,
            fact_lines.iter().map(|&i| lines[i]).collect::<Vec<_>>()
        );

        let syntax = inspect(&app, &source, InspectionView::Ast);
        schema.validate(&syntax).unwrap();
        let syntax = &syntax["blocks"][0]["data"];
        assert_eq!(syntax["diagram_kind"], kind);
        let nodes = syntax["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), lines.len() - 2);
        for (node, line) in nodes.iter().zip(&lines[1..lines.len() - 1]) {
            assert_eq!(node["syntax"]["kind"], "structural_uml");
            assert_eq!(node["text"], *line);
            assert_eq!(slice(&source, &node["origin"]["location"]), *line);
        }

        let v1 = app
            .inspect(plantuml::NOTATION, &source, InspectionView::Ast)
            .unwrap();
        let syntax = v1.blocks[0].data.as_ref().unwrap();
        assert_eq!(syntax["diagram_kind"], "other_structural");
        assert!(syntax["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|node| node["syntax"]["kind"] == "recovery"));
        let v1 = app
            .inspect(plantuml::NOTATION, &source, InspectionView::Model)
            .unwrap();
        assert!(v1.blocks[0].data.is_none());
    }
}

#[test]
fn mixed_document_recovers_one_block_and_keeps_later_ranges_and_families() {
    let app = application(plantuml::PlantUml::default());
    let source = SourceFile::new("mixed.puml", MIXED);
    let model = inspect(&app, &source, InspectionView::Model);
    let syntax = inspect(&app, &source, InspectionView::Ast);
    let expected = [
        ("classes", class::Class::KEY, "class"),
        ("objects", object::Object::KEY, "object"),
        ("workflow", use_case::UseCase::KEY, "use_case"),
        ("deployment", deployment::Deployment::KEY, "deployment"),
        ("sequence", diagrs::sequence::Sequence::KEY, "sequence"),
        (
            "components",
            diagrs::structural::Structural::KEY,
            "component",
        ),
        ("state", diagrs::state::StateMachine::KEY, "state"),
    ];
    let blocks = model["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), expected.len());
    for (index, (name, family, diagram_kind)) in expected.into_iter().enumerate() {
        let block = &blocks[index];
        assert_eq!(block["family"], family);
        assert_eq!(
            block["completeness"],
            if index == 0 { "partial" } else { "complete" }
        );
        let ast = &syntax["blocks"][index];
        assert_eq!(ast["data"]["diagram_kind"], diagram_kind);
        assert_eq!(ast["source"], block["source"]);
        let text = slice(&source, &block["source"]);
        assert!(text.starts_with(&format!("@startuml {name}\n")), "{text}");
        assert!(text.ends_with("@enduml"), "{text}");
        for node in ast["data"]["nodes"].as_array().unwrap() {
            assert!(text.contains(slice(&source, &node["origin"]["location"])));
        }
    }

    let partial = &blocks[0];
    assert_eq!(
        partial["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| (
                item["kind"].as_str().unwrap(),
                slice(&source, &item["source"])
            ))
            .collect::<Vec<_>>(),
        [
            ("unsupported", "enum Options {"),
            ("unsupported", "One"),
            ("unsupported", "Two"),
            ("unsupported", "}"),
            ("resolution", "Child --> Missing"),
        ]
    );
    let (typed, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    assert!(typed[0].validate_strict().is_err());
    let classes = typed[0].model::<class::Class>().unwrap();
    let graph = classes.graph();
    assert_eq!(graph.elements().len(), 2);
    assert_eq!(graph.relations().len(), 1);
    let inheritance = &graph.relations()[0];
    assert_eq!(inheritance.kind, class::RelationKind::Inheritance);
    assert_eq!(graph.element(inheritance.from).unwrap().name, "Child");
    assert_eq!(graph.element(inheritance.to).unwrap().name, "Base");
    assert_eq!(
        source.slice(inheritance.origin.location()),
        Some("Child --|> Base")
    );

    let objects = typed[1].model::<object::Object>().unwrap();
    assert_eq!(
        objects.graph().relations()[0].kind,
        object::RelationKind::DirectedLink
    );
    let use_cases = typed[2].model::<use_case::UseCase>().unwrap();
    let include = &use_cases.graph().relations()[1];
    assert_eq!(include.label.as_deref(), Some("card check"));
    let deployments = typed[3].model::<deployment::Deployment>().unwrap().graph();
    let connection = &deployments.relations()[0];
    assert_eq!(deployments.element(connection.from).unwrap().name, "Store");
    assert_eq!(deployments.element(connection.to).unwrap().name, "App");
}

#[test]
fn expanded_declarations_keep_include_definition_and_invocation_origins() {
    use std::path::Path;

    let source = SourceFile::new(
        "input.puml",
        "@startuml\n!include classes.iuml\n$add()\n@enduml\n",
    );
    let definitions = SourceFile::new(
        "classes.iuml",
        "!procedure $add()\nclass Café\n!endprocedure",
    );
    let resolver = move |_: &Path, relative: &Path| {
        (relative == Path::new("classes.iuml")).then(|| definitions.clone())
    };
    let options = plantuml::InputOptions {
        permissions: plantuml::InputPermissions {
            local_files: true,
            macros_and_procedures: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let app = application(plantuml::PlantUml::with_options(resolver, options));
    let ast = inspect(&app, &source, InspectionView::Ast);
    let node = &ast["blocks"][0]["data"]["nodes"][0];
    assert_eq!(node["text"], "class Café");
    let structure = inspect(&app, &source, InspectionView::Model);
    let block = &structure["blocks"][0];
    assert_eq!(block["completeness"], "complete");
    let origin = &block["data"]["payload"]["elements"][0]["origin"];
    assert_eq!(origin, &node["origin"]);
    assert_eq!(origin["authored"]["source_id"], "classes.iuml");
    assert_eq!(
        slice(&source, &origin["includes"][0]),
        "!include classes.iuml"
    );
    assert_eq!(slice(&source, &origin["location"]), "$add()");
    assert_eq!(origin["invocations"][0]["site"], origin["location"]);
    assert_eq!(
        origin["invocations"][0]["definition"]["source_id"],
        "classes.iuml"
    );
}

#[test]
fn unsupported_class_body_and_invalid_alias_recover_without_changing_family() {
    let source = SourceFile::new(
        "classes.puml",
        "@startuml\nenum Phase {\nstart\nstop\n}\nclass Base\nclass Broken as [alias]\nclass Bare as Alias\nclass Child\nChild --|> Base\n@enduml\n",
    );
    let app = application(plantuml::PlantUml::default());
    let (blocks, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    let block = &blocks[0];
    assert!(block.validate_strict().is_err());
    let graph = block.model::<class::Class>().unwrap().graph();
    assert_eq!(
        graph
            .elements()
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
        ["Base", "Child"]
    );
    assert_eq!(graph.relations()[0].kind, class::RelationKind::Inheritance);
    let diagnostics: Vec<_> = block
        .diagnostics()
        .iter()
        .map(|diagnostic| source.slice(diagnostic.source.as_ref().unwrap()).unwrap())
        .collect();
    assert_eq!(
        diagnostics,
        [
            "enum Phase {",
            "start",
            "stop",
            "}",
            "class Broken as [alias]",
            "class Bare as Alias"
        ]
    );
}
