#[path = "../support/structural_uml_facts.rs"]
mod structural_uml_facts;
#[path = "../support/structural_uml_models.rs"]
mod structural_uml_models;

use diagrs::{
    inspection::{InspectionVersion, InspectionView, SCHEMA_V2},
    structural::uml::{class, deployment, object, use_case},
    Family, SourceFile,
};
use serde_json::{json, Value};
use structural_uml_models::{application, CLASS, DEPLOYMENT, NOTATION, OBJECT, USE_CASE};

fn source_slice<'a>(input: &'a SourceFile, span: &Value) -> &'a str {
    assert_eq!(span["source_id"], input.path().to_str().unwrap());
    let start = span["start"].as_u64().unwrap() as usize;
    let end = span["end"].as_u64().unwrap() as usize;
    &input.text()[start..end]
}

#[test]
fn semantic_comparison_preserves_direction_and_normalizes_undirected_endpoints() {
    let payload = |kind, from, to| {
        json!({
            "elements": [
                {"id": 0, "alias": "A", "kind": "class", "name": "First", "parent": null},
                {"id": 1, "alias": "B", "kind": "class", "name": "Second", "parent": null}
            ],
            "relations": [{"kind": kind, "from": from, "to": to, "label": "related"}]
        })
    };
    for kind in ["association", "link", "connection"] {
        assert_eq!(
            structural_uml_facts::facts(&payload(kind, 0, 1)),
            structural_uml_facts::facts(&payload(kind, 1, 0))
        );
    }
    for kind in [
        "directed_association",
        "directed_link",
        "directed_connection",
        "include",
        "extend",
        "inheritance",
        "realization",
    ] {
        assert_ne!(
            structural_uml_facts::facts(&payload(kind, 0, 1)),
            structural_uml_facts::facts(&payload(kind, 1, 0))
        );
    }
}

#[test]
fn portable_inspection_matches_independent_semantic_facts_and_authored_ranges() {
    let app = application();
    let expected: Value = serde_json::from_str(structural_uml_facts::EXPECTED).unwrap();
    let schema = jsonschema::draft202012::new(&serde_json::from_str(SCHEMA_V2).unwrap()).unwrap();
    let fixtures = [
        (
            "class.diagram",
            CLASS,
            class::Class::KEY,
            "class",
            &[0, 2, 3, 5, 6, 7, 1, 4][..],
        ),
        (
            "object.diagram",
            OBJECT,
            object::Object::KEY,
            "object",
            &[0, 3, 4, 1, 2][..],
        ),
        (
            "use-case.diagram",
            USE_CASE,
            use_case::UseCase::KEY,
            "use_case",
            &[0, 1, 2, 3, 4, 5, 6, 7][..],
        ),
        (
            "deployment.diagram",
            DEPLOYMENT,
            deployment::Deployment::KEY,
            "deployment",
            &[0, 1, 2, 3, 4, 5][..],
        ),
    ];
    for (name, text, key, kind, expected_lines) in fixtures {
        let source = SourceFile::new(name, text);
        let report = app
            .inspect_versioned(
                NOTATION,
                &source,
                InspectionView::Model,
                InspectionVersion::V2,
            )
            .unwrap();
        let json = serde_json::to_value(report).unwrap();
        schema.validate(&json).unwrap();
        let block = &json["blocks"][0];
        assert_eq!(block["family"], key);
        assert_eq!(
            block["projection"],
            json!({
                "status": "available", "schema_id": if kind == "class" { "urn:diagrs-structural:class:2" } else { "urn:diagrs-structural:uml:1" },
            })
        );
        let data = &block["data"];
        assert_eq!(data["kind"], "extension");
        let payload = &data["payload"];
        assert_eq!(payload["kind"], kind);
        assert_eq!(structural_uml_facts::facts(payload), expected[kind]);

        let lines: Vec<_> = text.lines().collect();
        let expected_commands: Vec<_> = expected_lines.iter().map(|&line| lines[line]).collect();
        let actual_commands: Vec<_> = ["elements", "relations", "members", "fields"]
            .iter()
            .filter_map(|&inventory| payload[inventory].as_array())
            .flatten()
            .map(|fact| {
                assert_eq!(fact["origin"]["authored"], fact["origin"]["location"]);
                assert_eq!(fact["origin"]["includes"], json!([]));
                assert_eq!(fact["origin"]["invocations"], json!([]));
                source_slice(&source, &fact["origin"]["authored"])
            })
            .collect();
        assert_eq!(actual_commands, expected_commands);

        if kind == "object" {
            assert_eq!(block["completeness"], "partial");
            assert_eq!(
                source_slice(&source, &block["diagnostics"][0]["source"]),
                "unresolved command"
            );
        } else {
            assert_eq!(block["completeness"], "complete");
            assert_eq!(block["diagnostics"], json!([]));
        }
    }
}

#[test]
fn typed_queries_resolve_owners_ancestors_and_relation_endpoints() {
    let app = application();

    let source = SourceFile::new("class.diagram", CLASS);
    let (blocks, _) = app.analyze_recovering(NOTATION, &source).unwrap();
    let model = blocks[0].model::<class::Class>().unwrap();
    let graph = model.graph();
    let inheritance = &graph.relations()[0];
    assert_eq!(inheritance.kind, class::RelationKind::Inheritance);
    assert_eq!(
        graph.element(inheritance.from).unwrap().alias.as_deref(),
        Some("SAVINGS")
    );
    let member = model.members_of(inheritance.to).next().unwrap();
    assert_eq!(
        model.member(member.id).unwrap().type_name.as_deref(),
        Some("Currency")
    );
    assert_eq!(
        source.slice(member.origin.location()),
        Some("attribute ACCOUNT currency: Currency")
    );

    let source = SourceFile::new("object.diagram", OBJECT);
    let (blocks, _) = app.analyze_recovering(NOTATION, &source).unwrap();
    assert!(blocks[0].validate_strict().is_err());
    let model = blocks[0].model::<object::Object>().unwrap();
    let link = &model.graph().relations()[0];
    let fields = model.fields_of(link.from).collect::<Vec<_>>();
    assert_eq!(
        fields
            .iter()
            .map(|field| field.value.as_str())
            .collect::<Vec<_>>(),
        ["19.50", ""]
    );
    assert_eq!(model.graph().element(link.to).unwrap().name, "Order #1");

    let source = SourceFile::new("use-case.diagram", USE_CASE);
    let (blocks, _) = app.analyze_recovering(NOTATION, &source).unwrap();
    let graph = blocks[0].model::<use_case::UseCase>().unwrap().graph();
    let include = &graph.relations()[1];
    let extend = &graph.relations()[2];
    assert_eq!(include.kind, use_case::RelationKind::Include);
    assert_eq!(extend.kind, use_case::RelationKind::Extend);
    assert_eq!(include.from, extend.to);
    let boundary = graph.ancestors(include.from).next().unwrap();
    assert_eq!(boundary.kind, use_case::ElementKind::Boundary);
    assert_eq!(
        source.slice(boundary.origin.location()),
        Some("boundary CHECKOUT \"Checkout system\"")
    );

    let source = SourceFile::new("deployment.diagram", DEPLOYMENT);
    let (blocks, _) = app.analyze_recovering(NOTATION, &source).unwrap();
    let graph = blocks[0].model::<deployment::Deployment>().unwrap().graph();
    let connection = graph.relation(graph.relations()[0].id).unwrap();
    assert_eq!(
        connection.kind,
        deployment::RelationKind::DirectedConnection
    );
    assert_eq!(
        graph
            .ancestors(connection.from)
            .map(|node| node.name.as_str())
            .collect::<Vec<_>>(),
        ["Worker node", "Cloud"]
    );
    assert_eq!(
        graph.ancestors(connection.to).next().unwrap().name,
        "Data center"
    );
    assert_eq!(
        source.slice(connection.origin.location()),
        Some("APP connects to DB \"TLS\"")
    );
}

#[test]
fn construction_rejects_invalid_ownership_and_endpoints_without_inserting() {
    use diagrs::Origin;

    let source = SourceFile::new("validation.diagram", "declaration");
    let origin = || Origin::direct(source.full_span());

    let mut classes = class::Model::default();
    let class =
        classes.add_classifier(class::ClassifierKind::Class, "Class".into(), None, origin());
    let interface = classes.add_classifier(
        class::ClassifierKind::Interface,
        "Interface".into(),
        None,
        origin(),
    );
    assert!(classes
        .add_relation(
            class::RelationKind::Inheritance,
            class,
            interface,
            None,
            origin()
        )
        .is_none());
    assert!(classes
        .add_relation(
            class::RelationKind::Realization,
            interface,
            class,
            None,
            origin()
        )
        .is_none());
    assert!(classes.graph().relations().is_empty());

    let mut objects = object::Model::default();
    let object = objects.add_object("Object".into(), None, origin());
    let mut empty = object::Model::default();
    assert!(!empty.add_field(object, "field".into(), "value".into(), origin()));
    assert!(empty
        .add_relation(object::RelationKind::Link, object, object, None, origin())
        .is_none());
    assert!(empty.fields().is_empty());
    assert!(empty.graph().relations().is_empty());

    let mut cases = use_case::Model::default();
    let actor = cases
        .add_element(
            use_case::ElementKind::Actor,
            "Actor".into(),
            None,
            None,
            origin(),
        )
        .unwrap();
    let case = cases
        .add_element(
            use_case::ElementKind::UseCase,
            "Case".into(),
            None,
            None,
            origin(),
        )
        .unwrap();
    assert!(cases
        .add_element(
            use_case::ElementKind::UseCase,
            "Invalid child".into(),
            None,
            Some(actor),
            origin()
        )
        .is_none());
    assert!(cases
        .add_relation(use_case::RelationKind::Include, actor, case, None, origin())
        .is_none());
    assert_eq!(cases.graph().elements().len(), 2);
    assert!(cases.graph().relations().is_empty());

    let mut deployment = deployment::Model::default();
    let artifact = deployment
        .add_element(
            deployment::ElementKind::Artifact,
            "Artifact".into(),
            None,
            None,
            origin(),
        )
        .unwrap();
    assert!(deployment
        .add_element(
            deployment::ElementKind::Node,
            "Invalid child".into(),
            None,
            Some(artifact),
            origin()
        )
        .is_none());
    assert_eq!(deployment.graph().elements().len(), 1);
}

#[test]
fn projection_preserves_expanded_origin_and_uses_v2_extension() {
    use diagrs::{Application, Block, Diagnostic, Frontend, Invocation, Origin};

    struct Expanded(SourceFile);
    impl Frontend for Expanded {
        fn analyze(&self, document: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
            let include = document.span(0..20).unwrap();
            let origin = Origin {
                authored: self.0.span(19..30).unwrap(),
                includes: vec![include.clone()],
                invocations: vec![Invocation {
                    site: document.span(21..35).unwrap(),
                    definition: self.0.span(0..18).unwrap(),
                    includes: vec![include],
                }],
            };
            let mut model = class::Model::default();
            model.add_classifier(class::ClassifierKind::Class, "Café".into(), None, origin);
            Ok(vec![Block::new::<class::Class>(
                document.full_span(),
                model,
            )])
        }
    }

    let document = SourceFile::new("document.diagram", "include declarations\ninvoke factory");
    let definitions = SourceFile::new("defs.diagram", "factory definition\nclass Café");
    let mut app = Application::new();
    app.register_frontend("expanded", Expanded(definitions.clone()));
    app.register_family::<class::Class>().unwrap();
    let v1 = app
        .inspect("expanded", &document, InspectionView::Model)
        .unwrap();
    assert!(v1.blocks[0].data.is_none());
    let v2 = app
        .inspect_versioned(
            "expanded",
            &document,
            InspectionView::Model,
            InspectionVersion::V2,
        )
        .unwrap();
    let result = v2.blocks[0].block.data.as_ref().unwrap();
    let element = &result["payload"]["elements"][0];
    assert!(element["alias"].is_null());
    let origin = &element["origin"];
    assert_eq!(
        source_slice(&definitions, &origin["authored"]),
        "class Café"
    );
    assert_eq!(
        source_slice(&document, &origin["location"]),
        "invoke factory"
    );
    assert_eq!(
        source_slice(&document, &origin["includes"][0]),
        "include declarations"
    );
    let invocation = &origin["invocations"][0];
    assert_eq!(invocation["site"], origin["location"]);
    assert_eq!(
        source_slice(&definitions, &invocation["definition"]),
        "factory definition"
    );
    assert_eq!(invocation["includes"], origin["includes"]);
}
