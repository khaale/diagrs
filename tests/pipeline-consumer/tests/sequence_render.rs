#![cfg(feature = "sequence-render")]

use std::{
    io::Cursor,
    sync::{Arc, Mutex},
};

use diagrs::{
    graphics::{
        ExportOptions, Font, LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions,
        LayoutOutput, OccurrenceId, Paint, Point, Rect,
    },
    plantuml::{PlantUml, NOTATION},
    png::Png,
    sequence::{
        presentation::{MeasuredSequence, ModelObject, PlacedSequence, View},
        ActivationId, EventKind, Model, Sequence,
    },
    sequence_layout::SequenceLayout,
    sequence_pipeline,
    svg::Svg,
    Application, Block, Prepared, RenderOptions, SourceFile,
};

const TEOZ: &str = include_str!("../../plantuml-baseline/cases/sequence-teoz-0008/input.puml");
const EXTERNAL: &str = include_str!("../../plantuml-baseline/cases/sequence-external/input.puml");
const ALTERNATIVE: &str = "@startuml
!pragma teoz true
participant Client
participant Service
participant Cache
alt lookup
  Client -> Service ++ : find
  & Service -> Cache : preload
  alt hit
    [-> Service : cached
  else miss
    Service -> Service : read storage
  end
  Service --> Client -- : found
else skip
  Client -> Client : next
end
@enduml
";

type RelationshipSnapshot = (
    Vec<(usize, OccurrenceId, Vec<OccurrenceId>)>,
    Vec<(
        OccurrenceId,
        OccurrenceId,
        OccurrenceId,
        Option<OccurrenceId>,
        usize,
    )>,
);

struct RecordingEngine {
    observations: Arc<Mutex<Vec<RelationshipSnapshot>>>,
    spacing: Option<f64>,
}

impl LayoutEngine<MeasuredSequence, PlacedSequence> for RecordingEngine {
    fn capabilities(&self) -> LayoutCapabilities {
        SequenceLayout.capabilities()
    }

    fn place(
        &self,
        input: &MeasuredSequence,
        mut options: LayoutOptions,
    ) -> Result<LayoutOutput<PlacedSequence>, LayoutIssue> {
        self.observations.lock().unwrap().push((
            input
                .parallel_groups
                .iter()
                .map(|group| (group.id.0, group.branch, group.events.clone()))
                .collect(),
            input
                .activations
                .iter()
                .map(|a| (a.id, a.participant, a.start, a.end, a.depth))
                .collect(),
        ));
        options.node_spacing = self.spacing.or(options.node_spacing);
        SequenceLayout.place(input, options)
    }
}

fn app(observations: Option<Arc<Mutex<Vec<RelationshipSnapshot>>>>) -> Application {
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    let mut pipeline = sequence_pipeline(font);
    if let Some(observations) = observations {
        for (name, spacing) in [("sequence", None), ("spaced", Some(180.0))] {
            pipeline.register_engine(
                name,
                RecordingEngine {
                    observations: Arc::clone(&observations),
                    spacing,
                },
            );
        }
    }
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    app.register_family::<Sequence>().unwrap();
    app.register_pipeline(pipeline).unwrap();
    app.register_exporter("svg", Svg);
    app.register_exporter("png", Png::default());
    app
}

fn block(app: &Application, text: &str) -> (SourceFile, Block) {
    let source = SourceFile::new("placement.puml", text);
    let mut blocks = app.analyze(NOTATION, &source).unwrap();
    let block = blocks.pop().unwrap();
    assert!(block.validate_strict().is_ok(), "{:?}", block.diagnostics());
    (source, block)
}

fn view(prepared: &Prepared) -> &View {
    prepared.view().unwrap()
}

fn placement(prepared: &Prepared) -> &PlacedSequence {
    prepared.placement().unwrap()
}

fn contains(bounds: Rect, point: Point) -> bool {
    point.x >= bounds.origin.x
        && point.y >= bounds.origin.y
        && point.x <= bounds.origin.x + bounds.size.width
        && point.y <= bounds.origin.y + bounds.size.height
}

fn png_pixels(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width, info.height, pixels)
}

#[test]
fn fragments_enclose_parallel_events_and_activation_and_export_placed_text() {
    let app = app(None);
    let (source, block) = block(&app, ALTERNATIVE);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    assert_eq!(prepared.engine, "sequence");
    let view = view(&prepared);
    let placement = placement(&prepared);
    let model = block.model::<Sequence>().unwrap();
    let (fragment_id, fragment) = model.events_in(Model::ROOT).next().unwrap();
    let EventKind::Alternative(alternative) = &fragment.kind else {
        panic!("expected an alternative")
    };
    let frame = placement.fragments[&view.event_id(fragment_id)];
    let [first, second] = alternative.branches.as_slice() else {
        panic!("expected two branches")
    };
    let first_branch = &placement.branches[&view.branch_id(*first)];
    let second_branch = &placement.branches[&view.branch_id(*second)];
    let group = &model.parallel_groups[0];
    assert_eq!(group.branch, *first);
    let ids: Vec<_> = group.events.iter().map(|&id| view.event_id(id)).collect();
    let row = placement.event_rows[&ids[0]];
    assert_eq!(row, placement.event_rows[&ids[1]]);
    for id in ids {
        let placed = &placement.messages[&id];
        for &point in &placed.route {
            assert!(contains(frame, point));
            assert!(contains(first_branch.bounds, point));
            assert!(!contains(second_branch.bounds, point));
        }
        assert!(contains(first_branch.bounds, placed.label.unwrap()));
    }
    for (id, event) in model.events_in(*first) {
        if let EventKind::Alternative(nested) = &event.kind {
            let nested_frame = placement.fragments[&view.event_id(id)];
            assert!(contains(first_branch.bounds, nested_frame.origin));
            assert!(nested_frame.size.width < frame.size.width);
            for &branch in &nested.branches {
                let bounds = placement.branches[&view.branch_id(branch)].bounds;
                for (id, _, _) in model.messages_in(branch) {
                    for &point in &placement.messages[&view.event_id(id)].route {
                        assert!(contains(bounds, point));
                        assert!(contains(nested_frame, point));
                    }
                }
            }
        }
    }

    let activation = &model.activations[0];
    let bar_id = view.activation_id(ActivationId(0));
    let bar = placement.activations[&bar_id];
    assert_eq!(bar.origin.y, row);
    let end_row = placement.event_rows[&view.event_id(activation.end.unwrap())];
    assert!((bar.origin.y + bar.size.height - end_row).abs() < 1e-9);
    assert!(contains(first_branch.bounds, bar.origin));
    let (object, origin) = view.association(bar_id).unwrap();
    assert_eq!(object, ModelObject::Activation(ActivationId(0)));
    assert_eq!(
        source.slice(origin.location()),
        Some("Client -> Service ++ : find")
    );
    assert!(prepared
        .scene
        .items
        .iter()
        .any(|item| item.occurrence == Some(bar_id)
            && matches!(item.paint, Paint::Box { bounds, .. } if bounds == bar)));

    let (label_at, label) = prepared
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Text { origin, text, .. } if text.lines[0].text == "find" => {
                Some((*origin, text))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(
        Some(label_at),
        placement.messages[&view.event_id(activation.start)].label
    );
    let svg = app
        .export(&prepared.scene, "svg", &ExportOptions::default())
        .unwrap();
    let svg = roxmltree::Document::parse(std::str::from_utf8(&svg.bytes).unwrap()).unwrap();
    let title = svg
        .descendants()
        .find(|node| node.has_tag_name("title") && node.text() == Some("find"))
        .unwrap();
    let transform = format!("translate({} {})", label_at.x, label_at.y);
    assert_eq!(
        title
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .attribute("transform"),
        Some(transform.as_str())
    );
    assert!(svg.descendants().any(|node| node.has_tag_name("rect")
        && node.attribute("height") == Some(bar.size.height.to_string().as_str())
        && node.attribute("width") == Some(bar.size.width.to_string().as_str())));

    let png = app
        .export(&prepared.scene, "png", &ExportOptions::default())
        .unwrap();
    let (width, height, pixels) = png_pixels(&png.bytes);
    assert_eq!(width, placement.size.width.ceil() as u32);
    assert_eq!(height, placement.size.height.ceil() as u32);
    let pixel = |x: u32, y: u32| &pixels[(y * width + x) as usize * 4..][..4];
    let middle_bar_x = (bar.origin.x + bar.size.width / 2.0) as u32;
    assert_eq!(
        pixel(middle_bar_x, bar.origin.y as u32 + 4),
        &[174, 218, 227, 255]
    );
    assert!(
        (label_at.y as u32..(label_at.y + label.size.height).ceil() as u32).any(|y| (label_at.x
            as u32
            ..(label_at.x + label.size.width).ceil() as u32)
            .any(|x| pixel(x, y) == [30, 42, 57, 255]))
    );
}

#[test]
fn external_routes_stay_outside_the_single_lifeline() {
    let app = app(None);
    let (_, block) = block(&app, EXTERNAL);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let model = block.model::<Sequence>().unwrap();
    let placement = placement(&prepared);
    assert_eq!(placement.participants.len(), 1);
    let lifeline = placement.participants.values().next().unwrap().lifeline[0].x;
    let route = |index| {
        let (id, _, _) = model.messages_in(Model::ROOT).nth(index).unwrap();
        &placement.messages[&view(&prepared).event_id(id)].route
    };
    assert!(route(0)[0].x < lifeline && route(0)[1].x == lifeline);
    assert!(route(3)[0].x == lifeline && route(3)[1].x > lifeline);
    assert!(route(4)[0].x == lifeline && route(4)[1].x < lifeline);
    assert!(route(5)[0].x > lifeline && route(5)[1].x == lifeline);
    assert_eq!(route(1).len(), 4);
}

#[test]
fn upstream_teoz_relationships_survive_one_call_engine_replacement() {
    let observations = Arc::default();
    let app = app(Some(Arc::clone(&observations)));
    let (_, block) = block(&app, TEOZ);
    let default = app.prepare(&block, RenderOptions::default()).unwrap();
    let overridden = app
        .prepare(
            &block,
            RenderOptions {
                engine: Some("spaced"),
                ..RenderOptions::default()
            },
        )
        .unwrap();
    let again = app.prepare(&block, RenderOptions::default()).unwrap();
    assert_eq!(
        (&*default.engine, &*overridden.engine, &*again.engine),
        ("sequence", "spaced", "sequence")
    );

    let model = block.model::<Sequence>().unwrap();
    let view = view(&default);
    let expected_groups: Vec<_> = model
        .parallel_groups
        .iter()
        .enumerate()
        .map(|(index, group)| {
            (
                index,
                view.branch_id(group.branch),
                group.events.iter().map(|&id| view.event_id(id)).collect(),
            )
        })
        .collect();
    let expected_activations: Vec<_> = model
        .activations
        .iter()
        .enumerate()
        .map(|(index, a)| {
            (
                view.activation_id(ActivationId(index)),
                view.participant_id(a.participant),
                view.event_id(a.start),
                a.end.map(|id| view.event_id(id)),
                a.depth,
            )
        })
        .collect();
    let received = observations.lock().unwrap();
    assert_eq!(received.len(), 3);
    assert!(received
        .iter()
        .all(|(groups, activations)| groups == &expected_groups
            && activations == &expected_activations));
    assert_eq!(received[0].0.len(), 2);
    assert_eq!(received[0].1.len(), 3);

    let base = placement(&default);
    let alternate = placement(&overridden);
    assert!(alternate.size.width > base.size.width);
    assert_eq!(placement(&again).size, base.size);
    for (_, _, group) in &received[0].0 {
        assert_eq!(group.len(), 3);
        for id in group {
            assert_eq!(base.event_rows[id], base.event_rows[&group[0]]);
            assert_eq!(alternate.event_rows[id], alternate.event_rows[&group[0]]);
            assert_eq!(
                placement(&again).messages[id].route,
                base.messages[id].route
            );
        }
    }
    for format in ["svg", "png"] {
        let baseline = app
            .export(&default.scene, format, &ExportOptions::default())
            .unwrap();
        let other = app
            .export(&overridden.scene, format, &ExportOptions::default())
            .unwrap();
        let restored = app
            .export(&again.scene, format, &ExportOptions::default())
            .unwrap();
        assert_eq!(baseline.media_type, other.media_type);
        assert_ne!(baseline.bytes, other.bytes);
        assert_eq!(baseline.bytes, restored.bytes);
    }
}

#[test]
fn activation_between_parallel_messages_uses_the_shared_row() {
    let app = app(None);
    let (_, block) = block(
        &app,
        "@startuml\n!pragma teoz true\nA -> B : one\nactivate C\n& C -> D -- : two\n@enduml\n",
    );
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let model = block.model::<Sequence>().unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let group = &model.parallel_groups[0];
    let row = layout.event_rows[&view.event_id(group.events[0])];
    let activation = &model.activations[0];
    assert_eq!(layout.event_rows[&view.event_id(activation.start)], row);
    assert_eq!(
        layout.event_rows[&view.event_id(activation.end.unwrap())],
        row
    );
    assert_eq!(
        layout.activations[&view.activation_id(ActivationId(0))]
            .origin
            .y,
        row
    );
}

#[test]
fn an_unrelated_activation_row_does_not_move_a_later_event_backwards() {
    let app = app(None);
    let (_, block) = block(
        &app,
        "@startuml\nA -> B\nactivate C\nactivate B\nB -> A\n@enduml\n",
    );
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let model = block.model::<Sequence>().unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let rows: Vec<_> = model
        .events_in(Model::ROOT)
        .map(|(id, _)| layout.event_rows[&view.event_id(id)])
        .collect();
    assert!(rows[0] < rows[1]);
    assert_eq!(rows[1], rows[2]);
    assert!(rows[2] < rows[3]);
}

#[test]
fn pipeline_opt_frame_encloses_only_its_warning() {
    let app = app(None);
    let (_, block) = block(
        &app,
        include_str!("../../plantuml-baseline/cases/project-puml-pipeline/input.puml"),
    );
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let model = block.model::<Sequence>().unwrap();
    let root: Vec<_> = model.events_in(Model::ROOT).collect();
    let index = root
        .iter()
        .position(|(_, event)| matches!(event.kind, EventKind::Optional(_)))
        .unwrap();
    let (opt, event) = root[index];
    let EventKind::Optional(fragment) = &event.kind else {
        unreachable!()
    };
    let [branch] = fragment.branches.as_slice() else {
        panic!("expected one opt branch")
    };
    let (warning, message, _) = model.messages_in(*branch).next().unwrap();
    assert_eq!(message.label.as_deref(), Some("Diagnostic(Warning)"));
    let view = view(&prepared);
    let layout = placement(&prepared);
    let id = view.event_id(opt);
    let bounds = layout.fragments[&id];
    for point in &layout.messages[&view.event_id(warning)].route {
        assert!(contains(bounds, *point));
    }
    assert!(bounds.origin.y > layout.event_rows[&view.event_id(root[index - 1].0)]);
    assert!(
        bounds.origin.y + bounds.size.height < layout.event_rows[&view.event_id(root[index + 1].0)]
    );
    assert!(prepared
        .scene
        .items
        .iter()
        .any(|item| item.occurrence == Some(id)
            && matches!(item.paint, Paint::Box { bounds: painted, .. } if painted == bounds)));
    let svg = app
        .export(&prepared.scene, "svg", &ExportOptions::default())
        .unwrap();
    let svg = std::str::from_utf8(&svg.bytes).unwrap();
    assert!(svg.contains("<title>opt [parse warnings present]</title>"));
    assert!(svg.contains("<title>Diagnostic(Warning)</title>"));
}

#[test]
fn visible_stereotypes_are_measured_inside_participant_headers() {
    let app = app(None);
    for (visibility, expected) in [
        ("", vec!["«critical»", "Billing service"]),
        ("hide stereotype", vec!["Billing service"]),
        (
            "hide stereotype\nshow stereotype",
            vec!["«critical»", "Billing service"],
        ),
    ] {
        let (_, block) = block(&app, &format!("@startuml\nparticipant \"Billing service\" as Billing <<critical>>\n{visibility}\nBilling -> Ledger : post\n@enduml\n"));
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let model = block.model::<Sequence>().unwrap();
        let (id, participant) = model.participants().next().unwrap();
        assert_eq!(participant.name, "Billing service");
        let id = view(&prepared).participant_id(id);
        let header = placement(&prepared).participants[&id].header;
        let (at, label) = prepared
            .scene
            .items
            .iter()
            .find_map(|item| {
                if item.occurrence == Some(id) {
                    if let Paint::Text { origin, text, .. } = &item.paint {
                        return Some((*origin, text));
                    }
                }
                None
            })
            .unwrap();
        assert_eq!(
            label
                .lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(contains(header, at));
        assert!(contains(
            header,
            at.offset(Point {
                x: label.size.width,
                y: label.size.height
            })
        ));
    }
}

#[test]
fn quoted_stereotype_selector_preserves_named_participant_visibility() {
    let app = app(None);
    let (_, block) = block(&app, "@startuml\nparticipant stereotype\nparticipant Billing <<critical>>\nBilling -> stereotype\nhide \"stereotype\"\n@enduml\n");
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let svg = app
        .export(&prepared.scene, "svg", &ExportOptions::default())
        .unwrap();
    let svg = std::str::from_utf8(&svg.bytes).unwrap();
    assert!(svg.contains("<title>«critical»</title>"));
    assert!(!svg.contains("<title>stereotype</title>"));
}

fn check_self_label(
    prepared: &Prepared,
    event: diagrs::sequence::EventId,
    expected_lines: usize,
    expected_live_bars: usize,
) {
    let id = view(prepared).event_id(event);
    let bounds = |item: &diagrs::graphics::Item| match item.paint {
        Paint::Box { bounds, .. } if item.occurrence == Some(id) => Some(bounds),
        _ => None,
    };
    let backing = prepared.scene.items.iter().find_map(bounds).unwrap();
    let (origin, label) = prepared
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Text { origin, text, .. } if item.occurrence == Some(id) => {
                Some((*origin, text))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(label.lines.len(), expected_lines);
    assert!(contains(backing, origin));
    assert!(contains(
        backing,
        origin.offset(Point {
            x: label.size.width,
            y: label.size.height,
        })
    ));

    let layout = placement(prepared);
    let overlapping = layout.activations.values().filter(|bar| {
        let bottom = bar.origin.y + bar.size.height;
        bar.origin.y <= backing.origin.y + backing.size.height && bottom >= backing.origin.y
    });
    let mut count = 0;
    for bar in overlapping {
        let clearance = backing.origin.x - (bar.origin.x + bar.size.width);
        assert!(
            clearance >= 6.0 - 1e-9,
            "backing clearance {clearance} for {event:?}"
        );
        count += 1;
    }
    assert_eq!(count, expected_live_bars);
    let route = &layout.messages[&id].route;
    assert!(backing.origin.x + backing.size.width < route[1].x);
}

#[test]
fn unchanged_external_self_labels_clear_live_bars_and_preserve_attachments() {
    let app = app(None);
    let (_, block) = block(&app, EXTERNAL);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let model = block.model::<Sequence>().unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    for (index, activation) in model.activations.iter().enumerate() {
        let bounds = layout.activations[&view.activation_id(ActivationId(index))];
        assert_eq!(
            bounds.origin.y,
            layout.event_rows[&view.event_id(activation.start)]
        );
        let end = activation.end.unwrap();
        assert!(
            (bounds.origin.y + bounds.size.height - layout.event_rows[&view.event_id(end)]).abs()
                < 1e-9
        );
    }
    let right = |index| {
        let bounds = layout.activations[&view.activation_id(ActivationId(index))];
        bounds.origin.x + bounds.size.width
    };
    for (index, send, receive, live_bars) in
        [(1, right(0), right(1), 1), (2, right(1), right(0), 2)]
    {
        let (id, _, _) = model.messages_in(Model::ROOT).nth(index).unwrap();
        check_self_label(&prepared, id, 1, live_bars);
        let route = &layout.messages[&view.event_id(id)].route;
        assert_eq!(route[0].x, send);
        assert_eq!(route[3].x, receive);
        assert_eq!(route[0].y, layout.event_rows[&view.event_id(id)]);
    }
}

#[test]
fn wrapped_self_label_clears_three_live_activation_levels_without_reaching_the_next_lifeline() {
    let source = "@startuml
participant Gateway
participant Ledger
[-> Gateway : request
activate Gateway
Gateway -> Gateway ++ : second level
Gateway -> Gateway ++ : third level
Gateway --> Gateway -- : a longer label with several words that spans more than one line
Gateway --> Gateway -- : done
Gateway -> Ledger : reply
@enduml
";
    let app = app(None);
    let (_, block) = block(&app, source);
    let prepared = app
        .prepare(
            &block,
            RenderOptions {
                layout: LayoutOptions {
                    node_spacing: Some(0.0),
                    ..LayoutOptions::default()
                },
                ..RenderOptions::default()
            },
        )
        .unwrap();
    let model = block.model::<Sequence>().unwrap();
    let (event, _, _) = model.messages_in(Model::ROOT).nth(3).unwrap();
    check_self_label(&prepared, event, 2, 3);
    let view = view(&prepared);
    let layout = placement(&prepared);
    let route = &layout.messages[&view.event_id(event)].route;
    let (ledger, _) = model.participants().nth(1).unwrap();
    assert!(route[1].x < layout.participants[&view.participant_id(ledger)].lifeline[0].x);
}
