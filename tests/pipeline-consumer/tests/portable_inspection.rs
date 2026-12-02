use diagrs::{
    inspection::{
        origin, InspectionVersion::V2, InspectionView, PayloadSchema, Projection, SyntaxProjector,
        SCHEMA, SCHEMA_V2,
    },
    plantuml::{PlantUml, NOTATION as PLANTUML},
    structural::{Declaration, ElementKind, Model, Structural},
    Application, Block, Diagnostic, Family, Frontend, Origin, SourceFile,
};
use pipeline_consumer::{application, Inventory, InventoryModel, FIXTURE, FIXTURE_PATH, NOTATION};
use serde_json::{json, Value};

const CATALOG: &str = "catalog";
const CATALOG_SCHEMA: &str = "urn:example:catalog:syntax:1";
const INVENTORY_SCHEMA: &str = "urn:example:inventory:model:1";

struct CatalogSyntax {
    spelling: String,
    origin: Origin,
}

struct Catalog;
impl Frontend for Catalog {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let (blocks, _) = self.inspect(source, false);
        Ok(blocks)
    }

    fn inspect(&self, source: &SourceFile, retain_syntax: bool) -> (Vec<Block>, Vec<Diagnostic>) {
        let (command, invalid) = source.text().split_once('\n').unwrap();
        let authored = Origin::direct(source.span(0..command.len()).unwrap());
        let mut model = Model::default();
        model
            .add_element(
                ElementKind::Component,
                None,
                command.strip_prefix("item: ").unwrap().to_owned(),
                Declaration::Explicit {
                    alias: None,
                    roles: Vec::new(),
                },
                authored.clone(),
            )
            .unwrap();
        let diagnostic = Diagnostic::at(
            "Unknown catalog command",
            source
                .span(command.len() + 1..command.len() + 1 + invalid.len())
                .unwrap(),
        );
        let mut block =
            Block::new::<Structural>(source.full_span(), model).with_diagnostics([diagnostic]);
        if retain_syntax {
            block = block.with_syntax(CatalogSyntax {
                spelling: command.to_owned(),
                origin: authored,
            });
        }
        (vec![block], Vec::new())
    }

    fn syntax_projector(&self) -> Option<SyntaxProjector> {
        let schema = PayloadSchema::extension(&json!({
            "$id": CATALOG_SCHEMA,
            "type": "object",
            "required": ["spelling", "origin"],
            "additionalProperties": false,
            "properties": {"spelling": {"type": "string"}, "origin": {"type": "object"}},
        }))
        .unwrap();
        Some(SyntaxProjector::new(Projection::new(
            schema,
            |ast: &CatalogSyntax, _| json!({"spelling": ast.spelling, "origin": origin(&ast.origin)}),
        )))
    }
}

fn inspect(app: &Application, notation: &str, source: &SourceFile, view: InspectionView) -> Value {
    let inspection = app.inspect_versioned(notation, source, view, V2).unwrap();
    let value = serde_json::to_value(inspection).unwrap();
    let schema = serde_json::from_str(SCHEMA_V2).unwrap();
    jsonschema::draft202012::new(&schema)
        .unwrap()
        .validate(&value)
        .unwrap();
    value
}

fn text<'a>(input: &'a SourceFile, range: &Value) -> &'a str {
    assert_eq!(range["source_id"], input.path().to_str().unwrap());
    let start = range["start"].as_u64().unwrap() as usize;
    let end = range["end"].as_u64().unwrap() as usize;
    &input.text()[start..end]
}

#[test]
fn different_syntaxes_share_one_family_projector_and_keep_their_own_sources() {
    let mut app = Application::new();
    app.register_frontend(PLANTUML, PlantUml::default());
    app.register_frontend(CATALOG, Catalog);
    app.register_family::<Structural>().unwrap();

    let puml = SourceFile::new(
        "source.puml",
        "@startuml\ncomponent Café\ninvalid command\n@enduml\n",
    );
    let catalog = SourceFile::new("source.catalog", "item: Café\ninvalid entry");
    let inputs = [
        (PLANTUML, &puml, "component Café", "invalid command"),
        (CATALOG, &catalog, "item: Café", "invalid entry"),
    ];
    let mut facts = Vec::new();
    for (notation, input, declaration, invalid) in inputs {
        let model = inspect(&app, notation, input, InspectionView::Model);
        let block = &model["blocks"][0];
        assert_eq!(block["completeness"], "partial");
        assert_eq!(
            block["projection"],
            json!({"status": "available", "schema_id": "urn:diagrs:structural:1"})
        );
        assert_eq!(text(input, &block["diagnostics"][0]["source"]), invalid);
        let mut data = block["data"].clone();
        let element = data["elements"][0].as_object_mut().unwrap();
        assert_eq!(
            text(input, &element.remove("origin").unwrap()["authored"]),
            declaration
        );
        facts.push(data);
        let ast = inspect(&app, notation, input, InspectionView::Ast);
        let ast = &ast["blocks"][0];
        assert_eq!(text(input, &ast["diagnostics"][0]["source"]), invalid);
        if notation == CATALOG {
            assert_eq!(ast["projection"]["schema_id"], CATALOG_SCHEMA);
            assert_eq!(ast["data"]["payload"]["spelling"], declaration);
            assert_eq!(
                text(input, &ast["data"]["payload"]["origin"]["authored"]),
                declaration
            );
        } else {
            assert_eq!(ast["projection"]["schema_id"], "urn:diagrs:plantuml-ast:2");
            assert_eq!(ast["data"]["nodes"][0]["syntax"]["kind"], "declaration");
            assert_eq!(
                text(input, &ast["data"]["nodes"][0]["origin"]["authored"]),
                declaration
            );
        }
    }
    assert_eq!(facts[0], facts[1]);
    assert_eq!(facts[0]["elements"][0]["name"], "Café");
}

fn inventory_projection() -> Projection<InventoryModel> {
    let schema = PayloadSchema::extension(&json!({
        "$id": INVENTORY_SCHEMA,
        "type": "array",
        "items": {"type": "string"},
    }))
    .unwrap();
    Projection::new(schema, |model: &InventoryModel, _| {
        json!(model
            .nodes
            .iter()
            .map(|node| &node.name)
            .collect::<Vec<_>>())
    })
}

struct ConflictingInventory;
impl Family for ConflictingInventory {
    const KEY: &'static str = Inventory::KEY;
    type Model = InventoryModel;
}

struct Recovery;
impl Frontend for Recovery {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let ranges = [0..3, 4..13, 14..24].map(|range| source.span(range).unwrap());
        let [bad, custom, good] = ranges;
        Ok(vec![
            Block::unavailable(
                Some(Inventory::KEY),
                bad.clone(),
                Diagnostic::at("Invalid block", bad),
            ),
            Block::new::<Inventory>(custom, InventoryModel::default()),
            Block::new::<Structural>(good, Model::default()),
        ])
    }

    fn syntax_projector(&self) -> Option<SyntaxProjector> {
        Catalog.syntax_projector()
    }
}

#[test]
fn missing_and_invalid_projections_keep_typed_models_and_siblings() {
    let mut app = application();
    app.register_frontend("recovery", Recovery);
    app.register_family::<Structural>().unwrap();
    let source = SourceFile::new("recovery", "bad\ninventory\nstructural");
    let model = inspect(&app, "recovery", &source, InspectionView::Model);
    let blocks = model["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0]["projection"]["status"], "missing_model");
    assert_eq!(blocks[0]["family"], Inventory::KEY);
    assert_eq!(blocks[0]["completeness"], "partial");
    assert_eq!(text(&source, &blocks[0]["diagnostics"][0]["source"]), "bad");
    assert_eq!(blocks[1]["projection"]["status"], "missing_projector");
    assert_eq!(blocks[1]["completeness"], "complete");
    assert_eq!(text(&source, &blocks[1]["source"]), "inventory");
    assert_eq!(blocks[2]["data"]["kind"], "structural");
    assert!(app.analyze_recovering("recovery", &source).unwrap().0[1]
        .model::<Inventory>()
        .is_some());
    let ast = inspect(&app, "recovery", &source, InspectionView::Ast);
    assert_eq!(ast["blocks"][1]["projection"]["status"], "missing_syntax");

    let inventory = SourceFile::new(FIXTURE_PATH, FIXTURE);
    let ast = inspect(&app, NOTATION, &inventory, InspectionView::Ast);
    assert_eq!(
        ast["blocks"][0]["projection"]["status"],
        "missing_projector"
    );
    let incompatible = PayloadSchema::extension(&json!({
        "$id": "urn:example:inventory:incorrect:1",
        "type": "integer",
    }))
    .unwrap();
    app.register_model_projector::<Inventory>(Projection::new(incompatible, |_, _| json!("wrong")))
        .unwrap();
    let invalid = inspect(&app, "recovery", &source, InspectionView::Model);
    assert_eq!(
        invalid["blocks"][1]["projection"]["status"],
        "invalid_payload"
    );
    assert_eq!(invalid["blocks"][1]["data"], Value::Null);
    assert_eq!(invalid["blocks"][2]["data"]["kind"], "structural");

    app.register_model_projector::<Inventory>(inventory_projection())
        .unwrap();
    app.register_family::<Inventory>().unwrap(); // Re-registration preserves the projector.
    assert_eq!(
        app.register_model_projector::<ConflictingInventory>(inventory_projection()),
        Err(Inventory::KEY),
    );
    let model = inspect(&app, NOTATION, &inventory, InspectionView::Model);
    let block = &model["blocks"][0];
    assert_eq!(block["projection"]["schema_id"], INVENTORY_SCHEMA);
    assert_eq!(
        block["data"],
        json!({"kind": "extension", "payload": ["Café", "Store"]})
    );
    let restored = inspect(&app, "recovery", &source, InspectionView::Model);
    assert_eq!(
        restored["blocks"][0]["projection"]["status"],
        "missing_model"
    );
    assert_eq!(restored["blocks"][1]["projection"]["status"], "available");
    assert_eq!(restored["blocks"][2]["data"]["kind"], "structural");

    let legacy = serde_json::to_value(
        app.inspect(NOTATION, &inventory, InspectionView::Model)
            .unwrap(),
    )
    .unwrap();
    jsonschema::draft202012::new(&serde_json::from_str(SCHEMA).unwrap())
        .unwrap()
        .validate(&legacy)
        .unwrap();
    assert!(legacy["blocks"][0]["data"].is_null());
    assert!(legacy["blocks"][0].get("projection").is_none());
}

#[test]
fn extension_schema_requires_owned_identity_and_resolves_only_local_references() {
    for schema in [
        json!({"type": "object"}),
        json!({"$id": "relative/id", "type": "object"}),
        json!({"$id": "urn:diagrs:structural:1", "type": "object"}),
        json!({"$id": "urn:example:invalid:1", "type": "bad"}),
        json!({"$id": "urn:example:remote:1", "$ref": "https://example.invalid/schema"}),
    ] {
        assert!(PayloadSchema::extension(&schema).is_err(), "{schema}");
    }
    assert!(PayloadSchema::extension(&json!({
        "$id": "urn:example:local:1",
        "$defs": {"value": {"type": "integer"}},
        "$ref": "#/$defs/value",
    }))
    .is_ok());
}

#[test]
fn legacy_document_literals_keep_their_concrete_block_type() {
    use diagrs::inspection::Inspection;

    let document = Inspection {
        schema_version: 1,
        notation: NOTATION.to_owned(),
        view: InspectionView::Model,
        source_id: FIXTURE_PATH.to_owned(),
        diagnostics: vec![],
        blocks: vec![],
    };
    assert_eq!(serde_json::to_value(document).unwrap()["blocks"], json!([]));
}

#[test]
fn built_in_schema_ids_require_the_official_payload_and_view() {
    assert!(PayloadSchema::built_in("not a URI", "not a URI").is_err());
    assert!(PayloadSchema::built_in("urn:example:outside:1", "urn:example:outside:1").is_err());
    let source = SourceFile::new("source.puml", "@startuml\ncomponent Cafe\n@enduml\n");
    let mut app = Application::new();
    app.register_frontend(PLANTUML, PlantUml::default());

    for id in [
        "urn:diagrs:structural:1",
        "urn:diagrs:sequence:1",
        "urn:diagrs:forged:1",
    ] {
        let projection = Projection::new(
            PayloadSchema::built_in(id, id).expect("built-in schema URI"),
            |_: &Model, _| json!(false),
        );
        app.register_model_projector::<Structural>(projection)
            .unwrap();
        let current = inspect(&app, PLANTUML, &source, InspectionView::Model);
        assert_eq!(
            current["blocks"][0]["projection"]["status"],
            "invalid_payload"
        );
        assert_eq!(current["blocks"][0]["data"], Value::Null);
        let legacy = app
            .inspect(PLANTUML, &source, InspectionView::Model)
            .unwrap();
        assert!(legacy.blocks[0].data.is_none());
    }
}

#[test]
fn pipeline_optional_fragment_has_ordered_identity_in_both_inspection_versions() {
    use diagrs::{inspection::InspectionVersion::V1, sequence::Sequence};

    let mut app = Application::new();
    app.register_frontend(PLANTUML, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    let source = SourceFile::new(
        "pipeline.puml",
        include_str!("../../plantuml-baseline/cases/project-puml-pipeline/input.puml"),
    );
    for (version, schema) in [(V1, SCHEMA), (V2, SCHEMA_V2)] {
        let schema = jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap()).unwrap();
        let inspect = |view| {
            let inspection = app
                .inspect_versioned(PLANTUML, &source, view, version)
                .unwrap();
            let value = serde_json::to_value(inspection).unwrap();
            schema.validate(&value).unwrap();
            assert_eq!(value["blocks"][0]["completeness"], "complete");
            value["blocks"][0]["data"].clone()
        };

        let ast = inspect(InspectionView::Ast);
        let optional = ast["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|node| node["syntax"]["kind"] == "opt")
            .unwrap();
        assert_eq!(optional["syntax"]["label"], "parse warnings present");
        assert_eq!(
            text(&source, &optional["origin"]["authored"]),
            "opt parse warnings present"
        );

        let model = inspect(InspectionView::Model);
        let events = model["events"].as_array().unwrap();
        let root = model["branches"][0]["events"].as_array().unwrap();
        let root_events: Vec<_> = root
            .iter()
            .map(|id| &events[id.as_u64().unwrap() as usize])
            .collect();
        let index = root_events
            .iter()
            .position(|event| event["fact"]["kind"] == "optional")
            .unwrap();
        assert_eq!(root_events[index - 1]["fact"]["label"], "build AST nodes");
        let opt = root_events[index];
        assert_eq!(root_events[index + 1]["fact"]["kind"], "alternative");
        assert_eq!(
            text(&source, &opt["origin"]["authored"]),
            "opt parse warnings present"
        );
        assert_eq!(text(&source, &opt["fact"]["end"]["authored"]), "end");
        let branch_id = opt["fact"]["branches"][0].as_u64().unwrap() as usize;
        let branch = &model["branches"][branch_id];
        assert_eq!(branch["label"], "parse warnings present");
        let [warning] = branch["events"].as_array().unwrap().as_slice() else {
            panic!("expected only the warning")
        };
        assert!(!root.contains(warning));
        let warning = &events[warning.as_u64().unwrap() as usize];
        assert_eq!(warning["branch"], branch_id);
        assert_eq!(warning["fact"]["label"], "Diagnostic(Warning)");
        assert_eq!(
            text(&source, &warning["origin"]["authored"]),
            "Parser --> CLI : Diagnostic(Warning)"
        );
    }
}

#[test]
fn batch_sequence_projects_typed_commands_and_authored_labels_in_both_versions() {
    use diagrs::{inspection::InspectionVersion::V1, sequence::Sequence};

    let mut app = Application::new();
    app.register_frontend(PLANTUML, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    let source = SourceFile::new(
        "batch.puml",
        include_str!("../fixtures/compatibility/sequence-batch.puml"),
    );
    for (version, schema) in [(V1, SCHEMA), (V2, SCHEMA_V2)] {
        let schema = jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap()).unwrap();
        let data = |view| {
            let inspection = app
                .inspect_versioned(PLANTUML, &source, view, version)
                .unwrap();
            let value = serde_json::to_value(inspection).unwrap();
            schema.validate(&value).unwrap();
            let block = &value["blocks"][0];
            assert_eq!(block["completeness"], "complete");
            block["data"].clone()
        };
        let ast = data(InspectionView::Ast);
        let nodes = ast["nodes"].as_array().unwrap();
        let syntax_at = |command: &str| {
            let node = nodes.iter().find(|node| node["text"] == command).unwrap();
            assert_eq!(text(&source, &node["origin"]["authored"]), command);
            &node["syntax"]
        };
        assert_eq!(syntax_at("autonumber 17")["kind"], "autonumber");
        assert_eq!(syntax_at("autonumber 17")["start"], 17);
        assert_eq!(syntax_at("Pine ---> Finch ++ : Départ")["arrow"], "--->");
        assert_eq!(syntax_at("Finch--")["activation_kind"], "end");
        assert_eq!(
            syntax_at("also #LightPink compare readings")["kind"],
            "also"
        );
        assert!(syntax_at("group Weather archive")["label"].is_null());
        if version == V2 {
            assert_eq!(
                syntax_at("par#Gold #LightGreen collect readings")["tab_color"],
                "#Gold"
            );
            assert_eq!(
                syntax_at("also #LightPink compare readings")["color"],
                "#LightPink"
            );
            assert_eq!(
                syntax_at("note right #Cornsilk: Read the gauge here")["command"]["color"],
                "#Cornsilk"
            );
            assert_eq!(syntax_at("group Review [manual check]")["title"], "Review");
            assert_eq!(
                syntax_at("group Weather archive")["title"],
                "Weather archive"
            );
        }
        let model = data(InspectionView::Model);
        let events = model["events"].as_array().unwrap();
        for kind in ["parallel", "loop", "group"] {
            assert!(events.iter().any(|event| event["fact"]["kind"] == kind));
        }
        let activation = &model["activations"][0];
        let start = activation["start"].as_u64().unwrap() as usize;
        let end = activation["end"].as_u64().unwrap() as usize;
        assert_eq!(events[start]["fact"]["label"], "Départ");
        assert_eq!(text(&source, &events[end]["origin"]["authored"]), "Finch--");
    }
}

#[test]
fn expanded_sequence_forms_preserve_typed_facts_and_utf8_origins_in_both_versions() {
    use diagrs::{inspection::InspectionVersion::V1, sequence::Sequence};

    let mut app = Application::new();
    app.register_frontend(PLANTUML, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    let source = SourceFile::new(
        "sequence-syntax.puml",
        include_str!("../fixtures/compatibility/sequence-syntax.puml"),
    );
    for (version, schema) in [(V1, SCHEMA), (V2, SCHEMA_V2)] {
        let schema = jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap()).unwrap();
        let data = |view| {
            let inspection = app
                .inspect_versioned(PLANTUML, &source, view, version)
                .unwrap();
            let value = serde_json::to_value(inspection).unwrap();
            schema.validate(&value).unwrap();
            let blocks = value["blocks"].as_array().unwrap();
            assert_eq!(blocks.len(), 4);
            for block in blocks {
                assert_eq!(
                    block["completeness"], "complete",
                    "{}",
                    block["diagnostics"]
                );
            }
            blocks
                .iter()
                .map(|block| block["data"].clone())
                .collect::<Vec<_>>()
        };

        let ast = data(InspectionView::Ast);
        let syntax_at = |block: usize, command: &str| {
            let node = ast[block]["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|node| node["text"] == command)
                .unwrap();
            assert_eq!(text(&source, &node["origin"]["authored"]), command);
            &node["syntax"]
        };
        assert_eq!(
            syntax_at(0, r#"autonumber 4 3 "<b>(000)</b>""#),
            &json!({"kind": "autonumber", "start": 4, "step": 3, "format": "<b>(000)</b>"})
        );
        assert_eq!(syntax_at(0, "autonumber stop")["action"], "stop");
        assert_eq!(syntax_at(0, r#"autonumber resume 2 "[00]""#)["step"], 2);
        assert_eq!(
            syntax_at(0, r#"autonumber 2.4.9 2 "<b>00</b>""#)["start"],
            "2.4.9"
        );
        assert_eq!(syntax_at(0, "autonumber inc B")["position"], 1);
        assert_eq!(syntax_at(1, "critical Lock")["kind"], "critical");
        assert_eq!(syntax_at(1, "also two")["kind"], "also");
        assert_eq!(
            syntax_at(2, "Birch o<->o Rook : Acknowledge")["arrow"],
            "o<->o"
        );
        assert_eq!(syntax_at(2, "destroy Owl")["activation_kind"], "destroy");

        let facts = data(InspectionView::Model);
        let fact_at = |block: usize, command: &str| {
            let event = facts[block]["events"]
                .as_array()
                .unwrap()
                .iter()
                .find(|event| text(&source, &event["origin"]["authored"]) == command)
                .unwrap();
            &event["fact"]
        };
        assert_eq!(
            fact_at(0, "Birch -> Rook : Quiet %autonumber%")["label"],
            "Quiet %autonumber%"
        );
        assert_eq!(
            fact_at(1, "critical Lock")["branches"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            fact_at(2, "Rook -> Birch --++ : Transfer")["changes"],
            json!([{"participant": 1, "kind": "end"}, {"participant": 0, "kind": "start"}])
        );
        assert_eq!(
            fact_at(2, "Rook ->[ : Travel left")["target"],
            json!({"kind": "external", "side": "left"})
        );
        assert_eq!(
            fact_at(2, "]-> Rook : Arrive from right")["source"],
            json!({"kind": "external", "side": "right"})
        );
        let arrow = &fact_at(2, "Birch o<->o Rook : Acknowledge")["arrow_details"];
        assert_eq!(arrow["source"], "filled");
        assert_eq!(arrow["bidirectional"], true);
        let cross = fact_at(2, "Birch x<- Rook ++ : Decorated return");
        assert_eq!(cross["source"]["id"], 1);
        assert_eq!(cross["target"]["id"], 0);
        assert_eq!(
            cross["changes"],
            json!([{"participant": 0, "kind": "start"}])
        );
        assert_eq!(
            fact_at(2, "Birch x- Rook : Lost at source")["arrow_details"]["target"],
            Value::Null
        );
        assert_eq!(
            fact_at(2, "deactivate")["change"],
            json!({"participant": 1, "kind": "end"})
        );
        assert_eq!(cross["arrow_details"]["target"], "cross");
        let both = fact_at(2, "Birch x<-x Rook ++ : Two crosses");
        assert_eq!(both["source"]["id"], 0);
        assert_eq!(both["target"]["id"], 1);
        assert_eq!(
            both["changes"],
            json!([{"participant": 1, "kind": "start"}])
        );
        assert_eq!(arrow["source_circle"], true);
        assert_eq!(arrow["target_circle"], true);
        assert_eq!(
            fact_at(2, "Birch ->(24) Rook : Inclined")["arrow_details"]["inclination"],
            24
        );
        assert_eq!(syntax_at(3, "& group Dispatch")["parallel"], true);
        assert_eq!(syntax_at(3, "& else [Overflow]")["kind"], "else");
        assert_eq!(syntax_at(3, "& end")["kind"], "end");
        assert_eq!(fact_at(3, "& group Dispatch")["parallel"], true);
    }
}

#[test]
fn comment_diagnostics_preserve_sibling_order_and_authored_bytes_in_both_views() {
    let source = SourceFile::new(
        "comments.puml",
        concat!(
            "@startuml(recovery.svg)\r\n",
            "com/'''gap'''/ponent \"Café\" as A\r\n",
            "/' interruption é\r\n",
            "@endfiles\r\n",
            "@enduml\r\n",
            "@startfiles\r\n",
            "/ assets\r\n",
            "/'''path'''/\r\n",
            "@endfiles\r\n",
            "@startjson\r\n",
            "{\"value\":\"/'''json'''/\"}\r\n",
            "@endjson\r\n",
            "@startuml(sibling.svg)\r\n",
            "component Sibling\r\n",
            "@enduml\r\n",
        ),
    );
    let mut app = Application::new();
    app.register_frontend(PLANTUML, PlantUml::default());
    app.register_family::<Structural>().unwrap();
    app.register_data_families().unwrap();

    for view in [InspectionView::Ast, InspectionView::Model] {
        let report = inspect(&app, PLANTUML, &source, view);
        assert!(report["diagnostics"].as_array().unwrap().is_empty());
        let blocks = report["blocks"].as_array().unwrap();
        assert_eq!(blocks.len(), 4);
        for (index, block) in blocks.iter().enumerate() {
            assert_eq!(block["id"], index + 1);
            let diagnostics = block["diagnostics"].as_array().unwrap();
            if index == 0 {
                assert_ne!(block["completeness"], "complete");
                assert_eq!(diagnostics.len(), 1, "{block}");
                assert_eq!(
                    text(&source, &diagnostics[0]["source"]),
                    "/' interruption é"
                );
            } else {
                assert!(diagnostics.is_empty(), "{block}");
                assert_eq!(block["completeness"], "complete");
            }
        }
        let first = &blocks[0]["data"];
        let sibling = &blocks[3]["data"];
        match view {
            InspectionView::Ast => {
                let node = &first["nodes"][0];
                assert_eq!(
                    text(&source, &node["origin"]["authored"]),
                    "com/'''gap'''/ponent \"Café\" as A"
                );
                assert_eq!(sibling["nodes"][0]["syntax"]["name"], "Sibling");
            }
            InspectionView::Model => {
                assert_eq!(first["elements"][0]["name"], "Café");
                assert_eq!(sibling["elements"][0]["name"], "Sibling");
                assert!(blocks[1]["data"].to_string().contains("'''path'''"));
                assert!(blocks[2]["data"].to_string().contains("/'''json'''/"));
            }
        }
    }
}

#[test]
fn sequence_input_gaps_project_typed_facts_and_authored_origins_in_both_schemas() {
    use diagrs::{inspection::InspectionVersion::V1, sequence::Sequence};

    let mut app = Application::new();
    app.register_frontend(PLANTUML, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    let source = SourceFile::new(
        "sequence-input-gaps.puml",
        concat!(
            include_str!("../fixtures/compatibility/sequence-input-gaps/divider-triple.puml"),
            include_str!("../fixtures/compatibility/sequence-input-gaps/nested-box.puml"),
            include_str!("../fixtures/compatibility/sequence-input-gaps/repeated-participant.puml"),
        ),
    );
    for (version, schema) in [(V1, SCHEMA), (V2, SCHEMA_V2)] {
        let validator =
            jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap()).unwrap();
        let inspect = |view| {
            let inspection = app
                .inspect_versioned(PLANTUML, &source, view, version)
                .unwrap();
            let report = serde_json::to_value(inspection).unwrap();
            validator.validate(&report).unwrap();
            assert!(report["blocks"]
                .as_array()
                .unwrap()
                .iter()
                .all(|block| { block["completeness"] == "complete" }));
            report
        };
        let ast = inspect(InspectionView::Ast);
        let divider = &ast["blocks"][0]["data"]["nodes"][3];
        assert_eq!(
            divider["syntax"],
            json!({"kind": "divider", "label": "= Dispatch stage ="})
        );
        assert_eq!(
            text(&source, &divider["origin"]["authored"]),
            "=== Dispatch stage ==="
        );
        let models = inspect(InspectionView::Model);
        let events = &models["blocks"][0]["data"]["events"];
        assert_eq!(events[1]["fact"], divider["syntax"]);
        assert_eq!(events[1]["origin"], divider["origin"]);
        let boxed = &models["blocks"][1]["data"];
        let repeated = &models["blocks"][2]["data"];
        if version == V2 {
            let boxes = &boxed["participant_boxes"];
            assert_eq!(boxes[0]["members"], json!([0]));
            assert_eq!(boxes[1]["members"], json!([1]));
            assert_eq!(boxes[1]["parent"], 0);
            assert_eq!(
                text(&source, &boxes[1]["origin"]["authored"]),
                "box \"Inner\""
            );
            assert_eq!(text(&source, &boxes[1]["end"]["authored"]), "end box");
            assert_eq!(repeated["participant_order"], json!([1, 0]));
        } else {
            assert!(boxed.get("participant_boxes").is_none());
            assert!(repeated.get("participant_order").is_none());
        }
        assert_eq!(repeated["participants"][0]["name"], "Service");
        assert_eq!(repeated["events"][0]["fact"]["source"]["id"], 0);
    }
}
