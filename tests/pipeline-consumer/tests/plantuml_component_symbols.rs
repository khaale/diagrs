use diagrs::{
    plantuml::PlantUml,
    structural::{ElementId, ElementKind, Model, Presentation, Structural, Symbol},
    Block, Frontend, SourceFile,
};

const SYMBOLS: &str = include_str!("../fixtures/component-shapes/symbols.puml");

fn external_fixture(name: &str) -> String {
    let dir = std::env::var_os("DIAGRS_ROUTING_FIXTURES").expect("set DIAGRS_ROUTING_FIXTURES");
    std::fs::read_to_string(std::path::PathBuf::from(dir).join(name)).unwrap()
}

fn analyze(source: &SourceFile) -> Block {
    let (mut blocks, diagnostics) = PlantUml::default().inspect(source, true);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert_eq!(blocks.len(), 1);
    blocks.pop().unwrap()
}

fn inspect_symbol(
    source: &SourceFile,
    model: &Model,
    alias: &str,
    name: &str,
    kind: Symbol,
    command: &str,
) -> ElementId {
    let mut elements = model
        .elements()
        .iter()
        .filter(|item| item.alias.as_deref() == Some(alias));
    let element = elements.next().unwrap();
    assert!(elements.next().is_none());
    assert_eq!(element.kind, ElementKind::Symbol(kind));
    assert_eq!(element.name, name);
    assert!(!element.implicit);
    assert_eq!(source.slice(element.origin.location()), Some(command));
    element.id
}

#[test]
#[ignore = "set DIAGRS_ROUTING_FIXTURES to the external routing fixture directory"]
fn unchanged_spring_inventory_resolves_relations_and_notes_to_explicit_symbols() {
    let input = external_fixture("spring.puml");
    let source = SourceFile::new("spring.puml", input.as_str());
    let block = analyze(&source);
    let model = block.model::<Structural>().unwrap();
    let expected = [
        (
            "DB",
            "💾 PostgreSQL",
            Symbol::Database,
            "database \"💾 PostgreSQL\" as DB",
            2,
        ),
        (
            "Cache",
            "⚡ Redis Cache",
            Symbol::Database,
            "database \"⚡ Redis Cache\" as Cache",
            3,
        ),
        (
            "MQ",
            "📬 RabbitMQ",
            Symbol::Queue,
            "queue \"📬 RabbitMQ\" as MQ",
            2,
        ),
    ];
    let presentation = block.presentation::<Presentation>().unwrap();
    for (alias, name, kind, command, incoming) in expected {
        let id = inspect_symbol(&source, model, alias, name, kind, command);
        assert!(model.element(id).unwrap().parent.is_none());
        let relations: Vec<_> = model
            .relations()
            .iter()
            .filter(|edge| edge.to == id)
            .collect();
        assert_eq!(relations.len(), incoming);
        assert!(relations.iter().all(|edge| {
            source
                .slice(edge.origin.location())
                .unwrap()
                .contains(&format!("> {alias} : "))
        }));
        assert_eq!(
            presentation
                .document
                .annotations
                .iter()
                .filter(|note| note.targets.contains(&id))
                .count(),
            usize::from(alias != "DB"),
        );
    }

    #[cfg(feature = "render")]
    assert_external_preview(
        &block,
        &[
            "💾 PostgreSQL",
            "⚡ Redis Cache",
            "📬 RabbitMQ",
            "Dead letter queue",
        ],
    );

    let without_declaration = input.replace("database \"💾 PostgreSQL\" as DB", "");
    let negative = analyze(&SourceFile::new("negative.puml", without_declaration));
    let model = negative.model::<Structural>().unwrap();
    let placeholder = model
        .elements()
        .iter()
        .find(|item| item.name == "DB")
        .unwrap();
    assert!(placeholder.implicit);
    assert_eq!(placeholder.kind, ElementKind::Interface);
    assert_eq!(
        model
            .relations()
            .iter()
            .filter(|edge| edge.to == placeholder.id)
            .count(),
        2
    );
    #[cfg(feature = "render")]
    {
        let svg = assert_external_preview(&negative, &["DB"]);
        assert!(!svg.contains("PostgreSQL"));
    }
}

#[test]
#[ignore = "set DIAGRS_ROUTING_FIXTURES to the external routing fixture directory"]
fn external_client_stays_component_and_retains_database_in_its_folder() {
    let source = SourceFile::new("client.puml", external_fixture("client.puml"));
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let id = inspect_symbol(
        &source,
        model,
        "ms1_db",
        "ms-db-1",
        Symbol::Database,
        "database \"ms-db-1\" as ms1_db <<NOSQL>>",
    );
    let parent = model.ancestors(id).next().unwrap();
    assert_eq!(parent.kind, ElementKind::Symbol(Symbol::Folder));
    assert_eq!(parent.alias.as_deref(), Some("ms1package"));
    let filesystem = model
        .elements()
        .iter()
        .find(|item| item.alias.as_deref() == Some("folder"))
        .unwrap();
    assert!(filesystem.name.contains("Local Filesystem"));
    let authored = source.slice(filesystem.origin.location()).unwrap();
    assert!(authored.starts_with("folder folder [") && authored.ends_with(']'));
    assert_eq!(
        model.ancestors(filesystem.id).next().unwrap().name,
        "Client Device"
    );
    assert!(model
        .elements()
        .iter()
        .any(|item| item.alias.as_deref() == Some("app")));
    let sockets = &block.presentation::<Presentation>().unwrap().sockets;
    assert_eq!(sockets.len(), 6);
    let mut aliases = std::collections::BTreeSet::new();
    for (&id, socket) in sockets {
        let relation = model.relation(id).unwrap();
        let target = model.element(relation.to).unwrap();
        let alias = target.alias.as_deref().unwrap();
        assert!(socket.to && !socket.from);
        assert_eq!(relation.kind, diagrs::structural::RelationKind::Link);
        assert_eq!(
            model.element(relation.from).unwrap().alias.as_deref(),
            Some("app")
        );
        assert_eq!(target.kind, ElementKind::Interface);
        assert_eq!(
            source.slice(relation.origin.location()),
            Some(format!("app --( {alias}").as_str())
        );
        aliases.insert(alias);
    }
    assert_eq!(
        aliases.into_iter().collect::<Vec<_>>(),
        [
            "3rd_internal",
            "ms1_corp",
            "ms2_corp",
            "ms3_corp",
            "ms4_corp",
            "ms4_internal"
        ]
    );
    #[cfg(feature = "render")]
    assert_external_preview(&block, &["Client Device", "ms-db-1", "Vendor Database"]);
}

#[cfg(feature = "render")]
fn assert_external_preview(block: &Block, labels: &[&str]) -> String {
    use diagrs::{
        graphics::{ExportOptions, Exporter, Font},
        png::Png,
        svg::Svg,
        Application,
    };

    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    let preview = app.render(block, None, &Svg).unwrap();
    let svg = std::str::from_utf8(&preview.artifact.bytes).unwrap();
    let doc = roxmltree::Document::parse(svg).unwrap();
    for label in labels {
        assert!(
            doc.descendants().any(|node| node.has_tag_name("title")
                && node.text().is_some_and(|text| text.contains(label))),
            "missing {label}"
        );
    }
    let png = Png::default()
        .export(&preview.scene, &ExportOptions::default())
        .unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(png.bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert!(info.width > 100 && info.height > 100);
    assert!(pixels[..info.buffer_size()]
        .chunks_exact(4)
        .any(|pixel| pixel[..3] != [255, 255, 255]));
    svg.to_owned()
}

#[test]
fn component_symbols_preserve_shorthands_and_family_dispatch() {
    let source = SourceFile::new("symbols.puml", SYMBOLS);
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    for (alias, name, shape, command) in [
        ("OP", "Operator", Symbol::Actor, ":Operator: as OP"),
        (
            "UC",
            "Dispatch jobs",
            Symbol::UseCase,
            "(Dispatch jobs) as UC",
        ),
        ("C", "Endpoint", Symbol::Circle, "circle \"Endpoint\" as C"),
    ] {
        let id = inspect_symbol(&source, model, alias, name, shape, command);
        assert_eq!(model.ancestors(id).next().unwrap().name, "Infrastructure");
    }

    let mixed = SourceFile::new("mixed.puml", concat!(
        "@startuml\nparticipant Anchor as A\ndatabase \"Store\" as DB\nqueue \"Jobs\" as MQ\nA -> DB\nA -> MQ\n@enduml\n",
        "@startuml\nnode Host {\nartifact App\n}\nnode Client\nApp --> Client\n@enduml\n",
        "@startuml\nactor Operator\nusecase Dispatch\nOperator -- Dispatch\n@enduml\n",
        "@startuml\nstart\n:Dispatch jobs;\nstop\n@enduml\n",
    ));
    let (blocks, diagnostics) = PlantUml::default().inspect(&mixed, true);
    assert!(diagnostics.is_empty());
    assert_eq!(
        blocks.iter().map(Block::family_key).collect::<Vec<_>>(),
        [
            Some("diagrs.sequence"),
            Some("diagrs.structural.deployment"),
            Some("diagrs.structural.use-case"),
            Some("diagrs.activity")
        ],
    );
    for block in blocks {
        block.validate_strict().unwrap();
    }
}

#[test]
fn sequence_reference_text_cannot_supply_a_component_declaration() {
    let source = SourceFile::new("reference.puml",
        "@startuml\nparticipant A\nref over A\n:Operator:\nfolder Demo {\nend ref\nA -> A : stays sequence\n@enduml");
    let block = analyze(&source);
    assert_eq!(block.family_key(), Some("diagrs.sequence"));
    let sequence = block.model::<diagrs::sequence::Sequence>().unwrap();
    assert!(sequence
        .participants
        .iter()
        .any(|participant| participant.name == "A"),);
    assert!(block
        .diagnostics()
        .iter()
        .all(|diagnostic| diagnostic.source.is_some()));
}

#[test]
fn forward_symbol_updates_the_provisional_id_containment_and_origin() {
    let text = "@startuml\ncomponent Service\nService --> Jobs : publish\nfolder Infra {\nqueue \"Work\" as Jobs\n}\n@enduml";
    let source = SourceFile::new("forward.puml", text);
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let id = inspect_symbol(
        &source,
        model,
        "Jobs",
        "Work",
        Symbol::Queue,
        "queue \"Work\" as Jobs",
    );
    assert_eq!(model.relations()[0].to, id);
    assert_eq!(model.ancestors(id).next().unwrap().name, "Infra");
    let negative = analyze(&SourceFile::new(
        "negative.puml",
        text.replace("queue \"Work\" as Jobs", ""),
    ));
    let model = negative.model::<Structural>().unwrap();
    let unresolved = model.element(model.relations()[0].to).unwrap();
    assert_eq!(unresolved.name, "Jobs");
    assert!(unresolved.implicit);
    assert_eq!(unresolved.kind, ElementKind::Interface);
}

const INVENTORY: &[(&str, Option<Symbol>)] = &[
    ("action", Some(Symbol::Action)),
    ("actor", Some(Symbol::Actor)),
    ("actor/", Some(Symbol::ActorBusiness)),
    ("agent", Some(Symbol::Agent)),
    ("artifact", Some(Symbol::Artifact)),
    ("boundary", Some(Symbol::Boundary)),
    ("card", Some(Symbol::Card)),
    ("circle", Some(Symbol::Circle)),
    ("cloud", Some(Symbol::Cloud)),
    ("collections", Some(Symbol::Collections)),
    ("component", None),
    ("control", Some(Symbol::Control)),
    ("database", Some(Symbol::Database)),
    ("entity", Some(Symbol::Entity)),
    ("file", Some(Symbol::File)),
    ("folder", Some(Symbol::Folder)),
    ("frame", Some(Symbol::Frame)),
    ("hexagon", Some(Symbol::Hexagon)),
    ("interface", None),
    ("label", Some(Symbol::Label)),
    ("node", Some(Symbol::Node)),
    ("package", None),
    ("person", Some(Symbol::Person)),
    ("port", None),
    ("portin", None),
    ("portout", None),
    ("process", Some(Symbol::Process)),
    ("queue", Some(Symbol::Queue)),
    ("rectangle", None),
    ("stack", Some(Symbol::Stack)),
    ("storage", Some(Symbol::Storage)),
    ("usecase", Some(Symbol::UseCase)),
    ("usecase/", Some(Symbol::UseCaseBusiness)),
];

fn inventory_source(keyword: &str, fill: &str) -> (SourceFile, String) {
    let (owner, declaration) = if keyword.starts_with("port") {
        ("component Host {\n", format!("{keyword} X{fill}"))
    } else {
        ("", format!("{keyword} \"Inventory item\" as X{fill}"))
    };
    let close = if owner.is_empty() { "" } else { "}\n" };
    let source = SourceFile::new(
        "inventory.puml",
        format!("@startuml\ncomponent Anchor\n{owner}{declaration}\n{close}Anchor --> X\n@enduml"),
    );
    (source, declaration)
}

#[test]
fn pinned_description_inventory_survives_as_explicit_typed_elements_in_a_component() {
    use diagrs::structural::PortKind;
    assert_eq!(INVENTORY.len(), 33);
    for &(keyword, symbol) in INVENTORY {
        let (source, command) = inventory_source(keyword, "");
        let block = analyze(&source);
        assert!(
            block.validate_strict().is_ok(),
            "{keyword}: {:?}",
            block.diagnostics()
        );
        let model = block.model::<Structural>().unwrap();
        let kind = match (keyword, symbol) {
            (_, Some(symbol)) => ElementKind::Symbol(symbol),
            ("component", _) => ElementKind::Component,
            ("interface", _) => ElementKind::Interface,
            ("package", _) => ElementKind::Package,
            ("rectangle", _) => ElementKind::Rectangle,
            ("port", _) => ElementKind::Port(PortKind::Bidirectional),
            ("portin", _) => ElementKind::Port(PortKind::Input),
            ("portout", _) => ElementKind::Port(PortKind::Output),
            _ => unreachable!(),
        };
        let element = model.element(model.relations()[0].to).unwrap();
        assert_eq!(element.kind, kind, "{keyword}");
        assert!(!element.implicit, "{keyword}");
        assert_eq!(
            source.slice(element.origin.location()),
            Some(command.as_str())
        );
        if keyword.starts_with("port") {
            assert_eq!(model.ancestors(element.id).next().unwrap().name, "Host");
        } else {
            assert_eq!(element.alias.as_deref(), Some("X"));
            assert_eq!(element.name, "Inventory item");
        }
    }
}

#[cfg(feature = "render")]
#[test]
fn inventory_exports_shape_ink_in_svg_and_png() {
    use diagrs::{
        graphics::{ExportOptions, Exporter, Font},
        png::Png,
        svg::Svg,
        Application,
    };

    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    for &(keyword, symbol) in INVENTORY {
        // A label has no enclosing shape. Its text is still rendered.
        let has_fill = symbol != Some(Symbol::Label);
        let (source, _) = inventory_source(keyword, if has_fill { " #a12966" } else { "" });
        let source = if symbol == Some(Symbol::Label) {
            SourceFile::new(
                "label.puml",
                source.text().replace(
                    "@startuml",
                    "@startuml\n<style>\nlabel {\nFontColor #8e1672\n}\n</style>",
                ),
            )
        } else {
            source
        };
        let block = analyze(&source);
        assert!(
            block.validate_strict().is_ok(),
            "{keyword}: {:?}",
            block.diagnostics()
        );
        let svg = app.render(&block, None, &Svg).unwrap();
        let doc =
            roxmltree::Document::parse(std::str::from_utf8(&svg.artifact.bytes).unwrap()).unwrap();
        let label = if keyword.starts_with("port") {
            "X"
        } else {
            "Inventory item"
        };
        assert!(
            doc.descendants()
                .any(|node| node.has_tag_name("title") && node.text() == Some(label)),
            "{keyword}"
        );
        let fill = doc
            .descendants()
            .find(|node| node.attribute("fill") == Some("#a12966"));
        assert_eq!(fill.is_some(), has_fill, "{keyword}");
        if let (Some(symbol), Some(fill)) = (symbol, fill) {
            assert!(fill.has_tag_name("path"), "{symbol:?}");
            let d = fill.attribute("d").unwrap();
            assert!(d.ends_with('Z'), "{symbol:?}: {d}");
            use Symbol::*;
            let (command, count) = match symbol {
                Actor | ActorBusiness | Boundary | Circle | Control | Database | Entity
                | Person | Queue | UseCase | UseCaseBusiness => ('C', 4),
                Agent | Artifact | Card | Collections | Frame | Stack | Storage => ('Q', 4),
                Cloud => ('Q', 0),
                Action | File => ('L', 4),
                Folder | Hexagon | Node | Process => ('L', 5),
                Label => unreachable!("label has no outline"),
            };
            if symbol == Cloud {
                assert!(d.matches(command).count() >= 12, "{symbol:?}: {d}");
            } else {
                assert_eq!(d.matches(command).count(), count, "{symbol:?}: {d}");
            }
            if symbol == Person {
                assert_eq!(d.matches('M').count(), 1, "{d}");
            }
        }
        let png = Png::default()
            .export(&svg.scene, &ExportOptions::default())
            .unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(png.bytes))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert!(info.width > 0 && info.height > 0);
        assert_eq!(info.color_type, png::ColorType::Rgba);
        let colored = pixels[..info.buffer_size()]
            .chunks_exact(4)
            .any(|pixel| pixel[..3] == [161, 41, 102]);
        assert_eq!(colored, has_fill, "{keyword}");
        if symbol == Some(Symbol::Label) {
            assert!(doc
                .descendants()
                .any(|node| node.attribute("fill") == Some("#8e1672")));
            assert!(pixels[..info.buffer_size()]
                .chunks_exact(4)
                .any(|pixel| pixel[..3] == [142, 22, 114]));
        }
    }
}

#[cfg(feature = "render")]
#[test]
fn svg_and_png_distinguish_cylinder_and_queue_and_keep_note_text() {
    use diagrs::{
        graphics::{ExportOptions, Exporter, Font},
        png::Png,
        svg::Svg,
        Application,
    };

    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    let source = SourceFile::new("symbols.puml", SYMBOLS);
    let block = analyze(&source);
    let prepared = app.render(&block, None, &Svg).unwrap();
    let svg = std::str::from_utf8(&prepared.artifact.bytes).unwrap();
    let doc = roxmltree::Document::parse(svg).unwrap();
    for (fill, stroke) in [("#f4a261", "#7f2704"), ("#9bdeac", "#205836")] {
        let glyph = doc
            .descendants()
            .find(|node| node.has_tag_name("path") && node.attribute("fill") == Some(fill))
            .unwrap();
        assert_eq!(glyph.attribute("stroke"), Some(stroke));
        assert_eq!(glyph.attribute("d").unwrap().matches('C').count(), 4);
        assert!(doc.descendants().any(|node| node.has_tag_name("path")
            && node.attribute("stroke") == Some(stroke)
            && node.attribute("fill") == Some("none")
            && node.attribute("d").unwrap_or_default().matches('C').count() == 2));
    }
    for text in [
        "Durable store",
        "Delivery notes",
        "Operator",
        "Dispatch jobs",
        "Endpoint",
    ] {
        assert!(
            doc.descendants()
                .any(|node| node.has_tag_name("title") && node.text() == Some(text)),
            "{text}"
        );
    }

    let png = Png::default()
        .export(&prepared.prepared.scene, &ExportOptions::default())
        .unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(png.bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    for rgb in [[244, 162, 97], [155, 222, 172]] {
        assert!(
            pixels[..info.buffer_size()]
                .chunks_exact(4)
                .filter(|pixel| pixel[..3] == rgb)
                .count()
                > 100
        );
    }
}

#[test]
fn supported_description_containers_keep_their_children() {
    for &(keyword, symbol) in INVENTORY {
        let Some(symbol) = symbol.filter(|symbol| symbol.can_contain()) else {
            continue;
        };
        let declaration = format!("{keyword} \"Group\" as G {{");
        let text = format!("@startuml\ncomponent Anchor\n{declaration}\ncomponent Child\n}}\nAnchor --> Child\n@enduml");
        let source = SourceFile::new("nesting.puml", text);
        let block = analyze(&source);
        assert!(
            block.validate_strict().is_ok(),
            "{keyword}: {:?}",
            block.diagnostics()
        );
        let model = block.model::<Structural>().unwrap();
        let container = inspect_symbol(&source, model, "G", "Group", symbol, &declaration);
        assert_eq!(
            model.element(model.relations()[0].to).unwrap().parent,
            Some(container),
            "{keyword}"
        );
    }
}

#[test]
fn bracketed_multiline_symbols_keep_component_and_sequence_context() {
    let declaration = "database Jobs [\nWork\nQueue\n]";
    let source = SourceFile::new(
        "multiline.puml",
        format!("@startuml\ncomponent Service\n{declaration}\nService --> Jobs\n@enduml"),
    );
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let id = inspect_symbol(
        &source,
        model,
        "Jobs",
        "Work\nQueue",
        Symbol::Database,
        declaration,
    );
    assert_eq!(model.relations()[0].to, id);

    let source = SourceFile::new(
        "sequence.puml",
        format!("@startuml\nparticipant Service\n{declaration}\nService -> Jobs : submit\n@enduml"),
    );
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<diagrs::sequence::Sequence>().unwrap();
    assert!(model
        .participants
        .iter()
        .any(|item| item.alias.as_deref() == Some("Jobs")
            && item.kind == diagrs::sequence::ParticipantKind::Database
            && item.name == "Work\nQueue"));
}

#[test]
fn styled_and_inline_shorthands_keep_component_dispatch() {
    let source = SourceFile::new("shorthands.puml",
        "@startuml\n:Operator: #89ee23\ncomponent Service\n:Reviewer: --> Service\nService --> (Work)\nactor \"Reviewing operator\" as Reviewer\nusecase \"Execute work\" as Work\n@enduml");
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let operator = model
        .elements()
        .iter()
        .find(|item| item.name == "Operator")
        .unwrap();
    assert!(!operator.implicit);
    assert_eq!(operator.kind, ElementKind::Symbol(Symbol::Actor));
    assert_eq!(
        source.slice(operator.origin.location()),
        Some(":Operator: #89ee23")
    );
    let presentation = block.presentation::<Presentation>().unwrap();
    assert_eq!(
        presentation.elements[&operator.id]
            .fill
            .as_ref()
            .unwrap()
            .value,
        [137, 238, 35]
    );
    let reviewer = inspect_symbol(
        &source,
        model,
        "Reviewer",
        "Reviewing operator",
        Symbol::Actor,
        "actor \"Reviewing operator\" as Reviewer",
    );
    let work = inspect_symbol(
        &source,
        model,
        "Work",
        "Execute work",
        Symbol::UseCase,
        "usecase \"Execute work\" as Work",
    );
    assert_eq!(model.relations()[0].from, reviewer);
    assert_eq!(model.relations()[1].to, work);
}

#[test]
fn portable_symbol_kinds_keep_the_v1_closed_schema() {
    use diagrs::{
        inspection::{
            InspectionVersion::{V1, V2},
            InspectionView, SCHEMA, SCHEMA_V2,
        },
        Application,
    };
    let mut app = Application::new();
    app.register_frontend("plantuml", PlantUml::default());
    app.register_family::<Structural>().unwrap();
    let source = SourceFile::new("portable.puml",
        "@startuml\ncomponent Service\nqueue Jobs [\nWork\nQueue\n]\nService --> Jobs\nService --> (Work)\n@enduml");
    for (version, schema, kind) in [(V1, SCHEMA, "rectangle"), (V2, SCHEMA_V2, "queue")] {
        let schema = jsonschema::draft202012::new(&serde_json::from_str(schema).unwrap()).unwrap();
        let data = |view| {
            let inspection = app
                .inspect_versioned("plantuml", &source, view, version)
                .unwrap();
            let wire = serde_json::to_value(inspection).unwrap();
            schema.validate(&wire).unwrap();
            wire["blocks"][0]["data"].clone()
        };
        let model = data(InspectionView::Model);
        assert_eq!(model["elements"][1]["kind"], kind);
        assert_eq!(model["elements"][1]["alias"], "Jobs");
        let ast = data(InspectionView::Ast);
        let declaration = &ast["nodes"][1];
        assert_eq!(declaration["text"], "queue Jobs [\nWork\nQueue\n]");
        assert_eq!(declaration["origin"], model["elements"][1]["origin"]);
        if version == V1 {
            assert_eq!(declaration["syntax"]["kind"], "recovery");
            assert!(ast["nodes"][3]["syntax"]["right"]["symbol"].is_null());
        } else {
            assert_eq!(declaration["syntax"]["declaration_kind"], "queue");
            assert_eq!(ast["nodes"][3]["syntax"]["right"]["symbol"], "usecase");
        }
    }
}

#[cfg(feature = "render")]
#[test]
fn svg_paints_forward_declared_symbol_after_its_opaque_parent() {
    use diagrs::{graphics::Font, svg::Svg, Application};
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    let source = SourceFile::new("paint-order.puml",
        "@startuml\ncomponent Service\nService --> Jobs\nfolder Infra #246888 {\nqueue \"Work\" as Jobs #c592aa\n}\n@enduml");
    let block = analyze(&source);
    let render = app.render(&block, None, &Svg).unwrap();
    let svg = std::str::from_utf8(&render.artifact.bytes).unwrap();
    assert!(svg.find("fill=\"#246888\"").unwrap() < svg.find("fill=\"#c592aa\"").unwrap());
    assert!(svg.find("fill=\"#c592aa\"").unwrap() < svg.find("<title>Work</title>").unwrap());
}

#[cfg(feature = "render")]
#[test]
#[ignore = "set DIAGRS_ROUTING_FIXTURES to the external routing fixture directory"]
fn etl_cloud_contours_stay_inside_the_placed_container_in_both_profiles() {
    use diagrs::{
        graphics::{Color, Font, Item, OccurrenceId, Paint, PathCommand, Point},
        plantuml::{BundledLibraries, InputOptions, InputPermissions},
        structural::presentation::{ModelObject, PlacedGraph, View},
        Application, RenderOptions,
    };

    fn outline(items: &[Item], id: OccurrenceId) -> Option<&[PathCommand]> {
        items.iter().find_map(|item| match &item.paint {
            Paint::Path {
                commands,
                fill: Some(Color(144, 238, 144)),
                ..
            } if item.occurrence == Some(id) => Some(commands.as_slice()),
            Paint::Group { items, .. } | Paint::Link { items, .. } => outline(items, id),
            _ => None,
        })
    }

    let source = SourceFile::new("etl.puml", external_fixture("etl.puml"));
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    for bundled_libraries in [false, true] {
        let options = InputOptions {
            permissions: InputPermissions {
                bundled_libraries,
                ..Default::default()
            },
            ..Default::default()
        };
        let (blocks, diagnostics) =
            PlantUml::with_options(BundledLibraries, options).inspect(&source, false);
        assert!(diagnostics.is_empty());
        assert_eq!(blocks[0].validate_strict().is_ok(), bundled_libraries);
        let model = blocks[0].model::<Structural>().unwrap();
        let prepared = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
        let view = prepared.view::<View>().unwrap();
        let placed = prepared.placement::<PlacedGraph>().unwrap();
        for alias in ["sources", "targets"] {
            let element = model
                .elements()
                .iter()
                .find(|element| element.alias.as_deref() == Some(alias))
                .unwrap();
            let id = view
                .occurrences()
                .find_map(|(id, assoc)| {
                    (assoc.model == ModelObject::Element(element.id)).then_some(id)
                })
                .unwrap();
            let bounds = placed.nodes[&id].bounds;
            for command in outline(&prepared.scene.items, id).unwrap() {
                let check = |point: Point| {
                    let x = point.x - bounds.origin.x;
                    let y = point.y - bounds.origin.y;
                    assert!(
                        (-1e-8..=bounds.size.width + 1e-8).contains(&x),
                        "{alias}: {point:?}"
                    );
                    assert!(
                        (-1e-8..=bounds.size.height + 1e-8).contains(&y),
                        "{alias}: {point:?}"
                    );
                };
                match *command {
                    PathCommand::Move(point) => check(point),
                    PathCommand::Quad(control, point) => {
                        check(control);
                        check(point);
                    }
                    PathCommand::Close => {}
                    _ => unreachable!("quadratic cloud outline"),
                }
            }
        }
    }
}

#[test]
fn socket_labels_cannot_be_consumed_as_parenthesized_endpoints() {
    let source = SourceFile::new(
        "socket.puml",
        "@startuml\ncomponent A\ninterface B\nA --( B : get()\nA -- (Work) : reference\nA --(Review) : glued shorthand\n@enduml",
    );
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let sockets = &block.presentation::<Presentation>().unwrap().sockets;
    assert_eq!(model.elements().len(), 4);
    assert_eq!(sockets.len(), 1);
    let socket = &model.relations()[0];
    assert_eq!(socket.label.as_deref(), Some("get()"));
    assert_eq!(
        source.slice(socket.origin.location()),
        Some("A --( B : get()")
    );
    assert_eq!(
        model.element(socket.to).unwrap().kind,
        ElementKind::Interface
    );
    assert!(sockets[&diagrs::structural::RelationId(0)].to);
    let plain = &model.relations()[1];
    assert_eq!(plain.label.as_deref(), Some("reference"));
    assert_eq!(
        model.element(plain.to).unwrap().kind,
        ElementKind::Symbol(Symbol::UseCase)
    );
    let glued = &model.relations()[2];
    assert_eq!(glued.label.as_deref(), Some("glued shorthand"));
    assert_eq!(
        model.element(glued.to).unwrap().kind,
        ElementKind::Symbol(Symbol::UseCase)
    );
}

#[test]
fn component_style_keeps_identity_and_the_active_setting_origin() {
    use diagrs::structural::ComponentStyle;

    let fixture = include_str!("../fixtures/compatibility/component-style-gaps/component.puml");
    let ordered = fixture
        .replace("componentStyle uml2", "componentStyle UmL1")
        .replacen(
            "[Schedule]",
            "skinparam componentStyle rectangle\n[Schedule]",
            1,
        );
    let source = SourceFile::new("component-style.puml", ordered);
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let presentation = block.presentation::<Presentation>().unwrap();
    let planner = model.element(model.relations()[0].from).unwrap();
    let schedule = model.element(model.relations()[0].to).unwrap();
    let forecast = model.element(model.relations()[2].from).unwrap();
    let desk = model.element(model.relations()[1].from).unwrap();
    assert_eq!(model.relations()[2].to, planner.id);
    assert_eq!(planner.alias.as_deref(), Some("Planner"));
    assert_eq!(planner.name, "Route planner");
    assert_eq!(desk.kind, ElementKind::Rectangle);
    assert!(!presentation.component_styles.contains_key(&desk.id));

    for (element, expected, declaration, implicit) in [
        (
            planner,
            ComponentStyle::Uml1,
            "component \"Route planner\" as Planner #Pink",
            false,
        ),
        (
            schedule,
            ComponentStyle::Rectangle,
            "[Schedule] #SkyBlue",
            false,
        ),
        (
            forecast,
            ComponentStyle::Rectangle,
            "[Forecast] --> Planner",
            true,
        ),
    ] {
        assert_eq!(element.kind, ElementKind::Component);
        assert_eq!(element.implicit, implicit);
        assert_eq!(source.slice(element.origin.location()), Some(declaration));
        let style = &presentation.component_styles[&element.id];
        assert_eq!(style.value, expected);
        let setting = if expected == ComponentStyle::Uml1 {
            "skinparam componentStyle UmL1"
        } else {
            "skinparam componentStyle rectangle"
        };
        assert_eq!(source.slice(style.origin.location()), Some(setting));
    }
}

#[test]
fn compact_node_colors_preserve_containment_and_channel_origins() {
    let source = SourceFile::new(
        "node-colors.puml",
        include_str!("../fixtures/compatibility/component-style-gaps/node.puml"),
    );
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let presentation = block.presentation::<Presentation>().unwrap();
    let cabinet = inspect_symbol(
        &source,
        model,
        "Cabinet",
        "Crane cabinet",
        Symbol::Node,
        "node \"Crane cabinet\" as Cabinet #Application{",
    );
    let rack = inspect_symbol(
        &source,
        model,
        "Rack",
        "Panel rack",
        Symbol::Node,
        "node \"Panel rack\" as Rack #back:Pink;line:Green{",
    );
    let style = &presentation.elements[&cabinet];
    let cabinet_fill = style.fill.as_ref().unwrap();
    let cabinet_stroke = style.stroke.as_ref().unwrap();
    assert_eq!(cabinet_fill.value, [194, 240, 255]);
    assert_eq!(cabinet_stroke.value, [0, 0, 255]);
    assert_eq!(
        source.slice(cabinet_fill.origin.location()),
        source.slice(model.element(cabinet).unwrap().origin.location()),
    );
    assert_eq!(
        source.slice(cabinet_stroke.origin.location()),
        Some("skinparam NodeBorderColor Blue"),
    );
    let rack_style = &presentation.elements[&rack];
    let rack_fill = rack_style.fill.as_ref().unwrap();
    let rack_stroke = rack_style.stroke.as_ref().unwrap();
    assert_eq!(rack_fill.value, [255, 192, 203]);
    assert_eq!(rack_stroke.value, [0, 128, 0]);
    assert_eq!(rack_fill.origin.location(), rack_stroke.origin.location());
    let relations = model.relations();
    assert_eq!(
        model.element(relations[0].from).unwrap().parent,
        Some(cabinet)
    );
    assert_eq!(model.element(relations[1].from).unwrap().parent, Some(rack));
    assert_eq!(relations[1].to, cabinet);

    let invalid = SourceFile::new(
        "invalid-node-color.puml",
        source.text().replace("#Application{", "#NoSuchColor{"),
    );
    let block = analyze(&invalid);
    assert!(block.validate_strict().is_err());
    let [diagnostic] = block.diagnostics() else {
        panic!("unexpected diagnostics: {:?}", block.diagnostics());
    };
    assert!(diagnostic.message.contains("Unsupported inline colors"));
    assert_eq!(
        invalid.slice(diagnostic.source.as_ref().unwrap()),
        Some("node \"Crane cabinet\" as Cabinet #NoSuchColor{"),
    );
}

#[test]
fn quoted_label_with_parenthesized_alias_is_an_explicit_description_symbol() {
    let source = SourceFile::new(
        "description-use-case.puml",
        include_str!("../fixtures/compatibility/component-style-gaps/use-case.puml"),
    );
    let block = analyze(&source);
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    let reserve = inspect_symbol(
        &source,
        model,
        "Reserve",
        "Reserve bay",
        Symbol::UseCase,
        "\"Reserve bay\" as (Reserve) #Pink",
    );
    let open = inspect_symbol(
        &source,
        model,
        "Open",
        "Open gate",
        Symbol::UseCase,
        "\"Open gate\" as (Open)",
    );
    assert_eq!(model.elements().len(), 2);
    let [relation] = model.relations() else {
        panic!("expected exactly one dependency");
    };
    assert_eq!((relation.from, relation.to), (reserve, open));
    assert_eq!(relation.label.as_deref(), Some("after approval"));

    // Java rejects the missing closer. A space before a closer changes the
    // Java alias, so recovery must never bind it as the unspaced identifier.
    for spelling in ["as (Reserve", "as (Reserve )"] {
        let variant = SourceFile::new(
            "alias-recovery.puml",
            source.text().replace("as (Reserve)", spelling),
        );
        let block = analyze(&variant);
        assert!(block.validate_strict().is_err());
        let command = format!("\"Reserve bay\" {spelling} #Pink");
        assert!(block.diagnostics().iter().any(|diagnostic| {
            diagnostic
                .source
                .as_ref()
                .and_then(|location| variant.slice(location))
                == Some(command.as_str())
        }));
        let model = block.model::<Structural>().unwrap();
        assert!(!model
            .elements()
            .iter()
            .any(|element| element.name == "Reserve bay"));
    }
}

#[cfg(feature = "render")]
#[test]
fn uml1_tabs_reserve_left_space_without_shifting_right_aligned_labels() {
    use diagrs::{
        graphics::{Font, OccurrenceId, Paint},
        structural::presentation::{PlacedGraph, LABEL_INSET},
        Application, RenderOptions,
    };

    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut app = Application::new();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    let source = SourceFile::new(
        "uml1-right-alignment.puml",
        "@startuml\nskinparam componentStyle uml1\nskinparam defaultTextAlignment right\nskinparam minClassWidth 120\ncomponent Route\n@enduml",
    );
    let block = analyze(&source);
    let engines = [
        "elk",
        #[cfg(feature = "classic-layout")]
        "graphviz-rust",
    ];
    for engine in engines {
        let options = RenderOptions {
            engine: Some(engine),
            ..RenderOptions::default()
        };
        let prepared = app.prepare(&block, options).unwrap();
        let id = OccurrenceId(0);
        let placed = &prepared.placement::<PlacedGraph>().unwrap().nodes[&id];
        let width = prepared
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { text, .. } if item.occurrence == Some(id) => Some(text.size.width),
                _ => None,
            })
            .unwrap();
        let right_inset =
            placed.bounds.origin.x + placed.bounds.size.width - (placed.labels[0].x + width);
        assert!(
            (right_inset - LABEL_INSET).abs() < 1e-8,
            "{engine}: {right_inset}"
        );
    }
}
