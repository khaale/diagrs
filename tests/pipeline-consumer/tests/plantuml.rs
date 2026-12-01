use std::path::Path;

use diagrs::{
    plantuml::{
        ast::{DeclarationKind, DirectionHint, NodeKind, Visibility},
        Document, InputOptions, InputPermissions, PlantUml, NOTATION,
    },
    structural::{Direction, Element, ElementKind, Model, PortKind, Presentation, Structural},
    Application, Block, Completeness, Diagnostic, DiagnosticKind, Family, Frontend, SourceFile,
};
use pipeline_consumer::{application as inventory_application, Inventory, FIXTURE, FIXTURE_PATH};

const INCLUDE: &str = include_str!("../../plantuml-baseline/cases/local-include/defs.iuml");
const NESTED: &str = include_str!("../../plantuml-baseline/cases/nested-packages/input.puml");
const HIDDEN: &str = include_str!("../../plantuml-baseline/cases/hidden-edge/input.puml");
const PORTS: &str = include_str!("../fixtures/m2/ports.puml");
const EXPANSION: &str = include_str!("../fixtures/m2/expansion.puml");

fn resolver(including: &Path, relative: &Path) -> Option<SourceFile> {
    let path = including.parent()?.join(relative);
    let text = match path.to_str()? {
        "m1/defs.iuml" => INCLUDE,
        "m2/defs/outer.iuml" => include_str!("../fixtures/m2/defs/outer.iuml"),
        "m2/defs/commands.iuml" => include_str!("../fixtures/m2/defs/commands.iuml"),
        _ => return None,
    };
    Some(SourceFile::new(path, text))
}

fn expansion_options() -> InputOptions {
    InputOptions {
        permissions: InputPermissions {
            local_files: true,
            macros_and_procedures: true,
            ..InputPermissions::default()
        },
        ..InputOptions::default()
    }
}

fn application() -> Application {
    application_with_options(expansion_options())
}

fn application_with_options(options: InputOptions) -> Application {
    let mut app = inventory_application();
    app.register_frontend(NOTATION, PlantUml::with_options(resolver, options));
    app.register_family::<Structural>().unwrap();
    app
}

fn by_alias<'a>(model: &'a Model, alias: &str) -> &'a Element {
    let mut matches = model
        .elements()
        .iter()
        .filter(|element| element.alias.as_deref() == Some(alias));
    let element = matches.next().unwrap();
    assert!(matches.next().is_none(), "multiple elements for {alias}");
    element
}

#[test]
fn queries_nested_m1_model_and_its_concrete_ast() {
    let source = SourceFile::new("m1/nested.puml", NESTED);
    let document = Document::scan(&source);
    let expanded = document.expand(0, &resolver).unwrap();
    assert!(document.expand(1, &resolver).is_none());
    let ast = expanded.parse();
    let packages: Vec<_> = ast
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Declaration(declaration) if declaration.kind == DeclarationKind::Package => {
                assert!(declaration.opens_container);
                Some(declaration.name.as_str())
            }
            _ => None,
        })
        .collect();
    assert_eq!(packages, ["Sales", "Internal", "Billing"]);

    let blocks = application().analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 1);
    let block = &blocks[0];
    assert_eq!(block.family_key(), Some(Structural::KEY));
    assert_eq!(source.slice(block.source()), Some(NESTED.trim_end()));
    assert_eq!(block.completeness(), Completeness::Complete);
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Structural>().unwrap();
    assert_eq!(model.elements().len(), 5);
    let api = by_alias(model, "API");
    let queue = by_alias(model, "Q");
    assert_eq!(
        (api.name.as_str(), queue.name.as_str()),
        ("Сервис заказов", "Очередь")
    );
    assert_eq!(api.roles, ["service"]);
    assert_eq!(
        model
            .ancestors(api.id)
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["Internal", "Sales"]
    );
    assert_eq!(
        model
            .ancestors(queue.id)
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["Billing"]
    );
    assert_eq!(
        source.slice(api.origin.location()),
        Some("component \"Сервис заказов\" as API <<service>>")
    );
    let [edge] = model.relations() else {
        panic!("expected one dependency")
    };
    assert_eq!(
        (edge.from, edge.to, edge.label.as_deref()),
        (api.id, queue.id, Some("передаёт заказ"))
    );
    assert_eq!(
        source.slice(edge.origin.location()),
        Some("API --> Q : передаёт заказ")
    );
}

#[test]
fn preserves_hidden_direction_and_source_linked_style() {
    let source = SourceFile::new("m1/hidden.puml", HIDDEN);
    let expanded = Document::scan(&source).expand(0, &resolver).unwrap();
    let ast = expanded.parse();
    let (node, arrow) = ast
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Relation(arrow) => Some((node, arrow)),
            _ => None,
        })
        .unwrap();
    assert_eq!(arrow.visibility, Visibility::Hidden);
    assert_eq!(arrow.direction, Some(DirectionHint::Right));
    assert_eq!(arrow.token, "-[hidden]right->");
    assert_eq!(
        expanded.text().slice(&node.span),
        Some("A -[hidden]right-> B")
    );
    assert_eq!(
        expanded.origin(&node.span).unwrap().authored.bytes(),
        118..138
    );

    let block = ast.analyze();
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Structural>().unwrap();
    let [edge] = model.relations() else {
        panic!("expected one edge")
    };
    assert!(edge.hidden);
    assert_eq!(edge.direction, Some(Direction::Right));
    assert_eq!(model.element(edge.from).unwrap().name, "A");
    assert_eq!(model.element(edge.to).unwrap().name, "B");
    let presentation = block.presentation::<Presentation>().unwrap();
    let [style] = presentation.styles.as_slice() else {
        panic!("expected one style property")
    };
    assert_eq!(style.selectors, ["componentDiagram", "component"]);
    assert_eq!(
        (style.name.as_str(), style.value.as_str()),
        ("BackgroundColor", "#ddeeff")
    );
    assert_eq!(
        source.slice(style.origin.location()),
        Some("BackgroundColor #ddeeff")
    );
}

#[test]
fn retains_m1_include_origins_and_resolves_generated_alias() {
    let source = SourceFile::new(
        "m1/input.puml",
        include_str!("../../plantuml-baseline/cases/local-include/input.puml"),
    );
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, expansion_options())
        .unwrap();
    let block = expanded.analyze();
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Structural>().unwrap();
    let bill = by_alias(model, "BILL");
    assert_eq!(bill.name, "Биллинг");
    let [call] = bill.origin.invocations.as_slice() else {
        panic!("expected one invocation")
    };
    assert_eq!(call.site.bytes(), 29..44);
    assert_eq!(call.definition.bytes(), 26..59);
    assert_eq!(bill.origin.includes[0].bytes(), 10..28);
    assert_eq!(
        expanded.authored_slice(&call.definition),
        Some("component \"Биллинг\" as $id")
    );
    assert_eq!(model.relations()[0].to, bill.id);
    assert_eq!(model.relations()[0].label.as_deref(), Some("запрос"));
}

#[test]
fn slices_two_commands_and_all_authored_locations_before_lowering() {
    let source = SourceFile::new("m2/expansion.puml", EXPANSION);
    let document = Document::scan(&source);
    let expanded = document
        .expand_with_options(0, &resolver, expansion_options())
        .unwrap();
    assert_eq!(expanded.files().len(), 3);
    let ast = expanded.parse();
    let [first, declaration, relation] = ast.nodes() else {
        panic!("expected three commands")
    };
    assert_eq!(
        expanded.text().slice(&first.span),
        Some("component \"Café\" as GW")
    );
    assert_eq!(
        expanded.text().slice(&declaration.span),
        Some("component \"Биллинг\" as BILL <<catalog.service>>")
    );
    assert_eq!(
        expanded.text().slice(&relation.span),
        Some("GW --> BILL : запрос")
    );
    assert_eq!(
        declaration.span.bytes().start,
        "component \"Café\" as GW\n".len()
    );
    for (node, definition) in [
        (
            declaration,
            "component \"Биллинг\" as $id <<catalog.service>>",
        ),
        (relation, "GW --> $id : запрос"),
    ] {
        let origin = expanded.origin(&node.span).unwrap();
        let [call] = origin.invocations.as_slice() else {
            panic!("expected one invocation")
        };
        assert_eq!(expanded.authored_slice(&call.site), Some("$endpoint(BILL)"));
        assert_eq!(
            call.site.bytes().start,
            EXPANSION.find("$endpoint").unwrap()
        );
        assert_eq!(expanded.authored_slice(&call.definition), Some(definition));
        assert_eq!(call.definition.path(), Path::new("m2/defs/commands.iuml"));
        let [outer, inner] = origin.includes.as_slice() else {
            panic!("expected two include sites")
        };
        assert_eq!(
            expanded.authored_slice(outer),
            Some("!include defs/outer.iuml")
        );
        assert_eq!(
            expanded.authored_slice(inner),
            Some("!include commands.iuml")
        );
        assert_eq!(inner.path(), Path::new("m2/defs/outer.iuml"));
    }
    let second_expansion = document
        .expand_with_options(0, &resolver, expansion_options())
        .unwrap();
    assert!(second_expansion.origin(&declaration.span).is_none());
    assert!(second_expansion.text().slice(&declaration.span).is_none());

    let block = expanded.analyze();
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Structural>().unwrap();
    assert_eq!(
        model.relations()[0].origin,
        *expanded.origin(&relation.span).unwrap()
    );
    assert_eq!(
        by_alias(model, "BILL").origin,
        *expanded.origin(&declaration.span).unwrap()
    );
}

#[test]
fn partial_blocks_keep_inventories_and_distinguish_diagnostics() {
    for (text, kind, command) in [
        (
            include_str!("../fixtures/m2/invalid.puml"),
            DiagnosticKind::Syntax,
            "component \"unterminated",
        ),
        (
            include_str!("../fixtures/m2/unsupported.puml"),
            DiagnosticKind::Unsupported,
            "note right of First : Java accepts this note",
        ),
        (
            include_str!("../fixtures/m2/unknown.puml"),
            DiagnosticKind::Unrecognized,
            "this is unrecognized input !?!",
        ),
    ] {
        let source = SourceFile::new("m2/recovery.puml", text);
        let document = Document::scan(&source);
        let expanded = document.expand(0, &resolver).unwrap();
        let ast = expanded.parse();
        let recovery = &ast.nodes()[1];
        let NodeKind::Recovery { diagnostic } = &recovery.kind else {
            panic!("expected recovery node")
        };
        assert_eq!(diagnostic.kind, kind);
        assert_eq!(expanded.text().slice(&recovery.span), Some(command));
        let blocks = application().analyze(NOTATION, &source).unwrap();
        let block = &blocks[0];
        let [diagnostic] = block.validate_strict().unwrap_err() else {
            panic!("expected one diagnostic")
        };
        assert_eq!(diagnostic.kind, kind);
        let location = diagnostic.source.as_ref().unwrap();
        assert_eq!(source.slice(location), Some(command));
        assert_eq!(location.bytes().start, text.find(command).unwrap());
        assert_eq!(block.completeness(), Completeness::Partial);
        let components = block.model::<Structural>().unwrap().elements();
        assert_eq!(
            components
                .iter()
                .map(|component| component.name.as_str())
                .collect::<Vec<_>>(),
            ["First", "Last"]
        );
    }
}

#[test]
fn resolves_port_owner_cross_boundary_edges_and_implicit_identity() {
    let source = SourceFile::new("m2/ports.puml", PORTS);
    let blocks = application().analyze(NOTATION, &source).unwrap();
    assert!(
        blocks[0].validate_strict().is_ok(),
        "{:?}",
        blocks[0].diagnostics()
    );
    let model = blocks[0].model::<Structural>().unwrap();
    let api = by_alias(model, "API");
    let bill = by_alias(model, "BILL");
    let output = by_alias(model, "OUT");
    assert_eq!(output.kind, ElementKind::Port(PortKind::Output));
    assert_eq!(output.port_owner(), Some(api.id));
    assert_eq!(
        model
            .ancestors(output.id)
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["Service", "Internal", "Sales"]
    );
    assert_eq!(
        model
            .ancestors(bill.id)
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["Billing"]
    );
    for (name, kind) in [
        ("Input", PortKind::Input),
        ("Health", PortKind::Bidirectional),
    ] {
        let port = model
            .elements()
            .iter()
            .find(|port| port.name == name)
            .unwrap();
        assert_eq!(
            (port.kind, port.port_owner()),
            (ElementKind::Port(kind), Some(api.id))
        );
    }
    let [implicit] = model
        .elements()
        .iter()
        .filter(|element| element.implicit)
        .collect::<Vec<_>>()[..]
    else {
        panic!("expected one implicit component");
    };
    assert_eq!(implicit.name, "Implicit service");
    assert_eq!(implicit.kind, ElementKind::Component);
    assert_eq!(implicit.parent, bill.parent);
    assert_eq!(
        source.slice(implicit.origin.location()),
        Some("BILL --> [Implicit service]")
    );
    assert!(model
        .relations()
        .iter()
        .any(|edge| edge.from == bill.id && edge.to == output.id));
    assert!(model
        .relations()
        .iter()
        .any(|edge| edge.from == implicit.id && edge.to == bill.id));
}

#[test]
fn checks_catalog_in_the_consumer_with_locations_and_completeness() {
    let source = SourceFile::new(
        "m2/ports.puml",
        PORTS.replace(
            "API --> BILL",
            "API --> BILL\nthis is unrecognized input !?!",
        ),
    );
    let blocks = application().analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    assert_eq!(block.completeness(), Completeness::Partial);

    let model = block.model::<Structural>().unwrap();
    // The sample repository chooses which roles to check and how to map aliases to catalog entries.
    let catalog = [("BILL", "billing-v1"), ("BILL", "billing-v2")];
    let entries: Vec<_> = model
        .with_role("catalog.service")
        .map(|element| {
            assert_eq!(element.kind, ElementKind::Component);
            let matches: Vec<_> = catalog
                .iter()
                .filter(|(alias, _)| Some(*alias) == element.alias.as_deref())
                .collect();
            (
                element.alias.as_deref(),
                matches.len(),
                source.slice(element.origin.location()),
            )
        })
        .collect();
    assert_eq!(
        entries,
        [
            (
                Some("API"),
                0,
                Some("component \"Service\" as API <<catalog.service>> {")
            ),
            (
                Some("BILL"),
                2,
                Some("component \"Billing service\" as BILL <<catalog.service>>")
            ),
        ]
    );
}

#[test]
fn composes_external_family_and_reports_missing_family_per_block() {
    let source = SourceFile::new(FIXTURE_PATH, FIXTURE);
    let app = application();
    let inventory = app.analyze(pipeline_consumer::NOTATION, &source).unwrap();
    let block = &inventory[0];
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Inventory>().unwrap();
    assert_eq!(source.slice(&model.nodes[0].name_source), Some("Café"));

    let plantuml = SourceFile::new("m1/nested.puml", NESTED);
    assert!(app.analyze(NOTATION, &plantuml).unwrap()[0]
        .model::<Structural>()
        .is_some());
    struct Mixed;
    impl Frontend for Mixed {
        fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
            let mut blocks = PlantUml::default().analyze(source)?;
            blocks.push(Block::new::<Inventory>(
                source
                    .span(source.text().len()..source.text().len())
                    .unwrap(),
                Default::default(),
            ));
            Ok(blocks)
        }
    }

    let mut app = inventory_application();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_frontend("mixed", Mixed);
    let blocks = app.analyze("mixed", &plantuml).unwrap();
    let [missing, supported] = blocks.as_slice() else {
        panic!("expected two blocks")
    };
    assert_eq!(missing.family_key(), Some(Structural::KEY));
    assert!(missing.model::<Structural>().is_none());
    assert_eq!(missing.completeness(), Completeness::Partial);
    let [diagnostic] = missing.diagnostics() else {
        panic!("expected one diagnostic")
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::MissingFamily);
    assert_eq!(
        plantuml.slice(diagnostic.source.as_ref().unwrap()),
        Some(NESTED.trim_end())
    );
    assert!(supported.validate_strict().is_ok());
    assert!(supported.model::<Inventory>().is_some());
}

#[test]
fn uses_plantuml_container_boundaries_and_limits_recovery_to_the_block() {
    // Java accepts a container that ends at @enduml and a closing brace at the root.
    let text = concat!(
        "@startuml\npackage P {\ncomponent A\n@enduml\n",
        "@startuml\ncomponent B\nweird {\ncomponent C\n@enduml\n",
        "@startuml\ncomponent D\n}\n@enduml",
    );
    let source = SourceFile::new("containers.puml", text);
    let blocks = application().analyze(NOTATION, &source).unwrap();
    let [implicit_close, recovery, extra_close] = blocks.as_slice() else {
        panic!("expected three independently analyzed blocks");
    };
    assert!(implicit_close.validate_strict().is_ok());
    let model = implicit_close.model::<Structural>().unwrap();
    let [package, component] = model.elements() else {
        panic!("expected package and component")
    };
    assert_eq!(component.parent, Some(package.id));

    let model = recovery.model::<Structural>().unwrap();
    assert_eq!(
        model
            .elements()
            .iter()
            .map(|element| element.name.as_str())
            .collect::<Vec<_>>(),
        ["B", "C"]
    );
    let [diagnostic] = recovery.validate_strict().unwrap_err() else {
        panic!("expected one diagnostic")
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::Unrecognized);
    assert!(extra_close.validate_strict().is_ok());

    for kind in ["component", "package"] {
        let text =
            format!("@startuml\n{kind} {{\ncomponent Inside\n}}\ncomponent Outside\n@enduml");
        let source = SourceFile::new("anonymous.puml", text);
        let blocks = application().analyze(NOTATION, &source).unwrap();
        let block = &blocks[0];
        let diagnostics = block.validate_strict().unwrap_err();
        assert!(diagnostics
            .iter()
            .all(|diagnostic| diagnostic.kind == DiagnosticKind::Unsupported));
        assert_eq!(
            source.slice(diagnostics[0].source.as_ref().unwrap()),
            Some(format!("{kind} {{").as_str())
        );
        let model = block.model::<Structural>().unwrap();
        assert_eq!(model.elements()[0].name, "Outside");
    }
}

#[test]
fn uses_first_component_containment_and_keeps_dotted_names_literal() {
    let source = SourceFile::new(
        "identity.puml",
        include_str!("../fixtures/m2/identity.puml"),
    );
    let blocks = application().analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    assert!(block.validate_strict().is_ok(), "{:?}", block.diagnostics());
    let model = block.model::<Structural>().unwrap();
    let [p, a, c, q, d, literal] = model.elements() else {
        panic!("expected six identities")
    };
    assert_eq!((p.name.as_str(), q.name.as_str()), ("P", "Q"));
    assert_eq!((a.name.as_str(), a.parent), ("A", Some(p.id)));
    assert_eq!((c.name.as_str(), c.parent), ("Display C", Some(p.id)));
    assert_eq!(c.alias.as_deref(), Some("C"));
    assert_eq!(
        source.slice(c.origin.location()),
        Some("component \"Display C\" as C")
    );
    assert_eq!((d.name.as_str(), d.parent), ("D", Some(q.id)));
    assert_eq!((literal.name.as_str(), literal.parent), ("A.D", None));
    assert_eq!(literal.kind, ElementKind::Interface);
    let [first, second] = model.relations() else {
        panic!("expected two dependencies")
    };
    assert_eq!((first.from, first.to), (a.id, c.id));
    assert_eq!((second.from, second.to), (literal.id, a.id));
}

#[test]
fn preserves_commands_and_exact_origins_after_block_comments() {
    let text = include_str!("../fixtures/m2/comments.puml");
    let source = SourceFile::new("comments.puml", text);
    let expanded = Document::scan(&source).expand(0, &resolver).unwrap();
    let ast = expanded.parse();
    assert_eq!(ast.nodes().len(), 3);
    for (node, command) in ast
        .nodes()
        .iter()
        .zip(["component A", "component B", "component C"])
    {
        assert_eq!(expanded.text().slice(&node.span), Some(command));
        let origin = expanded.origin(&node.span).unwrap();
        assert_eq!(source.slice(&origin.authored), Some(command));
        assert_eq!(origin.authored.bytes().start, text.find(command).unwrap());
    }
    let block = ast.analyze();
    assert!(block.validate_strict().is_ok());
    assert_eq!(block.model::<Structural>().unwrap().elements().len(), 3);
}

#[test]
fn treats_unevaluated_expressions_and_double_quoted_aliases_as_coverage_loss() {
    let source = SourceFile::new(
        "expressions.puml",
        include_str!("../fixtures/m2/expressions.puml"),
    );
    let unsupported = ["$p(3-2)", "component \"Version %version()\" as API"];
    let mut options = expansion_options();
    options.permissions.functions_and_expressions = true;
    let blocks = application_with_options(options)
        .analyze(NOTATION, &source)
        .unwrap();
    let block = &blocks[0];
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), unsupported.len());
    for (diagnostic, command) in diagnostics.iter().zip(unsupported) {
        assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(command)
        );
    }
    let names = block
        .model::<Structural>()
        .unwrap()
        .elements()
        .iter()
        .map(|element| element.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(names, ["Existing", "Last"]);

    let source = SourceFile::new(
        "alias.puml",
        "@startuml\ncomponent \"A\" as \"B C\"\n[B C] --> [D]\n@enduml",
    );
    let blocks = application().analyze(NOTATION, &source).unwrap();
    let [diagnostic] = blocks[0].validate_strict().unwrap_err() else {
        panic!("expected one coverage diagnostic")
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("component \"A\" as \"B C\"")
    );
}

#[test]
fn computes_supported_style_values_and_preserves_a_located_layout_pragma() {
    let source = SourceFile::new(
        "m3/compound.puml",
        include_str!("../fixtures/m3/compound.puml").replacen(
            "@startuml",
            "@startuml\n!pragma layout ELK",
            1,
        ),
    );
    let expanded = Document::scan(&source).expand(0, &resolver).unwrap();
    let ast = expanded.parse();
    let pragma = ast
        .nodes()
        .iter()
        .find(|node| {
            matches!(
                &node.kind, NodeKind::LayoutRequest(name) if name == "ELK"
            )
        })
        .unwrap();
    assert_eq!(
        expanded.text().slice(&pragma.span),
        Some("!pragma layout ELK")
    );
    let block = ast.analyze();
    assert!(block.validate_strict().is_ok());
    let request = block.engine_request().unwrap();
    assert_eq!(request.name, "ELK");
    assert_eq!(
        source.slice(request.origin.location()),
        Some("!pragma layout ELK")
    );

    let model = block.model::<Structural>().unwrap();
    let a = model
        .elements()
        .iter()
        .find(|element| element.alias.as_deref() == Some("A"))
        .unwrap();
    let presentation = block.presentation::<Presentation>().unwrap();
    assert_eq!(presentation.styles.len(), 3);
    let style = &presentation.elements[&a.id];
    let fill = style.fill.as_ref().unwrap();
    assert_eq!(fill.value, [221, 255, 221]);
    assert_eq!(
        source.slice(fill.origin.location()),
        Some("BackgroundColor #ddffdd")
    );
    let font = style.font_size.as_ref().unwrap();
    assert_eq!(font.value, 19.0);
    assert_eq!(source.slice(font.origin.location()), Some("FontSize 19"));
}

#[test]
fn rejects_an_unevaluated_layout_pragma_expression() {
    let source = SourceFile::new(
        "m3/pragma.puml",
        "@startuml\n!pragma layout %lower(\"ELK\")\ncomponent A\n@enduml\n",
    );
    let mut options = InputOptions::default();
    options.permissions.functions_and_expressions = true;
    let block = Document::scan(&source)
        .expand_with_options(0, &resolver, options)
        .unwrap()
        .analyze();
    assert!(block.engine_request().is_none());
    assert_eq!(block.model::<Structural>().unwrap().elements().len(), 1);
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, DiagnosticKind::Unsupported);
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("!pragma layout %lower(\"ELK\")")
    );
}
