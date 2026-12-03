#![cfg(all(feature = "uml-render", feature = "sequence-render"))]

use diagrs::{
    compound_uml_pipeline,
    elk::Elk,
    graphics::{Font, Paint, PathCommand, Point, Presenter, Rect},
    plantuml, sequence_pipeline,
    structural::{
        presentation::{
            uml::{ClassObject, CompoundPresenter, Diagram, GraphObject},
            PlacedGraph,
        },
        uml::{
            class::Class,
            use_case::{self, UseCase},
        },
    },
    structural_pipeline,
    svg::Svg,
    Application, Prepared, RenderOptions, Rendered, SourceFile,
};

const CHECKOUT: &str = include_str!("../../plantuml-baseline/cases/m7p-use-case/input.puml");
const SELECTORS: &str = include_str!("../fixtures/visibility/selectors.puml");
const NESTED: &str = include_str!("../fixtures/visibility/nested.puml");
const BOXES: &str = include_str!("../fixtures/visibility/boxes.puml");
const METHODS: &str = include_str!("../fixtures/visibility/methods.puml");

fn font() -> Font {
    Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap()
}

fn app() -> Application {
    let font = font();
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    app.register_pipeline(structural_pipeline(font.clone()))
        .unwrap();
    app.register_pipeline(sequence_pipeline(font.clone()))
        .unwrap();
    app.register_uml_renderers(&font).unwrap();
    app
}

fn labels(rendered: &Rendered) -> Vec<String> {
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    roxmltree::Document::parse(svg)
        .unwrap()
        .descendants()
        .filter(|node| node.has_tag_name("title"))
        .filter_map(|node| node.text().map(str::to_owned))
        .collect()
}

#[test]
fn class_method_visibility_filters_rows_and_keeps_inspection_origins() {
    use diagrs::{
        inspection::{origin, InspectionVersion, InspectionView},
        structural::uml::class::MemberKind,
    };

    let app = app();
    let source = SourceFile::new("methods.puml", METHODS);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 7);
    let inspection = app
        .inspect_versioned(
            plantuml::NOTATION,
            &source,
            InspectionView::Model,
            InspectionVersion::V2,
        )
        .unwrap();
    for (index, shown, hidden) in [
        (
            0,
            &[
                "endpoint : String",
                "entries : Integer",
                "«api»",
                "«storage»",
            ][..],
            &["dispatch()", "reconcile()"][..],
        ),
        (
            1,
            &[
                "endpoint : String",
                "entries : Integer",
                "«api»",
                "«storage»",
                "reconcile()",
            ][..],
            &["dispatch()"][..],
        ),
        (
            2,
            &[
                "endpoint : String",
                "entries : Integer",
                "«api»",
                "reconcile()",
            ][..],
            &["dispatch()", "«storage»"][..],
        ),
        (
            3,
            &["endpoint : String", "«api»", "service()", "reconcile()"][..],
            &["dispatch()", "internal()"][..],
        ),
        (5, &["dispatch()"][..], &[][..]),
        (
            6,
            &["reconcile()", "connect()", "iterate()", "key : String"][..],
            &["dispatch()", "inspect()"][..],
        ),
    ] {
        let block = &blocks[index];
        block.validate_strict().unwrap();
        let visible = labels(&app.render(block, None, &Svg).unwrap());
        for (expected, should_show) in [(shown, true), (hidden, false)] {
            for label in expected {
                assert_eq!(
                    visible.iter().any(|text| text.ends_with(label)),
                    should_show,
                    "block {index}: {label:?} in {visible:?}",
                );
            }
        }

        let model = block.model::<Class>().unwrap();
        let payload = &inspection.blocks[index].block.data.as_ref().unwrap()["payload"];
        let methods: Vec<_> = model
            .members()
            .iter()
            .filter(|member| member.kind == MemberKind::Operation)
            .collect();
        assert_eq!(methods.len(), [2, 2, 2, 4, 0, 1, 5][index]);
        let projected: Vec<_> = payload["members"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|fact| fact["kind"] == "operation")
            .collect();
        assert_eq!(projected.len(), methods.len());
        for (method, fact) in methods.into_iter().zip(projected) {
            assert_eq!(fact["name"], method.name);
            assert_eq!(fact["id"], method.id.index());
            assert_eq!(fact["owner"], method.owner.index());
            assert_eq!(fact["origin"], origin(&method.origin));
            let declaration = source.slice(method.origin.location()).unwrap();
            assert_eq!(declaration.trim(), format!("+ {}()", method.name));
        }
    }

    assert!(blocks[4].validate_strict().is_err());
    assert!(blocks[4].diagnostics().iter().any(|diagnostic| {
        diagnostic.message == "Unsupported Class method portion selector"
            && diagnostic
                .source
                .as_ref()
                .and_then(|location| source.slice(location))
                == Some("hide Gate* methods")
    }));
}

#[test]
fn selective_visibility_preserves_the_semantic_inventory_and_authored_labels() {
    use diagrs::structural::Structural;
    let app = app();
    let source = SourceFile::new("selectors.puml", SELECTORS);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 5);
    for (block, shown, hidden) in [
        (
            &blocks[0],
            &["Visible Service", "Visible Store", "«stable»"][..],
            &["Hidden Service", "Unused Service", "«local»"][..],
        ),
        (
            &blocks[1],
            &["Public Card", "Golden Card", "«api»"][..],
            &["Draft Card", "«internal»", "«recorded»"][..],
        ),
        (
            &blocks[2],
            &[
                "First",
                "Second",
                "Other",
                "«reviewed»",
                "«linked»",
                "«pending»",
                "«scheduled»",
            ][..],
            &["«spare»"][..],
        ),
        (
            &blocks[3],
            &["Compute Box", "Active File", "«runtime»"][..],
            &["Unused File", "«binary»"][..],
        ),
        (
            &blocks[4],
            &["Ready", "Waiting"][..],
            &["Ignored", "«signal»"][..],
        ),
    ] {
        block.validate_strict().unwrap();
        let present = labels(&app.render(block, None, &Svg).unwrap());
        for label in shown {
            assert!(
                present.iter().any(|text| text == label),
                "{label:?} missing in {present:?}"
            );
        }
        for label in hidden {
            assert!(
                !present.iter().any(|text| text == label),
                "{label:?} remains in {present:?}"
            );
        }
        if std::ptr::eq(block, &blocks[2]) {
            assert_eq!(
                present
                    .iter()
                    .filter(|label| *label == "«reviewed»")
                    .count(),
                1
            );
        }
    }

    let model = blocks[0].model::<Structural>().unwrap();
    let hidden = model
        .elements()
        .iter()
        .find(|element| element.alias.as_deref() == Some("H"))
        .unwrap();
    assert_eq!(
        source.slice(hidden.origin.location()),
        Some("component \"Hidden Service\" as H <<local>>")
    );
    assert_eq!(hidden.roles, ["local"]);
    assert!(model.relations().iter().any(|edge| edge.from == hidden.id));
    let class = blocks[1].model::<Class>().unwrap();
    let draft = class
        .graph()
        .elements()
        .iter()
        .find(|element| element.alias.as_deref() == Some("Draft"))
        .unwrap();
    assert_eq!(
        source.slice(draft.origin.location()),
        Some("class \"Draft Card\" as Draft <<internal>>")
    );
    assert!(class
        .graph()
        .relations()
        .iter()
        .any(|edge| edge.from == draft.id));

    use diagrs::inspection::{origin, InspectionVersion, InspectionView, ProjectionOutcome};
    let inspection = app
        .inspect_versioned(
            plantuml::NOTATION,
            &source,
            InspectionView::Model,
            InspectionVersion::V2,
        )
        .unwrap();
    let data = &inspection.blocks[1].block.data.as_ref().unwrap()["payload"];
    let item = data["elements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["alias"] == "Draft")
        .unwrap();
    assert_eq!(item["origin"], origin(&draft.origin));
    assert!(data["relations"]
        .as_array()
        .unwrap()
        .iter()
        .any(|edge| edge["from"] == item["id"]));
    for source in [source, SourceFile::new("nested.puml", NESTED)] {
        let syntax = app
            .inspect_versioned(
                plantuml::NOTATION,
                &source,
                InspectionView::Ast,
                InspectionVersion::V2,
            )
            .unwrap();
        for block in syntax.blocks {
            assert!(
                matches!(block.projection, Some(ProjectionOutcome::Available { .. })),
                "{:?}",
                block.projection
            );
        }
    }
}

fn contains(bounds: Rect, point: Point) -> bool {
    // Graphviz rounds node geometry and spline endpoints at different precisions.
    const EPS: f64 = 0.8;
    (bounds.origin.x - EPS..=bounds.origin.x + bounds.size.width + EPS).contains(&point.x)
        && (bounds.origin.y - EPS..=bounds.origin.y + bounds.size.height + EPS).contains(&point.y)
}

fn encloses(outer: Rect, inner: Rect) -> bool {
    contains(outer, inner.origin)
        && contains(
            outer,
            Point {
                x: inner.origin.x + inner.size.width,
                y: inner.origin.y + inner.size.height,
            },
        )
}

#[test]
fn nested_together_preserves_containment_and_routed_identity() {
    let app = app();
    let source = SourceFile::new("nested.puml", NESTED);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let [block] = blocks.as_slice() else {
        panic!("expected one block")
    };
    block.validate_strict().unwrap();
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let view = prepared.view::<Diagram<ClassObject>>().unwrap();
    let placed = prepared.placement::<PlacedGraph>().unwrap();
    let measured = CompoundPresenter::<Class>::new(font()).measure(view);
    let model = block.model::<Class>().unwrap();
    let package = |name| {
        let entity = model
            .packages()
            .iter()
            .find(|package| package.name == name)
            .unwrap();
        placed
            .nodes
            .iter()
            .find(|(&id, _)| view.object(id) == Some(&ClassObject::Package(entity.id)))
            .unwrap()
            .0
    };
    let classifier = |name| {
        let entity = model
            .graph()
            .elements()
            .iter()
            .find(|entity| entity.name == name)
            .unwrap();
        placed
            .nodes
            .iter()
            .find(|(&id, _)| view.object(id) == Some(&ClassObject::Classifier(entity.id)))
            .map(|(&id, _)| id)
    };
    let outer = *package("Outer Group");
    let inner = *package("Inner Group");
    let entry = classifier("Entry Card").unwrap();
    let work = classifier("Work Card").unwrap();
    let exit = classifier("Exit Card").unwrap();
    assert!(classifier("Rest Card").is_none());
    let parent = |id| {
        measured
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap()
            .parent
    };
    let group = parent(entry).unwrap();
    assert_eq!(parent(inner), Some(group));
    assert_eq!(parent(exit), Some(group));
    assert_eq!(parent(group), Some(outer));
    assert_eq!(parent(work), Some(inner));
    assert!(encloses(
        placed.nodes[&outer].bounds,
        placed.nodes[&inner].bounds
    ));
    assert!(encloses(
        placed.nodes[&inner].bounds,
        placed.nodes[&work].bounds
    ));
    assert!(placed.nodes[&work].bounds.origin.y < placed.nodes[&entry].bounds.origin.y);
    assert!(placed.nodes[&exit].bounds.origin.y > placed.nodes[&work].bounds.origin.y);
    let edge = &model.graph().relations()[0];
    let (id, routed) = placed
        .edges
        .iter()
        .find(|(&id, _)| view.object(id) == Some(&ClassObject::Relation(edge.id)))
        .unwrap();
    assert_eq!(
        source.slice(view.origin(*id).unwrap().location()),
        Some("Entry <-up- Work")
    );
    assert!(
        contains(placed.nodes[&work].bounds, routed.route[0]),
        "{:?} misses {:?}",
        routed.route[0],
        placed.nodes[&work].bounds
    );
    assert!(contains(
        placed.nodes[&entry].bounds,
        *routed.route.last().unwrap()
    ));
}

#[test]
fn checkout_placement_keeps_include_and_extend_endpoints() {
    let mut app = Application::new();
    app.register_frontend(plantuml::NOTATION, plantuml::PlantUml::default());
    let mut pipeline = compound_uml_pipeline::<UseCase>(font());
    pipeline.register_engine("override-check", Elk::default());
    pipeline.set_default_engine("elk");
    app.register_pipeline(pipeline).unwrap();

    for (directive, sideways, nested, engine) in [
        ("", false, false, "elk"),
        ("!pragma layout elk", false, false, "elk"),
        ("left to right direction", true, false, "elk"),
        ("!pragma layout elk", false, true, "override-check"),
    ] {
        let input = CHECKOUT.replace("@startuml", &format!("@startuml\n{directive}"));
        let input = if nested {
            input
                .replace(
                    "rectangle \"Checkout system\"",
                    "rectangle \"Outer system\" {\nrectangle \"Checkout system\"",
                )
                .replace("CUSTOMER -- PAY", "}\nCUSTOMER -- PAY")
        } else {
            input
        };
        let source = SourceFile::new("checkout.puml", input);
        let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
        let block = &blocks[0];
        block.validate_strict().unwrap();
        let model = block.model::<UseCase>().unwrap().graph();
        let prepared = app
            .prepare(
                block,
                RenderOptions {
                    engine: (engine != "elk").then_some(engine),
                    ..RenderOptions::default()
                },
            )
            .unwrap();
        assert_eq!(prepared.engine, engine);
        let (view, placed) = checkout_view(&prepared);
        let id = |name| {
            let model_id = model
                .elements()
                .iter()
                .find(|entity| entity.name == name)
                .unwrap()
                .id;
            *placed
                .nodes
                .keys()
                .find(|&&id| view.object(id) == Some(&GraphObject::Element(model_id)))
                .unwrap()
        };
        let axis = |id| {
            let bounds = placed.nodes[&id].bounds;
            if sideways {
                bounds.origin.x + bounds.size.width / 2.0
            } else {
                bounds.origin.y + bounds.size.height / 2.0
            }
        };
        let pay = id("Pay");
        assert!(axis(id("Customer")) < axis(pay));
        let checkout = placed.nodes[&id("Checkout system")].bounds;
        if nested {
            assert!(encloses(placed.nodes[&id("Outer system")].bounds, checkout));
        }
        for child in ["Pay", "Verify card", "Send receipt"] {
            assert!(encloses(checkout, placed.nodes[&id(child)].bounds));
        }
        for (kind, from, to, origin) in [
            (
                use_case::RelationKind::Include,
                "Pay",
                "Verify card",
                "PAY ..> VERIFY : <<include>>",
            ),
            (
                use_case::RelationKind::Extend,
                "Send receipt",
                "Pay",
                "PAY <.. RECEIPT : <<extend>>",
            ),
        ] {
            let edge = model
                .relations()
                .iter()
                .find(|edge| edge.kind == kind)
                .unwrap();
            assert_eq!(model.element(edge.from).unwrap().name, from);
            assert_eq!(model.element(edge.to).unwrap().name, to);
            let (&occurrence, route) = placed
                .edges
                .iter()
                .find(|(&id, _)| view.object(id) == Some(&GraphObject::Relation(edge.id)))
                .unwrap();
            assert_eq!(
                source.slice(view.origin(occurrence).unwrap().location()),
                Some(origin)
            );
            let (from, to) = (id(from), id(to));
            assert!(contains(placed.nodes[&from].bounds, route.route[0]));
            let tip = *route.route.last().unwrap();
            assert!(contains(placed.nodes[&to].bounds, tip));
            assert!(axis(if from == pay { to } else { from }) > axis(pay));
            assert!(prepared.scene.items.iter().any(|item| {
                item.occurrence == Some(occurrence) && matches!(&item.paint,
                    Paint::Path { commands, .. }
                        if matches!(commands.as_slice(), [PathCommand::Move(_), PathCommand::Line(point), PathCommand::Line(_)] if contains(placed.nodes[&to].bounds, *point)))
            }));
        }
    }
}

type CheckoutView = Diagram<GraphObject<use_case::ElementKind, use_case::RelationKind>>;

fn checkout_view(prepared: &Prepared) -> (&CheckoutView, &PlacedGraph) {
    (prepared.view().unwrap(), prepared.placement().unwrap())
}

#[test]
fn sequence_boxes_and_invalid_sibling_keep_source_linked_participants() {
    use diagrs::sequence::{ParticipantId, Presentation, Sequence};

    let app = app();
    let source = SourceFile::new("boxes.puml", BOXES);
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let [valid, invalid] = blocks.as_slice() else {
        panic!("expected two blocks")
    };
    valid.validate_strict().unwrap();
    assert!(invalid.validate_strict().is_err());
    let diagnostic = invalid
        .diagnostics()
        .iter()
        .find_map(|problem| problem.source.as_ref())
        .unwrap();
    assert_eq!(source.slice(diagnostic), Some("hide A"));
    let model = valid.model::<Sequence>().unwrap();
    assert_eq!(model.participants.len(), 4);
    let presentation = valid.presentation::<Presentation>().unwrap();
    assert_eq!(
        presentation.document.groups[0].members,
        [ParticipantId(0), ParticipantId(1)]
    );
    assert_eq!(
        presentation.document.groups[1].members,
        [ParticipantId(2), ParticipantId(3)]
    );
    let visible = labels(&app.render(valid, None, &Svg).unwrap());
    assert_eq!(
        visible,
        ["First Box", "Caller", "B", "Worker", "Task", "Dispatch"]
    );
}

#[test]
fn generated_declarations_share_provenance_and_keep_independent_visibility() {
    use diagrs::plantuml::{InputOptions, InputPermissions};

    let mut app = app();
    let source = SourceFile::new(
        "generated.puml",
        include_str!("../fixtures/visibility/generated.puml"),
    );
    let denied = app.analyze(plantuml::NOTATION, &source).unwrap();
    assert!(denied[0]
        .diagnostics()
        .iter()
        .any(|diagnostic| diagnostic.kind == diagrs::DiagnosticKind::PolicyDenied));

    app.register_frontend(
        plantuml::NOTATION,
        plantuml::PlantUml::with_options(
            |_: &std::path::Path, _: &std::path::Path| None,
            InputOptions {
                permissions: InputPermissions {
                    functions_and_expressions: true,
                    loops: true,
                    ..InputPermissions::default()
                },
                ..InputOptions::default()
            },
        ),
    );
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let entities = block.model::<Class>().unwrap().graph().elements();
    assert_eq!(entities[0].origin, entities[1].origin);
    assert_ne!(entities[0].id, entities[1].id);
    let shown = labels(&app.render(block, None, &Svg).unwrap());
    assert!(shown.contains(&"Card 1".to_owned()));
    assert!(!shown.contains(&"Card 0".to_owned()));
    assert_eq!(
        shown.iter().filter(|label| *label == "«generated»").count(),
        1
    );

    let state = &blocks[1];
    state.validate_strict().unwrap();
    let states = &state.model::<diagrs::state::StateMachine>().unwrap().states;
    assert_eq!(states[0].origin, states[1].origin);
    let shown = labels(&app.render(state, None, &Svg).unwrap());
    assert_eq!(shown, ["S1", "Anchor"]);
}

#[test]
fn visibility_validates_selector_syntax_and_resolves_named_portions_in_source_order() {
    let app = app();
    let source = SourceFile::new(
        "controls.puml",
        include_str!("../fixtures/visibility/controls.puml"),
    );
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let [noted, component_forward, class_forward, qualified, local, bracketed] = blocks.as_slice()
    else {
        panic!("expected six blocks")
    };
    for block in [noted, qualified, local] {
        block.validate_strict().unwrap();
    }
    let noted = labels(&app.render(noted, None, &Svg).unwrap());
    assert!(noted.iter().any(|label| label == "Attached"));
    assert!(noted.iter().any(|label| label == "Memo"));
    assert!(!noted.iter().any(|label| label == "Unlinked"));
    let qualified = labels(&app.render(qualified, None, &Svg).unwrap());
    assert!(qualified.iter().any(|label| label == "Scoped"));
    assert!(qualified.iter().any(|label| label == "«visible»"));
    let local = labels(&app.render(local, None, &Svg).unwrap());
    assert!(local.iter().any(|label| label == "Scoped"));
    assert!(local.iter().any(|label| label == "Outside"));
    assert!(!local
        .iter()
        .any(|label| label == "«visible»" || label == "«outer»"));

    for (block, command) in [
        (component_forward, "hide Later stereotype"),
        (class_forward, "hide Later stereotype"),
        (bracketed, "hide [A] stereotype"),
    ] {
        let diagnostics = block.validate_strict().unwrap_err();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(
            source.slice(diagnostics[0].source.as_ref().unwrap()),
            Some(command)
        );
        assert!(labels(&app.render(block, None, &Svg).unwrap())
            .iter()
            .any(|label| label == "«visible»"));
    }
}

#[test]
fn class_circle_portions_bind_names_and_preserve_located_errors() {
    let app = app();
    let source = SourceFile::new(
        "circles.puml",
        r#"@startuml
hide circles
class "Display" as Alias
class Hidden
show Alias circled
@enduml
@startuml
class Present
hide Missing circle
hide B* circle
hide Later circle
class Later
@enduml
@startuml
package Left {
 class Shared
}
package Right {
 class Shared
}
hide Left.Shared circle
@enduml
"#,
    );
    let blocks = app.analyze(plantuml::NOTATION, &source).unwrap();
    let [aliases, unresolved, qualified] = blocks.as_slice() else {
        panic!("expected three Class blocks");
    };
    for (block, expected) in [(aliases, 1), (qualified, 1)] {
        block.validate_strict().unwrap();
        let visible = labels(&app.render(block, None, &Svg).unwrap());
        assert_eq!(
            visible.iter().filter(|label| *label == "C").count(),
            expected
        );
    }
    let diagnostics = unresolved.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 3);
    for command in ["hide Missing circle", "hide B* circle", "hide Later circle"] {
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .source
                .as_ref()
                .and_then(|location| source.slice(location))
                == Some(command)
        }));
    }
}
