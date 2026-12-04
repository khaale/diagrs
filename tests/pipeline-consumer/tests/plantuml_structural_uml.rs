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
const CLASS_DETAILS: &str = include_str!("../../plantuml-baseline/cases/class-details/input.puml");
const CLASS_FACTS: &str = include_str!("../../plantuml-baseline/cases/class-details/expected.json");

const STRUCTURAL_GAPS: &str =
    include_str!("../../plantuml-baseline/cases/structural-input-gaps/input.puml");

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
fn repeated_class_star_rows_keep_separate_expansion_spans() {
    let source = SourceFile::new(
        "repeated-star-rows.puml",
        "@startuml\nclass Ledger {\n!foreach $i in [1,2]\n  ******\n!endfor\n}\n@enduml\n",
    );
    let app = application(plantuml::PlantUml::with_options(
        plantuml::BundledLibraries,
        plantuml::InputOptions {
            permissions: plantuml::InputPermissions {
                macros_and_procedures: true,
                functions_and_expressions: true,
                loops: true,
                ..Default::default()
            },
            ..Default::default()
        },
    ));
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let members = block.model::<class::Class>().unwrap().members();
    let [first, second] = members else {
        panic!("expected two authored star row occurrences")
    };
    assert_eq!(first.origin, second.origin);
    let labels = block.presentation::<diagrs::UmlPresentation>().unwrap();
    let expanded = |member: &class::Member| {
        let label = labels.member_label(member.id.index()).unwrap();
        assert_eq!(label.plain_text(), "**");
        label.blocks[0].origins[0]
            .expanded
            .as_ref()
            .unwrap()
            .bytes()
    };
    assert_ne!(expanded(first), expanded(second));
}

#[test]
fn nested_class_packages_keep_identity_relationship_and_origins() {
    let source = SourceFile::new(
        "class-packages.puml",
        include_str!("../fixtures/uml/class-packages.puml"),
    );
    let app = application(plantuml::PlantUml::default());
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let [block] = blocks.as_slice() else {
        panic!("expected one Class block")
    };
    block.validate_strict().unwrap();
    let model = block.model::<class::Class>().unwrap();
    let [outer, inner] = model.packages() else {
        panic!("expected two packages")
    };
    assert_eq!(outer.parent, None);
    assert_eq!(inner.parent, Some(outer.id));
    assert_eq!(model.package(inner.id).unwrap().name, "Invoice lifecycle");
    assert_eq!(
        source.slice(&outer.origin.authored),
        Some("package \"Billing\" {")
    );
    assert_eq!(
        source.slice(&inner.origin.authored),
        Some("package \"Invoice lifecycle\" {")
    );

    let [invoice, ledger] = model.graph().elements() else {
        panic!("expected two classifiers")
    };
    assert_eq!(model.package_of(invoice.id), Some(inner.id));
    assert_eq!(model.package_of(ledger.id), None);
    let [relation] = model.graph().relations() else {
        panic!("expected one relationship")
    };
    assert_eq!((relation.from, relation.to), (invoice.id, ledger.id));
    assert_eq!(
        source.slice(&relation.origin.authored),
        Some("Invoice --> Ledger : posts to")
    );

    let ast = inspect(&app, &source, InspectionView::Ast);
    let model = inspect(&app, &source, InspectionView::Model);
    let schema = jsonschema::draft202012::new(&serde_json::from_str(SCHEMA_V2).unwrap()).unwrap();
    schema.validate(&ast).unwrap();
    schema.validate(&model).unwrap();
    let payload = &model["blocks"][0]["data"]["payload"];
    assert_eq!(payload["packages"][1]["parent"], 0);
    assert_eq!(
        slice(&source, &payload["packages"][1]["origin"]["authored"]),
        "package \"Invoice lifecycle\" {"
    );
    assert_eq!(
        payload["membership"],
        json!([{"classifier": 0, "package": 1}])
    );

    let v1 = app
        .inspect(plantuml::NOTATION, &source, InspectionView::Model)
        .unwrap();
    assert!(v1.blocks[0].data.is_none());
    assert_eq!(v1.blocks[0].family, Some(class::Class::KEY));
}

#[test]
fn reopening_a_nested_package_reuses_its_identity_and_keeps_each_origin() {
    let source = SourceFile::new(
        "reopened.puml",
        "\
@startuml
package Billing {
  package Invoices {
    class Invoice
  }
}
package Billing {
  package Invoices {
    class Draft
  }
}
Invoice --> Draft
@enduml",
    );
    let app = application(plantuml::PlantUml::default());
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let model = blocks[0].model::<class::Class>().unwrap();
    let [outer, inner] = model.packages() else {
        panic!("expected two scoped packages")
    };
    assert_eq!(inner.parent, Some(outer.id));
    assert_eq!(outer.reopened.len(), 1);
    assert_eq!(inner.reopened.len(), 1);
    assert_eq!(
        source.slice(&inner.reopened[0].authored),
        Some("package Invoices {")
    );
    assert_ne!(inner.origin.authored, inner.reopened[0].authored);
    assert!(model
        .graph()
        .elements()
        .iter()
        .all(|element| model.package_of(element.id) == Some(inner.id)));
    let portable = inspect(&app, &source, InspectionView::Model);
    let reopened = &portable["blocks"][0]["data"]["payload"]["packages"][1]["reopened"];
    assert_eq!(reopened.as_array().unwrap().len(), 1);
    assert_eq!(
        slice(&source, &reopened[0]["authored"]),
        "package Invoices {"
    );
}

#[test]
fn class_details_match_reviewed_facts_in_direct_queries_and_inspection() {
    use diagrs::{DiagnosticKind, Frontend};

    let source = SourceFile::new("class-details.puml", CLASS_DETAILS);
    let expected: Value = serde_json::from_str(CLASS_FACTS).unwrap();
    let direct = plantuml::PlantUml::default().analyze(&source).unwrap();
    let app = application(plantuml::PlantUml::default());
    let model = inspect(&app, &source, InspectionView::Model);
    let ast = inspect(&app, &source, InspectionView::Ast);
    let schema = jsonschema::draft202012::new(&serde_json::from_str(SCHEMA_V2).unwrap()).unwrap();
    schema.validate(&model).unwrap();
    schema.validate(&ast).unwrap();
    let payload_schema = jsonschema::draft202012::new(
        &serde_json::from_str(include_str!(
            "../../../crates/families/structural/src/uml/class-v2.schema.json"
        ))
        .unwrap(),
    )
    .unwrap();

    assert_eq!(direct.len(), expected["blocks"].as_array().unwrap().len());
    for (index, block) in direct.iter().enumerate() {
        let expected = &expected["blocks"][index]["facts"]["model"];
        block.validate_strict().unwrap();
        let model = &model["blocks"][index];
        let ast = &ast["blocks"][index];
        assert_eq!(model["family"], class::Class::KEY);
        assert_eq!(ast["family"], class::Class::KEY);
        assert_eq!(ast["data"]["diagram_kind"], "class");
        assert_eq!(model["completeness"], "complete");
        assert_eq!(ast["completeness"], "complete");
        assert_eq!(model["diagnostics"], ast["diagnostics"]);
        assert_eq!(model["projection"]["status"], "available");
        let payload = &model["data"]["payload"];
        payload_schema.validate(payload).unwrap();
        let typed = block.model::<class::Class>().unwrap();
        let graph = typed.graph();
        let elements = payload["elements"].as_array().unwrap();
        assert_eq!(graph.elements().len(), elements.len());
        let classifiers: Vec<_> = graph
            .elements()
            .iter()
            .zip(elements)
            .map(|(item, portable)| {
                let kind = item.kind.as_str();
                let authored = source.slice(&item.origin.authored).unwrap();
                assert_eq!(portable["kind"], kind);
                assert_eq!(portable["name"], item.name);
                assert_eq!(slice(&source, &portable["origin"]["authored"]), authored);
                json!({"kind": kind, "name": item.name, "source": authored})
            })
            .collect();
        assert_eq!(json!(classifiers), expected["classifiers"]);
        if index == 0 {
            let [inheritance] = graph.relations() else {
                panic!("expected one inheritance")
            };
            assert_eq!(inheritance.kind, class::RelationKind::Inheritance);
            assert_eq!(graph.element(inheritance.from).unwrap().name, "Concrete");
            assert_eq!(graph.element(inheritance.to).unwrap().name, "Contract");
        }

        let members = payload["members"].as_array().unwrap();
        assert_eq!(typed.members().len(), members.len());
        let nodes = ast["data"]["nodes"].as_array().unwrap();
        let facts: Vec<_> = typed.members().iter().zip(members).map(|(member, portable)| {
            let owner = graph.element(member.owner).unwrap();
            assert_eq!(elements[portable["owner"].as_u64().unwrap() as usize]["name"], owner.name);
            let authored = source.slice(&member.origin.authored).unwrap();
            let node = nodes.iter().find(|node| node["text"] == authored).unwrap();
            let command = &node["syntax"]["command"];
            let kind = member.kind.as_str();
            let visibility = member.visibility.map(|value| match value {
                class::Visibility::Private => "private",
                class::Visibility::Protected => "protected",
                class::Visibility::Package => "package",
                class::Visibility::Public => "public",
            });
            assert_eq!(portable["name"], member.name);
            let name_key = if member.kind == class::MemberKind::TextRow { "text" } else { "name" };
            assert_eq!(command[name_key], member.name);
            for projection in [portable, command] {
                assert_eq!(projection["kind"], kind);
                assert_eq!(projection["type_name"], json!(member.type_name));
                assert_eq!(projection["visibility"], json!(visibility));
            }
            assert_eq!(slice(&source, &portable["origin"]["authored"]), authored);
            assert_eq!(node["origin"], portable["origin"]);
            assert_eq!(command["parameters"], portable["parameters"]);
            let parameters = portable["parameters"].as_array().map(Vec::as_slice).unwrap_or_default();
            assert_eq!(parameters.len(), member.parameters.len());
            let parameters: Vec<_> = member.parameters.iter().zip(parameters).map(|(parameter, value)| {
                let authored = source.slice(&parameter.origin.authored).unwrap();
                assert_eq!(value["name"], parameter.name);
                assert_eq!(value["type_name"], parameter.type_name);
                assert_eq!(slice(&source, &value["origin"]["authored"]), authored);
                json!({"name": parameter.name, "type_name": parameter.type_name, "source": authored})
            }).collect();
            json!({
                "owner": owner.name, "kind": kind, "name": member.name,
                "type_name": member.type_name, "visibility": visibility,
                "parameters": parameters, "source": authored
            })
        }).collect();
        assert_eq!(json!(facts), expected["members"]);
        let diagnostics: Vec<_> = block.diagnostics().iter().map(|diagnostic| {
            assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
            json!({"kind": "unsupported", "source": source.slice(diagnostic.source.as_ref().unwrap()).unwrap()})
        }).collect();
        assert_eq!(json!(diagnostics), expected["diagnostics"]);
        let projected: Vec<_> = model["diagnostics"].as_array().unwrap().iter().map(|diagnostic| {
            json!({"kind": diagnostic["kind"], "source": slice(&source, &diagnostic["source"])})
        }).collect();
        assert_eq!(json!(projected), expected["diagnostics"]);
    }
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
            json!({"status": "available", "schema_id": if kind == "class" { "urn:diagrs-structural:class:2" } else { "urn:diagrs-structural:uml:1" }})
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
        [("resolution", "Child --> Missing")]
    );
    let (typed, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    assert!(typed[0].validate_strict().is_err());
    let classes = typed[0].model::<class::Class>().unwrap();
    let graph = classes.graph();
    assert_eq!(graph.elements().len(), 3);
    let options = &graph.elements()[1];
    assert_eq!(options.name, "Options");
    assert_eq!(options.kind, class::ClassifierKind::Enum);
    assert_eq!(
        classes
            .enum_literals_of(options.id)
            .map(|literal| literal.name.as_str())
            .collect::<Vec<_>>(),
        ["One", "Two"]
    );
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
        "@startuml\n!include classes.iuml\n$add(\"String\")\n@enduml\n",
    );
    let definitions = SourceFile::new(
        "classes.iuml",
        "!procedure $add($ty)\nclass Café {\nread(key : String)\nwrite(value : $ty)\n}\n!endprocedure",
    );
    let authored = definitions.clone();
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
    assert_eq!(node["text"], "class Café {");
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
    assert_eq!(slice(&source, &origin["location"]), "$add(\"String\")");
    assert_eq!(origin["invocations"][0]["site"], origin["location"]);
    assert_eq!(
        origin["invocations"][0]["definition"]["source_id"],
        "classes.iuml"
    );
    let members = block["data"]["payload"]["members"].as_array().unwrap();
    assert_eq!(members.len(), 2);
    for (index, (member, expected)) in members
        .iter()
        .zip(["key : String", "write(value : $ty)"])
        .enumerate()
    {
        let parameter = &member["parameters"][0]["origin"];
        assert_eq!(slice(&authored, &parameter["authored"]), expected);
        for key in ["location", "includes"] {
            assert_eq!(parameter[key], origin[key]);
        }
        assert_eq!(parameter["invocations"], member["origin"]["invocations"]);
        assert_eq!(
            parameter,
            &ast["blocks"][0]["data"]["nodes"][index + 1]["syntax"]["command"]["parameters"][0]
                ["origin"]
        );
    }
}

#[test]
fn enum_body_keywords_and_invalid_aliases_keep_class_family() {
    let source = SourceFile::new(
        "classes.puml",
        "@startuml\nenum Phase {\nstart\nstop\n}\nclass Base\nclass Broken as [alias]\nclass Bare as Alias\nclass Child\nChild --|> Base\n@enduml\n",
    );
    let app = application(plantuml::PlantUml::default());
    let (blocks, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    let block = &blocks[0];
    assert!(block.validate_strict().is_err());
    let model = block.model::<class::Class>().unwrap();
    let graph = model.graph();
    assert_eq!(
        graph
            .elements()
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
        ["Phase", "Base", "Child"]
    );
    assert_eq!(
        model
            .enum_literals_of(graph.elements()[0].id)
            .map(|literal| literal.name.as_str())
            .collect::<Vec<_>>(),
        ["start", "stop"]
    );
    assert_eq!(graph.relations()[0].kind, class::RelationKind::Inheritance);
    let diagnostics: Vec<_> = block
        .diagnostics()
        .iter()
        .map(|diagnostic| source.slice(diagnostic.source.as_ref().unwrap()).unwrap())
        .collect();
    assert_eq!(
        diagnostics,
        ["class Broken as [alias]", "class Bare as Alias"]
    );
}

#[test]
fn class_and_er_preserve_typed_facts_and_authored_ranges_across_dispatch() {
    use class::{Cardinality::*, MemberKind};
    use diagrs::{sequence, Frontend};

    let source = SourceFile::new(
        "class-er.puml",
        include_str!("../../plantuml-baseline/cases/class-er/input.puml"),
    );
    let app = application(plantuml::PlantUml::default());
    let blocks = plantuml::PlantUml::default().analyze(&source).unwrap();
    let portable = inspect(&app, &source, InspectionView::Model);
    let syntax = inspect(&app, &source, InspectionView::Ast);
    assert_eq!(blocks.len(), 7);
    for block in &blocks {
        block.validate_strict().unwrap();
    }
    let schema = jsonschema::draft202012::new(
        &serde_json::from_str(include_str!(
            "../../../crates/families/structural/src/uml/class-v2.schema.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let class = blocks[0].model::<class::Class>().unwrap();
    let entity = blocks[1].model::<class::Class>().unwrap();
    for index in [0, 1, 4, 5, 6] {
        let facts = &portable["blocks"][index]["data"]["payload"];
        schema.validate(facts).unwrap();
        let typed = blocks[index].model::<class::Class>().unwrap();
        let nodes = syntax["blocks"][index]["data"]["nodes"].as_array().unwrap();
        for (key, origins) in [
            (
                "elements",
                typed
                    .graph()
                    .elements()
                    .iter()
                    .map(|x| &x.origin)
                    .collect::<Vec<_>>(),
            ),
            (
                "members",
                typed.members().iter().map(|x| &x.origin).collect(),
            ),
            (
                "relations",
                typed
                    .graph()
                    .relations()
                    .iter()
                    .map(|x| &x.origin)
                    .collect(),
            ),
        ] {
            let facts = facts[key].as_array().unwrap();
            assert_eq!(facts.len(), origins.len());
            for (fact, origin) in facts.iter().zip(origins) {
                let authored = source.slice(&origin.authored).unwrap();
                assert_eq!(slice(&source, &fact["origin"]["authored"]), authored);
                assert!(nodes.iter().any(|node| node["origin"] == fact["origin"]));
            }
        }
    }
    let classifiers = class.graph().elements();
    let crate_id = classifiers[0].id;
    let spot = class.spot(crate_id).unwrap();
    assert_eq!((spot.letter, spot.color), ('Q', [88, 191, 162]));
    assert_eq!(class.stereotypes(crate_id), ["dispatch"]);
    let [identifiers, lookup, merge, list, limit, refresh] = class.members() else {
        panic!("expected all six Class members");
    };
    assert_eq!(identifiers.type_name.as_deref(), Some("UUID[]"));
    assert_eq!(
        lookup.type_name.as_deref(),
        Some("Map<String, List<UUID[]>>")
    );
    assert_eq!(list.type_name.as_deref(), Some("List<String>"));
    assert!(limit.details.is_static);
    assert!(refresh.details.is_abstract);
    assert_eq!(merge.type_name.as_deref(), Some("Set<UUID[]>"));
    for (param, (name, ty, authored)) in merge.parameters.iter().zip([
        (
            "values",
            "Map<String, List<UUID[]>>",
            "values : Map<String, List<UUID[]>>",
        ),
        ("fallback", "UUID[]", "UUID[] fallback"),
    ]) {
        assert_eq!((param.name.as_str(), param.type_name.as_str()), (name, ty));
        assert_eq!(source.slice(&param.origin.authored), Some(authored));
    }
    assert_eq!(merge.parameters.len(), 2);

    let [holds, contains] = class.graph().relations() else {
        panic!("expected two compositions")
    };
    for (link, whole, part, part_count) in [(holds, 0, 1, "0..*"), (contains, 2, 1, "many")] {
        assert_eq!(link.kind, class::RelationKind::Composition);
        assert_eq!(
            (link.from, link.to),
            (classifiers[whole].id, classifiers[part].id)
        );
        let details = class.relation_details(link.id).unwrap();
        assert_eq!(details.from.multiplicity.as_deref(), Some("1"));
        assert_eq!(details.to.multiplicity.as_deref(), Some(part_count));
    }

    assert!(entity
        .graph()
        .elements()
        .iter()
        .all(|node| node.kind == class::ClassifierKind::Entity));
    let members = entity.members();
    assert_eq!(
        members.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
        ["code", "", "started", "size", "run_code", "status"]
    );
    assert_eq!(members[1].kind, MemberKind::Separator);
    assert_eq!(members[3].type_name.as_deref(), Some("decimal(10,2)"));
    assert!(members[0].details.required && members[4].details.required);
    assert!(!members[2].details.required);
    assert_eq!(members[0].details.stereotypes, ["PK"]);
    assert_eq!(members[4].details.stereotypes, ["FK"]);
    for (relation, (from, to, start, end)) in entity.graph().relations().iter().zip([
        (0, 1, ExactlyOne, ZeroOrMany),
        (1, 0, OneOrMany, ZeroOrOne),
        (0, 2, ZeroOrOne, ExactlyOne),
        (1, 2, ZeroOrMany, OneOrMany),
        (0, 1, Many, Many),
    ]) {
        assert_eq!(relation.kind, class::RelationKind::EntityRelationship);
        assert_eq!((relation.from.index(), relation.to.index()), (from, to));
        let details = entity.relation_details(relation.id).unwrap();
        assert_eq!(
            (details.from.cardinality, details.to.cardinality),
            (Some(start), Some(end))
        );
        let projected = &portable["blocks"][1]["data"]["payload"]["relations"][relation.id.index()];
        assert_eq!(projected["from_end"]["cardinality"], start.as_str());
        assert_eq!(projected["to_end"]["cardinality"], end.as_str());
    }
    assert_eq!(entity.graph().relations().len(), 5);
    for (index, label) in [(2, "send sample"), (3, "send pulse")] {
        let block = blocks[index].model::<sequence::Sequence>().unwrap();
        let (_, participant) = block.participants().next().unwrap();
        assert_eq!(participant.kind, sequence::ParticipantKind::Entity);
        let (_, message, _) = block.messages_in(sequence::Model::ROOT).next().unwrap();
        assert_eq!(message.arrow_details.target_circle, index == 2);
        let facts = &portable["blocks"][index]["data"];
        assert_eq!(facts["events"][0]["fact"]["label"], label);
    }
}

#[test]
fn structural_input_gaps_preserve_typed_facts_scopes_and_utf8_origins() {
    let source = SourceFile::new("structural-input-gaps.puml", STRUCTURAL_GAPS);
    let app = application(plantuml::PlantUml::default());
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 5);
    for block in &blocks {
        block.validate_strict().unwrap();
    }
    let syntax = inspect(&app, &source, InspectionView::Ast);
    let portable = inspect(&app, &source, InspectionView::Model);

    use class::{MemberKind, RelationKind};
    let class = blocks[0].model::<class::Class>().unwrap();
    let [first, second] = class.packages() else {
        panic!("expected two scoped packages")
    };
    assert_eq!(first.name, "observatory-core");
    assert_eq!(second.alias.as_deref(), Some("field-kit"));
    let [interface, base, inner, sibling, other] = class.graph().elements() else {
        panic!("expected two separately scoped Spectrograph declarations");
    };
    assert_eq!(inner.name, sibling.name);
    assert_eq!(class.package_of(inner.id), Some(first.id));
    assert_eq!(class.package_of(sibling.id), Some(second.id));
    assert_eq!(
        class
            .graph()
            .relations()
            .iter()
            .map(|edge| (edge.kind, edge.from, edge.to))
            .collect::<Vec<_>>(),
        [
            (RelationKind::Inheritance, inner.id, base.id),
            (RelationKind::Realization, inner.id, interface.id),
            (RelationKind::Association, sibling.id, other.id),
            (RelationKind::DirectedAssociation, inner.id, other.id),
        ]
    );
    let payload = &portable["blocks"][0]["data"]["payload"];
    let caption = &class.members()[1];
    let row = &class.members()[3];
    assert_eq!(
        (caption.kind, caption.name.as_str()),
        (MemberKind::Separator, "Réglages")
    );
    assert_eq!(
        (row.kind, row.name.as_str()),
        (MemberKind::TextRow, "+ stores calibrated frames")
    );
    for (member, expected) in [
        (caption, "-- Réglages --"),
        (row, "+ stores calibrated frames"),
    ] {
        assert_eq!(source.slice(&member.origin.authored), Some(expected));
        let fact = &payload["members"][member.id.index()];
        assert_eq!(slice(&source, &fact["origin"]["authored"]), expected);
        let ast = syntax["blocks"][0]["data"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|node| node["text"] == expected)
            .unwrap();
        assert_eq!(ast["origin"], fact["origin"]);
    }
    assert_eq!(payload["members"][1]["section_rule"], "solid");
    assert_eq!(payload["members"][2]["kind"], "operation");
    assert_eq!(
        slice(&source, &payload["relations"][1]["origin"]["authored"]),
        "Optics"
    );

    let objects = blocks[1].model::<object::Object>().unwrap();
    let [outer, part, nested, whole] = objects.graph().elements() else {
        panic!("expected containers and two instances");
    };
    assert_eq!(part.parent, Some(outer.id));
    assert_eq!(whole.parent, Some(nested.id));
    assert_eq!(nested.parent, Some(outer.id));
    let edge = &objects.graph().relations()[0];
    assert_eq!(
        (edge.kind, edge.from, edge.to),
        (object::RelationKind::Composition, whole.id, part.id)
    );
    assert_eq!(
        objects
            .multiplicities(edge.id)
            .unwrap()
            .each_ref()
            .map(Option::as_deref),
        [Some("1"), Some("loose parts")]
    );
    let facts = &portable["blocks"][1]["data"]["payload"];
    let object_schema = jsonschema::draft202012::new(
        &serde_json::from_str(include_str!(
            "../../../crates/families/structural/src/uml/structural-uml-v1.schema.json"
        ))
        .unwrap(),
    )
    .unwrap();
    object_schema.validate(facts).unwrap();
    assert_eq!(facts["relations"][0]["from_end"]["multiplicity"], "1");
    assert_eq!(
        facts["relations"][0]["to_end"]["multiplicity"],
        "loose parts"
    );
    let field = &facts["fields"][0];
    assert_eq!(field["value"], "calibration on Monday");
    assert_eq!(field["text"], "phase : calibration on Monday");
    assert_eq!(slice(&source, &field["origin"]["authored"]), field["text"]);

    let mixed = blocks[2].model::<class::Class>().unwrap();
    let [component, classifier] = mixed.graph().elements() else {
        panic!("expected both element kinds");
    };
    assert_eq!(component.kind, class::ClassifierKind::Component);
    assert_eq!(classifier.kind, class::ClassifierKind::Class);
    let link = &mixed.graph().relations()[0];
    assert_eq!((link.from, link.to), (component.id, classifier.id));
    assert_eq!(mixed.members()[0].owner, classifier.id);
    let components = blocks[3].model::<diagrs::structural::Structural>().unwrap();
    let [forward, back] = components.relations() else {
        panic!("expected both authored relationships");
    };
    assert_eq!((back.from, back.to), (forward.to, forward.from));
    assert_eq!(forward.direction, Some(diagrs::Direction::Right));
    assert_eq!(back.direction, Some(diagrs::Direction::Right));
    let description = syntax["blocks"][3]["data"]["nodes"].as_array().unwrap();
    for (index, direction, heads) in [(2, "right", "right"), (3, "left", "left")] {
        let arrow = &description[index]["syntax"];
        assert_eq!(arrow["direction"], direction);
        assert_eq!(arrow["heads"], heads);
        assert_eq!(arrow["left"]["name"], "Input");
        assert_eq!(arrow["right"]["name"], "Output");
    }

    let entity = blocks[4].model::<class::Class>().unwrap();
    let [number, divider, wavelength, caption, pressure] = entity.members() else {
        panic!("expected entity section boundaries between typed fields");
    };
    assert!(number.details.required);
    assert_eq!(
        divider.details.section_rule,
        Some(class::SectionRule::Solid)
    );
    assert_eq!(
        caption.details.section_rule,
        Some(class::SectionRule::Dotted)
    );
    assert_eq!(caption.name, "Conditions");
    assert_eq!(wavelength.type_name.as_deref(), Some("Float"));
    assert_eq!(pressure.type_name.as_deref(), Some("Pascal"));
}

#[test]
fn inline_inheritance_introduces_local_targets_before_reference_resolution() {
    let source = SourceFile::new(
        "archive.puml",
        "@startuml
package Repository {
  class Record
  package Archive {
    class Reader {
      +unsigned long capacity
      +unsigned long measure(unsigned long span)
    }
    Reader --> Record
    Reader --> Entry
    class Index extends Record, Entry
    class Scan extends Repository.Record
    class Scanner implements Decoder
    interface Transport extends Decoder, Channel
  }
}
@enduml",
    );
    let app = application(plantuml::PlantUml::default());
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let model = blocks[0].model::<class::Class>().unwrap();
    let graph = model.graph();
    let [repository, archive] = model.packages() else {
        panic!("expected both authored package scopes");
    };
    let by_name = |name, package| {
        graph
            .elements()
            .iter()
            .find(|element| element.name == name && model.package_of(element.id) == Some(package))
            .unwrap()
            .id
    };
    let [existing_association, forward_association, inherited_local, inherited_entry, inherited_absolute, realization, extends_decoder, extends_channel] =
        graph.relations()
    else {
        panic!("expected every relation in authored order");
    };
    let local = by_name("Record", archive.id);
    let absolute = by_name("Record", repository.id);
    assert_ne!(local, absolute);
    assert_eq!(existing_association.to, absolute);
    assert_eq!(forward_association.to, by_name("Entry", archive.id));
    assert_eq!(inherited_local.to, local);
    assert_eq!(inherited_entry.to, forward_association.to);
    assert_eq!(inherited_absolute.to, absolute);
    let decoder = by_name("Decoder", archive.id);
    assert_eq!(realization.to, decoder);
    assert_eq!(
        graph.element(decoder).unwrap().kind,
        class::ClassifierKind::Interface
    );
    assert_eq!(extends_decoder.to, decoder);
    assert_eq!(extends_channel.to, by_name("Channel", archive.id));

    let [capacity, measure] = model.members() else {
        panic!("expected typed compound specifiers");
    };
    assert_eq!(capacity.type_name.as_deref(), Some("unsigned long"));
    assert_eq!(measure.type_name.as_deref(), Some("unsigned long"));
    assert_eq!(measure.parameters[0].type_name, "unsigned long");
    assert_eq!(
        source.slice(&measure.parameters[0].origin.authored),
        Some("unsigned long span")
    );
}

#[test]
fn residual_class_object_syntax_preserves_facts_and_recovers_siblings() {
    use class::{ClassifierKind, MemberKind, Visibility};
    use object::RelationKind;

    let source = SourceFile::new(
        "class-object-residual.puml",
        include_str!("../../plantuml-baseline/cases/class-object-residual/input.puml"),
    );
    let app = application(plantuml::PlantUml::default());
    let (blocks, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    let syntax = inspect(&app, &source, InspectionView::Ast);
    let portable = inspect(&app, &source, InspectionView::Model);
    assert_eq!(blocks.len(), 13);
    for (index, block) in blocks.iter().enumerate() {
        assert_eq!(
            block.validate_strict().is_ok(),
            matches!(index, 0..=5 | 7 | 10),
            "block {} diagnostics: {:?}",
            index + 1,
            block.diagnostics()
        );
    }

    for view in [&syntax, &portable] {
        assert!(view["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|block| { block["projection"]["status"] == "available" }));
    }

    let class = blocks[0].model::<class::Class>().unwrap();
    let [empty, kestrel, mooring] = class.graph().elements() else {
        panic!("expected an empty Class, an abstract Class and an Entity");
    };
    assert_eq!(class.members_of(empty.id).count(), 0);
    assert_eq!(kestrel.kind, ClassifierKind::AbstractClass);
    assert_eq!(mooring.kind, ClassifierKind::Entity);
    let expected_rows = [
        (MemberKind::Attribute, "altitude", "+ altitude: Meter"),
        (MemberKind::Separator, "Réglages", "-- Réglages --"),
        (
            MemberKind::TextRow,
            "<i>historic: Flag",
            "<i>historic: Flag",
        ),
        (MemberKind::TextRow, "launch(Code)", "launch(Code)"),
        (MemberKind::Operation, "dock", "+ dock(place: Dock): Bool"),
        (MemberKind::Attribute, "number", "* number: Int"),
        (MemberKind::TextRow, "raw fields", "raw fields"),
        (MemberKind::TextRow, "****", "****"),
        (MemberKind::TextRow, "caption:", "caption:"),
        (MemberKind::Operation, "dock", "+ dock(): Bool"),
        (MemberKind::Attribute, "replicas", "+ replicas: Int[*]"),
    ];
    assert_eq!(class.members().len(), expected_rows.len());
    let facts = &portable["blocks"][0]["data"]["payload"];
    let nodes = syntax["blocks"][0]["data"]["nodes"].as_array().unwrap();
    for (member, (kind, name, authored)) in class.members().iter().zip(expected_rows) {
        assert_eq!((member.kind, member.name.as_str()), (kind, name));
        assert_eq!(source.slice(&member.origin.authored), Some(authored));
        let fact = &facts["members"][member.id.index()];
        let ast = nodes.iter().find(|node| node["text"] == authored).unwrap();
        assert_eq!(fact["origin"], ast["origin"]);
    }
    let parameter = &class.members()[4].parameters[0];
    assert_eq!(parameter.type_name, "Dock");
    assert_eq!(
        source.slice(&parameter.origin.authored),
        Some("place: Dock")
    );
    assert!(class.members()[5].details.required);
    assert_eq!(class.members()[10].visibility, Some(Visibility::Public));
    assert_eq!(class.members()[10].type_name.as_deref(), Some("Int[*]"));

    let database = blocks[1].model::<class::Class>().unwrap();
    let [container] = database.packages() else {
        panic!("expected the database enclosure to own a package scope");
    };
    assert_eq!(
        database.package_of(database.graph().elements()[0].id),
        Some(container.id)
    );
    assert_eq!(
        source.slice(&container.origin.authored),
        Some("database \"Harbor store\" as Quay #Gold{")
    );
    assert_eq!(container.alias.as_deref(), Some("Quay"));
    let scoped = blocks[3].model::<class::Class>().unwrap();
    let [_, ridge, fjord] = scoped.graph().elements() else {
        panic!("expected one implicit Class");
    };
    assert_eq!(scoped.package_of(fjord.id), Some(scoped.packages()[1].id));
    let edge = &scoped.graph().relations()[1];
    assert_eq!((edge.from, edge.to), (ridge.id, fjord.id));

    let objects = blocks[5].model::<object::Object>().unwrap();
    let [north, dock, south, sea] = objects.graph().elements() else {
        panic!("expected two scoped Object instances");
    };
    assert_eq!(dock.parent, Some(north.id));
    assert_eq!(sea.parent, Some(south.id));
    assert_eq!(dock.alias, sea.alias);
    let [berths, convoy, back, status, manifest] = objects.graph().relations() else {
        panic!("expected four links");
    };
    assert_eq!(berths.kind, RelationKind::Aggregation);
    assert_eq!(manifest.kind, RelationKind::DirectedComposition);
    assert_eq!(
        (convoy.kind, convoy.from, convoy.to),
        (RelationKind::DirectedAggregation, dock.id, sea.id)
    );
    assert_eq!(
        (back.kind, back.from, back.to),
        (RelationKind::DirectedAggregation, sea.id, dock.id)
    );
    assert_eq!(
        (status.kind, status.from, status.to),
        (RelationKind::DirectedLink, sea.id, dock.id)
    );
    for (edge, label, from, to) in [
        (
            convoy,
            "convoy",
            json!({"member": "état", "multiplicity": "harbor"}),
            json!({"member": "code", "multiplicity": "sea"}),
        ),
        (
            back,
            "return",
            json!({"member": "code", "multiplicity": "stern"}),
            json!({"member": "état", "multiplicity": "bow"}),
        ),
        (
            status,
            "status",
            json!({"member": "absent"}),
            json!({"member": "état"}),
        ),
    ] {
        let fact = &portable["blocks"][5]["data"]["payload"]["relations"][edge.id.index()];
        assert_eq!(fact["from_end"], from);
        assert_eq!(fact["to_end"], to);
        assert!(slice(&source, &fact["origin"]["authored"]).ends_with(label));
    }
    let schema = jsonschema::draft202012::new(
        &serde_json::from_str(include_str!(
            "../../../crates/families/structural/src/uml/structural-uml-v1.schema.json"
        ))
        .unwrap(),
    )
    .unwrap();
    schema
        .validate(&portable["blocks"][5]["data"]["payload"])
        .unwrap();

    let diagnostic = &blocks[6].diagnostics()[0];
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("Dock:: -left-> Boat::code")
    );
    assert!(blocks[7].model::<object::Object>().is_some());
}

#[test]
fn sequence_circle_arrows_do_not_supply_class_family_evidence() {
    let source = SourceFile::new(
        "circle-arrows.puml",
        "@startuml\nparticipant Buoy\nparticipant Harbor\nBuoy o-> Harbor\n@enduml\n\
         @startuml\nBuoy <-o Harbor\n@enduml\n",
    );
    let app = application(plantuml::PlantUml::default());
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 2);
    for block in &blocks {
        block.validate_strict().unwrap();
        assert!(block.model::<diagrs::sequence::Sequence>().is_some());
    }
}

#[test]
fn object_member_qualifiers_require_adjacency_and_keep_colon_labels() {
    let source = SourceFile::new(
        "object-colons.puml",
        "@startuml\nobject Buoy\nobject Harbor\n\
         Buoy -> Harbor ::case\nBuoy -> Harbor :: case\nBuoy -> Harbor::\nBuoy -> Harbor:: code\n\
         Buoy -> Harbor::flag about things\n\
         Buoy::position -> Harbor::code\nBuoy ::code -> Harbor\n@enduml\n",
    );
    let app = application(plantuml::PlantUml::default());
    let (blocks, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    let model = blocks[0].model::<object::Object>().unwrap();
    let [first, second, empty, spaced, attached, qualified] = model.graph().relations() else {
        panic!("expected five labeled links and one qualified link");
    };
    for (edge, label) in [
        (first, ":case"),
        (second, ": case"),
        (empty, ":"),
        (spaced, ": code"),
        (attached, ":flag about things"),
    ] {
        assert_eq!(edge.label.as_deref(), Some(label));
        assert!(model.endpoint_members(edge.id).is_none());
    }
    assert_eq!(
        model
            .endpoint_members(qualified.id)
            .unwrap()
            .each_ref()
            .map(Option::as_deref),
        [Some("position"), Some("code")]
    );
    let [diagnostic] = blocks[0].diagnostics() else {
        panic!("expected one diagnostic for the detached left qualifier");
    };
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("Buoy ::code -> Harbor")
    );
}

#[test]
fn implicit_classifiers_use_the_current_scope_before_later_foreign_declarations() {
    let app = application(plantuml::PlantUml::default());
    for (body, expected_scope, count) in [
        (
            "package First {\nclass Anchor\nAnchor -- Beacon\n}\npackage Second {\nclass Beacon\n}",
            Some("First"),
            2,
        ),
        (
            "class Anchor\nAnchor -down-> Beacon\npackage Second {\nclass Beacon\n}",
            None,
            2,
        ),
        (
            "package First {\nclass Anchor\nAnchor -- Beacon\nclass Beacon\n}",
            Some("First"),
            1,
        ),
        (
            "package Earlier {\nclass Beacon\n}\npackage Current {\nclass Anchor\nAnchor -- Beacon\nclass Beacon\n}",
            Some("Earlier"),
            2,
        ),
    ] {
        let source = SourceFile::new(
            "implicit-scope.puml",
            format!("@startuml\n{body}\n@enduml\n"),
        );
        let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
        blocks[0].validate_strict().unwrap();
        let model = blocks[0].model::<class::Class>().unwrap();
        let graph = model.graph();
        let target = graph.element(graph.relations()[0].to).unwrap();
        assert_eq!(target.name, "Beacon");
        assert_eq!(
            model
                .package_of(target.id)
                .and_then(|id| model.package(id))
                .map(|package| package.name.as_str()),
            expected_scope
        );
        assert_eq!(
            graph
                .elements()
                .iter()
                .filter(|element| element.name == "Beacon")
                .count(),
            count
        );
    }

    let source = SourceFile::new(
        "package-relation.puml",
        "@startuml\nclass Anchor\nAnchor -down-> Beacon\npackage Beacon {\nclass Contained\n}\n@enduml\n",
    );
    let (blocks, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    let model = blocks[0].model::<class::Class>().unwrap();
    assert_eq!(model.packages()[0].name, "Beacon");
    assert_eq!(model.graph().elements().len(), 2);
    assert!(model.graph().relations().is_empty());
    let [diagnostic] = blocks[0].diagnostics() else {
        panic!("expected an unsupported package endpoint");
    };
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("Anchor -down-> Beacon")
    );
}

#[test]
fn class_dispatch_tracks_mixed_syntax_and_carries_authored_ranges() {
    use class::{ClassifierKind, EnclosureKind, Endpoint, MemberKind, RelationKind};
    let source = SourceFile::new(
        "class-dispatch.puml",
        include_str!("../../plantuml-baseline/cases/class-dispatch/input.puml"),
    );
    let app = application(plantuml::PlantUml::default());
    let (blocks, _) = app.analyze_recovering(plantuml::NOTATION, &source).unwrap();
    let ast = inspect(&app, &source, InspectionView::Ast);
    let portable = inspect(&app, &source, InspectionView::Model);

    let expected = [
        class::Class::KEY,
        class::Class::KEY,
        class::Class::KEY,
        class::Class::KEY,
        class::Class::KEY,
        class::Class::KEY,
        class::Class::KEY,
        class::Class::KEY,
        diagrs::sequence::Sequence::KEY,
        diagrs::state::StateMachine::KEY,
        deployment::Deployment::KEY,
        class::Class::KEY,
        class::Class::KEY,
        class::Class::KEY,
        diagrs::sequence::Sequence::KEY,
        class::Class::KEY,
    ];
    assert_eq!(blocks.len(), expected.len());
    let class_schema = jsonschema::draft202012::new(
        &serde_json::from_str(include_str!(
            "../../../crates/families/structural/src/uml/class-v2.schema.json"
        ))
        .unwrap(),
    )
    .unwrap();
    for (index, (block, family)) in blocks.iter().zip(expected).enumerate() {
        assert_eq!(ast["blocks"][index]["family"], family);
        assert_eq!(portable["blocks"][index]["family"], family);
        assert_eq!(
            block.validate_strict().is_ok(),
            !matches!(index, 11..=13),
            "block {} diagnostics: {:?}",
            index + 1,
            block.diagnostics()
        );
        if family == class::Class::KEY {
            class_schema
                .validate(&portable["blocks"][index]["data"]["payload"])
                .unwrap();
        }
    }

    let node = blocks[0].model::<class::Class>().unwrap();
    let vault = &node.packages()[0];
    assert_eq!(vault.enclosure, Some(EnclosureKind::Node));
    assert_eq!(vault.alias.as_deref(), Some("Vault"));
    assert_eq!(
        source.slice(&vault.origin.authored),
        Some("node \"Seed vault\" as Vault {")
    );
    let inventory = &node.graph().elements()[0];
    assert_eq!(inventory.kind, ClassifierKind::Entity);
    assert_eq!(node.package_of(inventory.id), Some(vault.id));
    assert_eq!(node.members()[0].kind, MemberKind::Attribute);
    assert!(node.members()[0].details.required);
    assert_eq!(
        node.graph().relations()[0].kind,
        RelationKind::EntityRelationship
    );

    for index in [1, 4] {
        let model = blocks[index].model::<class::Class>().unwrap();
        assert!(model.graph().elements().is_empty());
        assert!(model.graph().relations().is_empty());
    }
    let map = blocks[2].model::<class::Class>().unwrap();
    let [palette, brush, handle] = map.graph().elements() else {
        panic!("expected two maps and a class")
    };
    assert_eq!(palette.kind, ClassifierKind::Map);
    assert_eq!(palette.alias.as_deref(), Some("Palette"));
    let entry = &map.members()[1];
    assert_eq!(
        (entry.owner, entry.kind, entry.name.as_str()),
        (palette.id, MemberKind::MapEntry, "teinté")
    );
    assert_eq!(entry.details.value.as_deref(), Some("Deep blue"));
    assert_eq!(
        source.slice(&entry.origin.authored),
        Some("teinté => Deep blue")
    );
    let relation = &map.graph().relations()[0];
    assert_eq!((relation.from, relation.to), (palette.id, brush.id));
    assert_eq!(
        source.slice(&relation.origin.authored),
        Some("Palette::teinté -down-> Brush::size : chooses")
    );
    let fact = &portable["blocks"][2]["data"]["payload"]["relations"][0];
    assert_eq!(fact["from_end"], json!({"member": "teinté"}));
    assert_eq!(fact["to_end"], json!({"member": "size"}));
    let legacy = &map.graph().relations()[1];
    assert_eq!((legacy.from, legacy.to), (palette.id, handle.id));
    assert_eq!(legacy.label.as_deref(), Some(":caption"));
    assert!(map.relation_details(legacy.id).is_none());
    let reversed = blocks[3].model::<class::Class>().unwrap();
    let edge = &reversed.graph().relations()[0];
    assert_eq!((edge.from.index(), edge.to.index()), (1, 0));
    let ends = reversed.relation_details(edge.id).unwrap();
    assert_eq!(ends.from.member.as_deref(), Some("status"));
    assert_eq!(ends.to.member.as_deref(), Some("north"));

    let state = blocks[5].model::<class::Class>().unwrap();
    assert_eq!(state.graph().elements()[4].kind, ClassifierKind::State);
    assert_eq!(
        state.graph().relations()[0].kind,
        RelationKind::BidirectionalAssociation
    );

    let queues = blocks[6].model::<class::Class>().unwrap();
    let [inventory, queue] = queues.graph().elements() else {
        panic!("expected an Entity and a Queue")
    };
    assert_eq!(queue.kind, ClassifierKind::Queue);
    assert_eq!(queue.alias.as_deref(), Some("Q"));
    assert_eq!(queues.package_of(queue.id), Some(queues.packages()[0].id));
    assert_eq!(
        source.slice(&queue.origin.authored),
        Some("queue \"Crate buffer\" as Q #LightBlue")
    );
    assert_eq!(
        (
            queues.graph().relations()[0].from,
            queues.graph().relations()[0].to
        ),
        (inventory.id, queue.id)
    );
    let rectangles = blocks[7].model::<class::Class>().unwrap();
    assert_eq!(
        rectangles.graph().elements()[0].kind,
        ClassifierKind::Rectangle
    );
    let [bench, dispatch] = rectangles.packages() else {
        panic!("expected two enclosures")
    };
    assert_eq!(bench.enclosure, Some(EnclosureKind::Rectangle));
    assert_eq!(dispatch.enclosure, Some(EnclosureKind::Component));
    let link = &rectangles.enclosure_relations()[0];
    assert_eq!(
        (link.from, link.to),
        (Endpoint::Package(bench.id), Endpoint::Package(dispatch.id))
    );
    assert_eq!(
        source.slice(&link.origin.authored),
        Some("Bench --> Dispatch : passes to")
    );

    for (index, authored) in [
        (11, "queue \"Earlier buffer\" as Q"),
        (12, "rectangle \"Unpermitted cabinet\" as R"),
        (13, "missing its separator"),
    ] {
        let diagnostics = &portable["blocks"][index]["diagnostics"];
        assert_eq!(slice(&source, &diagnostics[0]["source"]), authored);
    }
    assert_eq!(
        portable["blocks"][14]["data"]["events"][0]["fact"]["label"],
        "hands off"
    );
    let scoped = blocks[15].model::<class::Class>().unwrap();
    let tray = scoped
        .graph()
        .elements()
        .iter()
        .find(|element| element.name == "Tray")
        .unwrap();
    assert_eq!(scoped.package_of(tray.id), None);
    let enclosure = &scoped.packages()[1];
    assert_eq!(enclosure.name, "Packing tray");
    assert_eq!(enclosure.alias.as_deref(), Some("Tray"));
    assert_eq!(enclosure.parent, Some(scoped.packages()[0].id));
    let [first, second] = scoped.graph().relations() else {
        panic!("expected both links to the implicit Tray")
    };
    assert_eq!((first.to, second.to), (tray.id, tray.id));

    let label_only = SourceFile::new(
        "class-colon-label.puml",
        "@startuml\nclass Bracket\nclass Handle\nBracket --> Handle::caption\n@enduml\n",
    );
    let syntax = inspect(&app, &label_only, InspectionView::Ast);
    let nodes = syntax["blocks"][0]["data"]["nodes"].as_array().unwrap();
    let relation = nodes
        .iter()
        .find(|node| node["text"] == "Bracket --> Handle::caption")
        .unwrap();
    assert_eq!(relation["syntax"]["command"]["label"], ":caption");
    assert!(relation["syntax"]["command"]["right_member"].is_null());
}

#[test]
fn object_attachments_and_entity_inheritance_preserve_portable_origins() {
    let source = SourceFile::new(
        "class-object-attachments.puml",
        include_str!("../../plantuml-baseline/cases/class-object-attachments/input.puml"),
    );
    let app = application(plantuml::PlantUml::default());
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let portable = inspect(&app, &source, InspectionView::Model);
    let syntax = inspect(&app, &source, InspectionView::Ast);
    assert_eq!(blocks.len(), 5);
    for (index, block) in blocks.iter().enumerate() {
        assert_eq!(
            block.validate_strict().is_ok(),
            index != 3,
            "{:?}",
            block.diagnostics()
        );
    }
    let entity = blocks[1].model::<class::Class>().unwrap();
    let [specific, general] = entity.graph().elements() else {
        panic!("two entities")
    };
    assert_eq!(specific.kind, class::ClassifierKind::Entity);
    assert_eq!(general.kind, class::ClassifierKind::Entity);
    let relation = &entity.graph().relations()[0];
    assert_eq!(
        (relation.kind, relation.from, relation.to),
        (class::RelationKind::Inheritance, specific.id, general.id)
    );
    let fact = &portable["blocks"][1]["data"]["payload"]["relations"][0];
    assert_eq!(fact["kind"], "inheritance");
    assert_eq!(
        slice(&source, &fact["origin"]["authored"]),
        "Regional -|> Item"
    );
    let diagnostic = &blocks[3].diagnostics()[0];
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("Display:: -left-> Limits::high")
    );
    let fact = &portable["blocks"][4]["data"]["payload"]["relations"][0];
    assert_eq!(fact["from_end"]["member"], "réglage");
    assert_eq!(fact["to_end"]["member"], "low");
    let authored = "Limits::low <-left- Display::réglage";
    assert_eq!(slice(&source, &fact["origin"]["authored"]), authored);
    let node = syntax["blocks"][4]["data"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["text"] == authored)
        .unwrap();
    assert_eq!(node["origin"], fact["origin"]);
    assert_eq!(node["syntax"]["command"]["left_member"], "low");
    assert_eq!(node["syntax"]["command"]["right_member"], "réglage");

    for declarations in [
        "entity A\nclass B\nA -|> B",
        "entity A\ninterface B\nA ..|> B",
        "enum A\nenum B\nA -|> B",
    ] {
        let control = SourceFile::new(
            "unsupported.puml",
            format!("@startuml\n{declarations}\n@enduml"),
        );
        let analyzed = app.analyze(plantuml::NOTATION, &control).unwrap();
        assert!(analyzed[0].validate_strict().is_err(), "{declarations}");
    }
}
