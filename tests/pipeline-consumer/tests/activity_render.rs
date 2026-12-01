#![cfg(feature = "activity-render")]

use diagrs::{
    activity::{
        presentation::{Measured, Placement, View},
        Activity, NodeKind,
    },
    activity_layout::ActivityLayout,
    activity_pipeline,
    graphics::{Font, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, Paint, Point, Rect},
    plantuml::{PlantUml, NOTATION},
    Application, Completeness, RenderOptions, SourceFile,
};

const STYLED: &str = include_str!("../../plantuml-baseline/cases/activity-style/input.puml");
const EQUIVALENT: &str = include_str!("../../plantuml-baseline/cases/activity-flow/input.puml");
const PARTIAL: &str = include_str!("../../plantuml-baseline/cases/m8-mixed/input.puml");

struct WideLayout;

impl LayoutEngine<Measured, Placement> for WideLayout {
    fn place(
        &self,
        measured: &Measured,
        _: LayoutOptions,
    ) -> Result<LayoutOutput<Placement>, LayoutIssue> {
        ActivityLayout.place(
            measured,
            LayoutOptions {
                node_spacing: Some(60.0),
                rank_spacing: Some(40.0),
            },
        )
    }
}

fn app() -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut pipeline = activity_pipeline(font);
    pipeline.register_engine("wide", WideLayout);
    app.register_pipeline(pipeline).unwrap();
    app
}

fn center_x(bounds: Rect) -> f64 {
    bounds.origin.x + bounds.size.width / 2.0
}

fn touches(bounds: Rect, point: Point) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 0.001;
    let centered = near(point.x, center_x(bounds));
    let middle = near(point.y, bounds.origin.y + bounds.size.height / 2.0);
    (centered
        && (near(point.y, bounds.origin.y) || near(point.y, bounds.origin.y + bounds.size.height)))
        || (middle
            && (near(point.x, bounds.origin.x)
                || near(point.x, bounds.origin.x + bounds.size.width)))
}

#[test]
fn styled_graph_uses_boundary_ports_and_resolves_scene_items_to_sources() {
    let app = app();
    let source = SourceFile::new("activity-style.puml", STYLED);
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let model = block.model::<Activity>().unwrap();

    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let view = prepared.view::<View>().unwrap();
    let geometry = prepared.placement::<Placement>().unwrap();
    assert_eq!((geometry.nodes.len(), geometry.flows.len()), (7, 7));
    assert!(matches!(model.nodes[2].kind, NodeKind::Decision(_)));
    assert!(matches!(model.nodes[5].kind, NodeKind::Merge));
    for (index, edge) in model.flows.iter().enumerate() {
        let id = view.flow_occurrence(index);
        let placement = &geometry.flows[&id];
        let from = geometry.nodes[&view.node_occurrence(edge.from)].bounds;
        let to = geometry.nodes[&view.node_occurrence(edge.to)].bounds;
        assert!(touches(from, placement.route[0]));
        assert!(touches(to, *placement.route.last().unwrap()));
        assert!(placement.route.windows(2).all(|pair| {
            pair[0] != pair[1] && (pair[0].x == pair[1].x || pair[0].y == pair[1].y)
        }));
        assert_eq!(placement.label.is_some(), edge.label.is_some());
        assert_eq!(view.origin(id).unwrap().location(), edge.origin.location());
    }
    let [yes, no] = [2, 3].map(|i| &geometry.flows[&view.flow_occurrence(i)]);
    assert!(yes.label.unwrap().x < no.label.unwrap().x);
    let [left, right] = [4, 5].map(|i| geometry.flows[&view.flow_occurrence(i)].route.last());
    assert_ne!(left, right);

    for item in &prepared.scene.items {
        let Some(id) = item.occurrence else { continue };
        assert!(source.slice(view.origin(id).unwrap().location()).is_some());
        if let (Paint::Text { text, .. }, Some((_, flow))) = (&item.paint, view.flow(id)) {
            let origin = flow.label_origin.as_ref().unwrap();
            assert!(source
                .slice(origin.location())
                .unwrap()
                .contains(&text.lines[0].text));
        }
    }

    let wider = app
        .prepare(
            block,
            RenderOptions {
                engine: Some("wide"),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(wider.engine, "wide");
    assert!(wider.scene.size.width > prepared.scene.size.width);
    assert!(wider.scene.size.height > prepared.scene.size.height);
    assert_eq!(
        wider
            .scene
            .items
            .iter()
            .map(|item| item.occurrence)
            .collect::<Vec<_>>(),
        prepared
            .scene
            .items
            .iter()
            .map(|item| item.occurrence)
            .collect::<Vec<_>>(),
    );
}

#[test]
fn equivalent_syntax_uses_shared_geometry_and_partial_input_retains_diagnostics() {
    let app = app();
    let source = SourceFile::new("equivalent.puml", EQUIVALENT);
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let mut rendered = blocks.iter().map(|block| {
        block.validate_strict().unwrap();
        app.render(block, None, &diagrs::svg::Svg).unwrap()
    });
    let [modern, legacy] = [rendered.next().unwrap(), rendered.next().unwrap()];
    assert_eq!(modern.artifact.bytes, legacy.artifact.bytes);
    for (rendered, action) in [(&modern, ":Review;"), (&legacy, "(*) --> \"Review\"")] {
        let view = rendered.view::<View>().unwrap();
        let id = view.node_occurrence(diagrs::activity::NodeId(1));
        assert_eq!(
            source.slice(view.origin(id).unwrap().location()),
            Some(action)
        );
    }

    let partial = SourceFile::new("partial.puml", PARTIAL);
    let blocks = app.analyze(NOTATION, &partial).unwrap();
    let block = &blocks[1];
    assert_eq!(block.completeness(), Completeness::Partial);
    assert!(block.diagnostics().iter().any(|diagnostic| {
        diagnostic
            .source
            .as_ref()
            .and_then(|span| partial.slice(span))
            == Some("fork")
    }));
    let preview = app.render(block, None, &diagrs::svg::Svg).unwrap();
    assert_eq!(preview.completeness, Completeness::Partial);
    assert!(std::str::from_utf8(&preview.artifact.bytes)
        .unwrap()
        .contains("Before"));
}

#[test]
fn empty_branches_have_distinct_routes_and_guard_positions() {
    let app = app();
    let source = SourceFile::new(
        "empty.puml",
        "@startuml\nstart\nif (ready?) then (yes)\nelse (no)\nendif\nstop\n@enduml",
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let view = prepared.view::<View>().unwrap();
    let placement = prepared.placement::<Placement>().unwrap();
    let [yes, no] = [1, 2].map(|i| &placement.flows[&view.flow_occurrence(i)]);
    assert_ne!(yes.route.first(), no.route.first());
    assert_ne!(yes.route.last(), no.route.last());
    assert!(yes.label.unwrap().x < no.label.unwrap().x);
}

#[test]
fn legacy_branches_to_the_same_action_retain_both_guards() {
    let app = app();
    let source = SourceFile::new(
        "legacy.puml",
        concat!(
            "@startuml\n(*) --> \"Review\"\nif \"ready?\" then\n",
            "-->[yes] \"Record\"\nelse\n-->[no] \"Record\"\nendif\n--> (*)\n@enduml",
        ),
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let view = prepared.view::<View>().unwrap();
    let placement = prepared.placement::<Placement>().unwrap();
    let [yes, no] = [2, 3].map(|i| &placement.flows[&view.flow_occurrence(i)]);
    assert_ne!(yes.route.first(), no.route.first());
    assert_ne!(yes.route.last(), no.route.last());
    assert!(yes.label.unwrap().x < no.label.unwrap().x);
}

#[test]
fn legacy_returning_branch_preserves_authored_exit_order() {
    let app = app();
    let source = SourceFile::new(
        "return.puml",
        concat!(
            "@startuml\n(*) --> \"Review\"\nif \"done?\" then\n",
            "-->[retry] \"Review\"\nelse\n-->[finish] \"Ship\"\nendif\n--> (*)\n@enduml",
        ),
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    block.validate_strict().unwrap();
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let view = prepared.view::<View>().unwrap();
    let placement = prepared.placement::<Placement>().unwrap();
    let flows = |label| {
        let (index, flow) = view
            .model
            .flows
            .iter()
            .enumerate()
            .find(|(_, flow)| flow.label.as_deref() == Some(label))
            .unwrap();
        (&placement.flows[&view.flow_occurrence(index)], flow)
    };
    let (retry, returning) = flows("retry");
    let (finish, _) = flows("finish");
    assert!(retry.route[0].x < finish.route[0].x);
    assert!(retry.label.unwrap().x < finish.label.unwrap().x);
    assert!(retry.label.unwrap().x >= 0.0);
    let review = placement.nodes[&view.node_occurrence(returning.to)].bounds;
    assert_eq!(retry.route.last().unwrap().x, review.origin.x);
}
