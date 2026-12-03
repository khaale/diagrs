#![cfg(feature = "sequence-render")]

use std::{
    collections::HashSet,
    io::Cursor,
    sync::{Arc, Mutex},
};

use diagrs::{
    graphics::{
        ExportOptions, Font, LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions,
        LayoutOutput, LightTheme, OccurrenceId, Paint, PathCommand, Point, Rect, Size,
    },
    plantuml::{PlantUml, NOTATION},
    png::Png,
    sequence::{
        presentation::{MeasuredSequence, ModelObject, PlacedSequence, View},
        ActivationId, EventKind, Model, ParticipantKind, Sequence,
    },
    sequence_layout::SequenceLayout,
    sequence_pipeline,
    svg::Svg,
    Application, Block, Completeness, Prepared, RenderOptions, SourceFile,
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
        pixel(middle_bar_x, bar.origin.y as u32 + 2),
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
    let bar = placement.activations[&view(&prepared).activation_id(ActivationId(0))];
    assert!(route(0)[0].x < route(0)[1].x && route(0)[1].x == bar.origin.x);
    assert!(route(3)[0].x == bar.origin.x + bar.size.width && route(3)[1].x > route(3)[0].x);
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
fn pipeline_frames_cover_only_the_columns_used_by_each_fragment() {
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
    let mut frames = root.iter().filter_map(|(id, event)| {
        matches!(
            event.kind,
            EventKind::Alternative(_) | EventKind::Optional(_)
        )
        .then(|| layout.fragments[&view.event_id(*id)])
    });
    let lifelines: Vec<_> = layout
        .participants
        .values()
        .map(|p| p.lifeline[0].x)
        .collect();
    for (first, last) in [(0, 2), (1, 3), (0, 3), (0, 4)] {
        let frame = frames.next().unwrap();
        let covered: Vec<_> = lifelines
            .iter()
            .enumerate()
            .filter_map(|(column, &x)| {
                contains(
                    frame,
                    Point {
                        x,
                        y: frame.origin.y,
                    },
                )
                .then_some(column)
            })
            .collect();
        assert_eq!(covered, (first..=last).collect::<Vec<_>>(), "{frame:?}");
    }
    assert!(frames.next().is_none());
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
            && matches!(
                item.paint,
                Paint::StyledPath {
                    fill: None,
                    stroke: Some((_, 1.5)),
                    ..
                }
            )));
    let svg = app
        .export(&prepared.scene, "svg", &ExportOptions::default())
        .unwrap();
    let svg = std::str::from_utf8(&svg.bytes).unwrap();
    assert!(svg.contains("<title>opt</title>"));
    assert!(svg.contains("<title>[parse warnings present]</title>"));
    assert!(svg.contains("<title>Diagnostic(Warning)</title>"));
}

#[test]
fn nested_fragments_fit_notes_loops_rails_and_empty_guards_locally() {
    let source = "@startuml
participant Before
participant Client
participant Gap
participant Service
participant Fallback
participant After
alt work
  Client -> Service ++ : find
  opt local
    Service -> Service : read the storage
    note left of Service : this note belongs inside the operation
  end
  opt an empty branch with a deliberately long condition\\nto measure across authored lines
  end
else alternate
  Service --> Fallback -- : found
end
opt remote
  Service ->] : leave the interaction
end
opt again
  Client -> Gap : continue
end
@enduml
";
    let app = app(None);
    let (_, block) = block(&app, source);
    let prepared = app
        .prepare(
            &block,
            RenderOptions {
                layout: LayoutOptions {
                    node_spacing: Some(110.0),
                    ..LayoutOptions::default()
                },
                ..RenderOptions::default()
            },
        )
        .unwrap();
    let model = block.model::<Sequence>().unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let [outer_event, remote_event, later_event] = model
        .events_in(Model::ROOT)
        .map(|(id, _)| id)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let EventKind::Alternative(outer) = &model.events[outer_event.0].kind else {
        panic!("expected an alternative")
    };
    let inner: Vec<_> = model
        .events_in(outer.branches[0])
        .filter_map(|(id, event)| match &event.kind {
            EventKind::Optional(fragment) => Some((id, fragment.branches[0])),
            _ => None,
        })
        .collect();
    let [(local_id, local_branch), (empty_id, empty_branch)] = inner.as_slice() else {
        panic!("expected two nested options")
    };
    let outer = layout.fragments[&view.event_id(outer_event)];
    let local = layout.fragments[&view.event_id(*local_id)];
    let empty = layout.fragments[&view.event_id(*empty_id)];
    let remote = layout.fragments[&view.event_id(remote_event)];
    let later = layout.fragments[&view.event_id(later_event)];
    let lifelines: Vec<_> = layout
        .participants
        .values()
        .map(|p| p.lifeline[0].x)
        .collect();
    for frame in [outer, local, empty, remote, later] {
        assert!(frame.origin.x > lifelines[0], "{frame:?}, {lifelines:?}");
    }
    for frame in [outer, later] {
        assert!(frame.origin.x < lifelines[1]);
        assert!(
            frame.origin.x + frame.size.width < lifelines[5],
            "{frame:?}, {lifelines:?}"
        );
    }
    assert!(outer.origin.x + outer.size.width > lifelines[4]);
    assert!(local.origin.x + local.size.width < lifelines[4]);
    for nested in [local, empty] {
        assert!(contains(outer, nested.origin));
        assert!(contains(
            outer,
            nested.origin.offset(Point {
                x: nested.size.width,
                y: nested.size.height,
            })
        ));
    }
    for (id, _, _) in model.messages_in(*local_branch) {
        for &point in &layout.messages[&view.event_id(id)].route {
            assert!(contains(local, point));
        }
    }
    let note = prepared
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Path {
                commands,
                fill: Some(diagrs::graphics::Color(255, 249, 218)),
                ..
            } => Some(commands.as_slice()),
            _ => None,
        })
        .expect("folded attached note");
    let [PathCommand::Move(top_left), PathCommand::Line(fold_top), PathCommand::Line(fold_right), PathCommand::Line(bottom_right), PathCommand::Line(bottom_left), PathCommand::Close] =
        note
    else {
        panic!("expected a closed folded outline");
    };
    for &point in [top_left, fold_top, fold_right, bottom_right, bottom_left] {
        assert!(contains(local, point));
    }
    let branch = &layout.branches[&view.branch_id(*empty_branch)];
    let guard = branch.label.unwrap();
    let guard_text = prepared
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Text { origin, text, .. } if *origin == guard => Some(text),
            _ => None,
        })
        .unwrap();
    assert!(guard_text.lines.len() > 1);
    assert!(contains(
        empty,
        guard.offset(Point {
            x: guard_text.size.width,
            y: 0.0
        })
    ));
    let remote_message = layout
        .messages
        .values()
        .find(|message| {
            message.route.last().is_some_and(|p| {
                p.x > lifelines[5]
                    && p.y > remote.origin.y
                    && p.y < remote.origin.y + remote.size.height
            })
        })
        .unwrap();
    assert!(remote_message
        .route
        .iter()
        .all(|&point| contains(remote, point)));
    assert!(remote.origin.x > lifelines[2]);
    assert!(later.size.width < outer.size.width);
}

#[test]
fn fragment_header_uses_left_gutter_before_crossing_an_unrelated_column() {
    let app = app(None);
    for (guard, excluded) in [("test", 2), ("longer guard value", 3)] {
        let (_, block) = block(
            &app,
            &format!(
                r#"@startuml
participant "Long left unused participant" as A
participant B
participant C
participant D
participant E
participant F
opt {guard}
B -> B : x
end
@enduml
"#
            ),
        );
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let layout = placement(&prepared);
        let frame = *layout.fragments.values().next().unwrap();
        let lanes: Vec<_> = layout
            .participants
            .values()
            .map(|p| p.lifeline[0].x)
            .collect();
        assert!(frame.origin.x > lanes[0]);
        assert!(frame.origin.x + frame.size.width < lanes[excluded]);
        for &point in &layout.messages.values().next().unwrap().route {
            assert!(contains(frame, point));
        }
        let guard = layout.branches.values().next().unwrap().label.unwrap();
        let text = prepared
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. } if *origin == guard => Some(text),
                _ => None,
            })
            .unwrap();
        assert!(contains(
            frame,
            guard.offset(Point {
                x: text.size.width,
                y: text.size.height
            })
        ));
    }
}

const PARTICIPANT_GLYPHS: [(&str, ParticipantKind); 8] = [
    ("participant", ParticipantKind::Participant),
    ("actor", ParticipantKind::Actor),
    ("boundary", ParticipantKind::Boundary),
    ("control", ParticipantKind::Control),
    ("entity", ParticipantKind::Entity),
    ("database", ParticipantKind::Database),
    ("collections", ParticipantKind::Collections),
    ("queue", ParticipantKind::Queue),
];

#[test]
fn all_plantuml_participant_kinds_export_distinct_heads_and_footboxes() {
    let app = app(None);
    let mut svg_outputs = HashSet::new();
    let mut png_pixels_by_kind = HashSet::new();
    for (spelling, kind) in PARTICIPANT_GLYPHS {
        let source = format!(
            "@startuml\nparticipant Anchor as A\n{spelling} \"Inventory item\" as X\nA -> X : request\n@enduml\n"
        );
        let (_, block) = block(&app, &source);
        assert_eq!(block.completeness(), Completeness::Complete);
        let model = block.model::<Sequence>().unwrap();
        let (id, participant) = model.participants().nth(1).unwrap();
        assert_eq!(participant.kind, kind);
        assert_eq!(participant.alias.as_deref(), Some("X"));
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let id = view(&prepared).participant_id(id);
        let placed = &placement(&prepared).participants[&id];
        let footbox = placed.footbox.unwrap();
        assert_eq!(footbox.size, placed.header.size);

        let mut boxes = [0; 2];
        let mut paths = [0; 2];
        let mut labels = [0; 2];
        for item in &prepared.scene.items {
            if item.occurrence != Some(id) {
                continue;
            }
            // Anything outside both envelopes belongs to the dashed lifeline.
            let mark = |point| {
                [placed.header, footbox]
                    .into_iter()
                    .position(|bounds| contains(bounds, point))
            };
            match &item.paint {
                Paint::Box { bounds, .. } => boxes[mark(bounds.origin).unwrap()] += 1,
                Paint::Path { commands, fill, .. } => {
                    let points: Vec<_> = commands
                        .iter()
                        .flat_map(|command| match *command {
                            PathCommand::Move(p) | PathCommand::Line(p) => vec![p],
                            PathCommand::Quad(a, b) => vec![a, b],
                            PathCommand::Cubic(a, b, c) => vec![a, b, c],
                            PathCommand::Close => vec![],
                        })
                        .collect();
                    let envelope = mark(points[0]);
                    if let Some(side) =
                        envelope.filter(|&side| points.iter().all(|&p| mark(p) == Some(side)))
                    {
                        paths[side] += 1;
                        if fill.is_some() && kind != ParticipantKind::Queue {
                            let label_y = if side == 0 {
                                placed.label.y
                            } else {
                                footbox.origin.y
                            };
                            if side == 0 {
                                assert!(points.iter().all(|p| p.y < label_y));
                            } else {
                                assert!(points.iter().all(|p| p.y > label_y));
                            }
                        }
                    } else {
                        assert!(fill.is_none(), "glyph exceeds its envelope: {spelling}");
                    }
                }
                Paint::Text { origin, text, .. } => {
                    let side = mark(*origin).unwrap();
                    assert_eq!(
                        mark(origin.offset(Point {
                            x: text.size.width,
                            y: text.size.height
                        })),
                        Some(side)
                    );
                    labels[side] += 1;
                }
                _ => {}
            }
        }
        let shape = match kind {
            ParticipantKind::Participant => (1, 0),
            ParticipantKind::Collections => (2, 0),
            _ => (0, 2),
        };
        assert_eq!(
            (boxes, paths, labels),
            ([shape.0; 2], [shape.1; 2], [1; 2]),
            "{spelling}"
        );
        let svg = app
            .export(&prepared.scene, "svg", &ExportOptions::default())
            .unwrap();
        assert!(
            svg_outputs.insert(svg.bytes),
            "duplicate SVG for {spelling}"
        );
        let png = app
            .export(&prepared.scene, "png", &ExportOptions::default())
            .unwrap();
        let (width, height, pixels) = png_pixels(&png.bytes);
        assert!(
            png_pixels_by_kind.insert((width, height, pixels)),
            "duplicate PNG for {spelling}"
        );
    }
}

#[test]
fn mixed_participant_envelopes_keep_activation_anchors_and_optional_footboxes() {
    let app = app(None);
    for footboxes in ["show footbox", "hide footbox"] {
        let (_, block) = block(&app, &format!(
            "@startuml\n{footboxes}\nactor A\nboundary B\ncontrol C\nentity E\ndatabase D\ncollections F\nqueue Q\nparticipant P\nA -> B ++ : begin\nB -> B : nested work\nB --> A -- : done\n@enduml\n"
        ));
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let layout = placement(&prepared);
        let participants: Vec<_> = layout.participants.values().collect();
        let bar = *layout.activations.values().next().unwrap();
        for pair in participants.windows(2) {
            assert!(pair[0].header.origin.x + pair[0].header.size.width < pair[1].header.origin.x);
            assert_eq!(pair[0].lifeline[0].y, pair[1].lifeline[0].y);
        }
        assert!(participants[0].header.size.height > participants[7].header.size.height);
        assert!(participants[1].header.size.width >= 41.0);
        assert!(participants[4].header.size.width >= 36.0);
        for participant in participants {
            if footboxes == "hide footbox" {
                assert!(participant.footbox.is_none());
            } else {
                let footer = participant.footbox.unwrap();
                assert_eq!(footer.size, participant.header.size);
                assert!(footer.origin.y > bar.origin.y + bar.size.height);
                assert_eq!(participant.lifeline[1].y, footer.origin.y);
            }
        }
        let mut routes = layout.messages.values().map(|message| &message.route);
        let incoming = routes.next().unwrap();
        let self_call = routes.next().unwrap();
        let outgoing = routes.next().unwrap();
        assert_eq!(incoming[1], bar.origin);
        assert_eq!(self_call[0].x, bar.origin.x + bar.size.width);
        assert_eq!(outgoing[0].x, bar.origin.x);
        assert!((outgoing[0].y - bar.origin.y - bar.size.height).abs() < 1e-9);
    }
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
fn rejected_quoted_participant_selector_keeps_the_recoverable_view() {
    let app = app(None);
    let source = SourceFile::new("visibility.puml", "@startuml\nparticipant stereotype\nparticipant Billing <<critical>>\nBilling -> stereotype\nhide \"stereotype\"\n@enduml\n");
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let block = &blocks[0];
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(
        source.slice(diagnostics[0].source.as_ref().unwrap()),
        Some("hide \"stereotype\"")
    );
    let prepared = app.prepare(block, RenderOptions::default()).unwrap();
    let svg = app
        .export(&prepared.scene, "svg", &ExportOptions::default())
        .unwrap();
    let svg = std::str::from_utf8(&svg.bytes).unwrap();
    assert!(svg.contains("<title>«critical»</title>"));
    assert!(svg.contains("<title>stereotype</title>"));
}

fn check_self_label(
    prepared: &Prepared,
    event: diagrs::sequence::EventId,
    expected_lines: usize,
    expected_live_bars: usize,
) -> Rect {
    let id = view(prepared).event_id(event);
    assert!(!prepared
        .scene
        .items
        .iter()
        .any(|item| item.occurrence == Some(id) && matches!(item.paint, Paint::Box { .. })));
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
    let padding = LightTheme::LABEL_BACKING_PADDING;
    let backing = Rect {
        origin: origin.offset(Point {
            x: -padding.width,
            y: -padding.height,
        }),
        size: Size {
            width: label.size.width + 2.0 * padding.width,
            height: label.size.height + 2.0 * padding.height,
        },
    };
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
    assert!(backing.origin.y + backing.size.height < route[0].y);
    assert!(route[1].x > route[0].x.max(route[3].x));
    backing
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
skinparam maxMessageSize 224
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
    let backing = check_self_label(&prepared, event, 2, 3);
    let view = view(&prepared);
    let layout = placement(&prepared);
    let route = &layout.messages[&view.event_id(event)].route;
    let (ledger, _) = model.participants().nth(1).unwrap();
    let ledger_x = layout.participants[&view.participant_id(ledger)].lifeline[0].x;
    let label_right = backing.origin.x + backing.size.width;
    assert!(label_right > route[1].x);
    assert!(label_right < ledger_x);
    let (short, _, _) = model.messages_in(Model::ROOT).nth(4).unwrap();
    let short = &layout.messages[&view.event_id(short)].route;
    let leg = |route: &[Point]| route[1].x - route[0].x.max(route[3].x);
    assert_eq!(leg(route), leg(short));
    assert!(leg(route) < 60.0);
}

#[test]
fn plantuml_footbox_visibility_follows_the_last_directive() {
    let app = app(None);
    for (directive, expected) in [
        ("", 2),
        ("hide FoOtBoX", 1),
        ("show footbox", 2),
        ("hide footbox\nshow footbox", 2),
        ("show footbox\nhide footbox", 1),
    ] {
        let (_, block) = block(
            &app,
            &format!("@startuml\nClient -> Billing : pay\n{directive}\n@enduml\n"),
        );
        assert_eq!(block.model::<Sequence>().unwrap().participants().count(), 2);
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        assert!(placement(&prepared)
            .participants
            .values()
            .all(|placed| placed.footbox.is_some() == (expected == 2)));
        let artifact = app
            .export(&prepared.scene, "svg", &ExportOptions::default())
            .unwrap();
        let svg = std::str::from_utf8(&artifact.bytes).unwrap();
        assert_eq!(svg.matches("<title>Client</title>").count(), expected);
        assert_eq!(svg.matches("<title>Billing</title>").count(), expected);
    }
}

#[test]
fn footboxes_follow_fragments_routes_and_open_lifetimes() {
    let app = app(None);
    let (_, block) = block(&app, "@startuml\nparticipant Client\nparticipant Billing\nClient -> Billing ++ : pay\nalt completed\nBilling -> Billing : confirm\nend\n@enduml\n");
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let layout = placement(&prepared);
    let bottom = |rect: &Rect| rect.origin.y + rect.size.height;
    for participant in layout.participants.values() {
        let footbox = participant.footbox.unwrap();
        assert_eq!(footbox.origin.x, participant.header.origin.x);
        assert_eq!(footbox.size, participant.header.size);
        assert_eq!(participant.lifeline[1].y, footbox.origin.y);
        assert!(footbox.origin.y > participant.header.origin.y);
        assert!(bottom(&footbox) < layout.size.height);
        assert!(layout
            .event_rows
            .values()
            .all(|&row| row < footbox.origin.y));
        assert!(layout
            .fragments
            .values()
            .all(|frame| bottom(frame) < footbox.origin.y));
        assert!(layout
            .activations
            .values()
            .all(|bar| bottom(bar) < footbox.origin.y));
        assert!(layout
            .messages
            .values()
            .all(|message| message.route.iter().all(|point| point.y < footbox.origin.y)));
    }
}

#[test]
fn payment_authorization_and_alternative_returns_attach_to_the_live_api() {
    let source = include_str!("../../plantuml-baseline/cases/m6-theme-sequence/input.puml");
    let app = app(None);
    let (_, block) = block(&app, source);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let model = block.model::<Sequence>().unwrap();
    let bar = layout.activations[&view.activation_id(ActivationId(0))];
    let portal = layout.participants[&OccurrenceId(0)].lifeline[0].x;
    let mut verified = 0;
    for (index, event) in model.events.iter().enumerate() {
        let EventKind::Message(message) = &event.kind else {
            continue;
        };
        let route = &layout.messages[&view.event_id(diagrs::sequence::EventId(index))].route;
        let endpoints = (route[0].x, route[1].x);
        match message.label.as_deref() {
            Some("authorize payment") => assert_eq!(endpoints, (portal, bar.origin.x)),
            Some("confirmation" | "try another card") => {
                assert_eq!(endpoints, (bar.origin.x, portal))
            }
            other => panic!("unexpected message {other:?}"),
        }
        verified += 1;
    }
    assert_eq!(verified, 3);

    let svg = app
        .export(&prepared.scene, "svg", &ExportOptions::default())
        .unwrap();
    let svg = std::str::from_utf8(&svg.bytes).unwrap();
    for label in ["alt", "[approved]", "[declined]"] {
        assert!(svg.contains(&format!("<title>{label}</title>")));
    }
    let png = app
        .export(&prepared.scene, "png", &ExportOptions::default())
        .unwrap();
    let (width, _, pixels) = png_pixels(&png.bytes);
    let inside = place_pixel(
        width,
        &pixels,
        bar.origin.x as u32 + 3,
        bar.origin.y as u32 + 2,
    );
    assert_eq!(inside, [174, 218, 227, 255]);
}

#[test]
fn parallel_routes_attach_to_activations_at_the_shared_start_and_end_rows() {
    let app = app(None);
    let (_, block) = block(&app, TEOZ);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let model = block.model::<Sequence>().unwrap();
    let bar = |index| layout.activations[&view.activation_id(ActivationId(index))];
    let right = |index| bar(index).origin.x + bar(index).size.width;
    let a = layout.participants[&OccurrenceId(0)].lifeline[0].x;
    let expected = [
        [
            (a, bar(0).origin.x),
            (right(0), bar(1).origin.x),
            (right(1), bar(2).origin.x),
        ],
        [
            (bar(0).origin.x, a),
            (bar(1).origin.x, a),
            (bar(2).origin.x, right(1)),
        ],
    ];
    for (group, endpoints) in model.parallel_groups.iter().zip(expected) {
        let row = layout.event_rows[&view.event_id(group.events[0])];
        for (&event, (start, end)) in group.events.iter().zip(endpoints) {
            let route = &layout.messages[&view.event_id(event)].route;
            assert_eq!(
                route.as_slice(),
                [Point { x: start, y: row }, Point { x: end, y: row }]
            );
        }
    }
}

#[test]
fn nested_combined_fragment_tabs_and_authored_guard_lines_fit_their_frames() {
    let source = "@startuml
participant A
participant B
alt an outer condition long enough to fit on one authored line in the frame
opt an inner condition\\nwith an authored second line
A -> B : nested message
end
else another long guard that fits independently of the fragment operator
B -> A : second branch
end
@enduml
";
    let app = app(None);
    let (_, block) = block(&app, source);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let layout = placement(&prepared);
    let mut tabs = 0;
    let mut separators = 0;
    for (&id, branch) in &layout.branches {
        let guard = branch.label.unwrap();
        let text = prepared
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. }
                    if item.occurrence == Some(id) && *origin == guard =>
                {
                    Some(text)
                }
                _ => None,
            })
            .unwrap();
        let expected_lines = if text.lines[0].text.contains("inner condition") {
            2
        } else {
            1
        };
        assert_eq!(text.lines.len(), expected_lines);
        assert!(contains(
            branch.bounds,
            guard.offset(Point {
                x: text.size.width,
                y: text.size.height
            })
        ));
        if let Some(tab) = branch.operator_tab {
            assert!(guard.x > tab.origin.x + tab.size.width);
            assert!(prepared
                .scene
                .items
                .iter()
                .any(|item| item.occurrence == Some(id)
                    && matches!(
                        item.paint,
                        Paint::StyledPath {
                            fill: Some(_),
                            stroke: Some((_, 1.5)),
                            ..
                        }
                    )));
            tabs += 1;
        } else {
            assert!(prepared.scene.items.iter().any(|item| item.occurrence == Some(id)
                && matches!(&item.paint, Paint::Path { commands, fill: None, .. } if commands.len() > 4)));
            separators += 1;
        }
    }
    assert_eq!((tabs, separators), (2, 1));
}

fn place_pixel(width: u32, pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    pixels[(y * width + x) as usize * 4..][..4]
        .try_into()
        .unwrap()
}

#[test]
fn message_background_is_transparent_unless_explicitly_styled() {
    let app = app(None);
    for (style, expected) in [
        ("", [231, 240, 249, 255]),
        (
            "<style>\nsequenceDiagram {\narrow {\nBackgroundColor #ffb050\n}\n}\n</style>",
            [255, 176, 80, 255],
        ),
    ] {
        let (_, block) = block(&app, &format!(
            "@startuml\n{style}\nbox Boundary\nparticipant Billing\nparticipant Ledger\nend box\nBilling -> Ledger : post\n@enduml\n"
        ));
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let (&id, message) = placement(&prepared).messages.iter().next().unwrap();
        let at = message.label.unwrap();
        let boxes = prepared
            .scene
            .items
            .iter()
            .filter(|item| item.occurrence == Some(id) && matches!(item.paint, Paint::Box { .. }))
            .count();
        assert_eq!(boxes, usize::from(!style.is_empty()));
        let png = app
            .export(&prepared.scene, "png", &ExportOptions::default())
            .unwrap();
        let (width, _, pixels) = png_pixels(&png.bytes);
        let sample = place_pixel(
            width,
            &pixels,
            (at.x - 1.5).round() as u32,
            (at.y + 3.0) as u32,
        );
        assert_eq!(sample, expected);
    }
}

#[test]
fn message_endpoints_follow_the_deepest_activation_until_it_ends() {
    let source = "@startuml
participant A
participant B
participant C
A -> B ++ : outer
A -> B ++ : inner
B -> C : right
B --> A -- : leave inner
B --> A -- : leave outer
B --> A : inactive
@enduml
";
    let app = app(None);
    let (_, block) = block(&app, source);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let outer = layout.activations[&view.activation_id(ActivationId(0))];
    let inner = layout.activations[&view.activation_id(ActivationId(1))];
    let a = layout.participants[&OccurrenceId(0)].lifeline[0].x;
    let b = layout.participants[&OccurrenceId(1)].lifeline[0].x;
    let c = layout.participants[&OccurrenceId(2)].lifeline[0].x;
    let expected = [
        (a, outer.origin.x),
        (a, inner.origin.x),
        (inner.origin.x + inner.size.width, c),
        (inner.origin.x, a),
        (outer.origin.x, a),
        (b, a),
    ];
    let model = block.model::<Sequence>().unwrap();
    for ((id, _, _), (from, to)) in model.messages_in(Model::ROOT).zip(expected) {
        let route = &layout.messages[&view.event_id(id)].route;
        assert_eq!((route[0].x, route[1].x), (from, to));
    }
}

#[test]
fn an_active_first_participant_does_not_cover_fragment_guards() {
    let source = "@startuml
participant Portal
participant API
API -> Portal ++ : authorize
alt approved but the long condition needs a wrapped guard beside the operator
Portal --> API : confirmation
else declined with another long guard in the same live activation
Portal --> API : try another card
end
deactivate Portal
@enduml
";
    let app = app(None);
    let (_, block) = block(&app, source);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let activation = view.activation_id(ActivationId(0));
    let bar = layout.activations[&activation];
    let activation_paint = prepared
        .scene
        .items
        .iter()
        .position(|item| item.occurrence == Some(activation))
        .unwrap();
    let fragment = *layout.fragments.keys().next().unwrap();
    let outline = prepared
        .scene
        .items
        .iter()
        .position(|item| {
            item.occurrence == Some(fragment)
                && matches!(
                    item.paint,
                    Paint::StyledPath {
                        fill: None,
                        stroke: Some((_, 1.5)),
                        ..
                    }
                )
        })
        .unwrap();
    assert!(outline > activation_paint);
    for (&id, branch) in &layout.branches {
        let guard = branch.label.unwrap();
        let label_size = prepared
            .scene
            .items
            .iter()
            .skip(activation_paint + 1)
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. }
                    if item.occurrence == Some(id) && *origin == guard =>
                {
                    Some(text.size)
                }
                _ => None,
            })
            .unwrap();
        assert!(guard.y < bar.origin.y + bar.size.height);
        assert!(guard.x - LightTheme::LABEL_BACKING_PADDING.width > bar.origin.x + bar.size.width);
        assert!(contains(
            branch.bounds,
            guard.offset(Point {
                x: label_size.width,
                y: label_size.height,
            })
        ));
    }
}

#[test]
fn a_shadowed_fragment_paints_its_translucent_outline_once() {
    let app = app(None);
    for (fill, thickness, pattern) in [
        ("transparent", 3, "6-3"),
        ("#55BBFF80", 3, "6-3"),
        ("#55BBFF80", 1, "solid"),
    ] {
        let input = format!(
            "@startuml
<style>
sequenceDiagram {{
  group {{
    BackgroundColor {fill}
    LineColor #10101080
    LineThickness {thickness}
    LineStyle {pattern}
    Shadowing 4
  }}
}}
</style>
participant A
participant B
A -> B ++ : begin
opt condition
 B --> A : ready
end
deactivate B
@enduml
"
        );
        let (_, block) = block(&app, &input);
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let svg = app
            .export(&prepared.scene, "svg", &ExportOptions::default())
            .unwrap();
        let xml = roxmltree::Document::parse(std::str::from_utf8(&svg.bytes).unwrap()).unwrap();
        let strokes: Vec<_> = xml
            .descendants()
            .filter(|node| node.attribute("stroke") == Some("#101010"))
            .collect();
        assert_eq!(strokes.len(), 1);
        assert_eq!(
            strokes[0].attribute("stroke-dasharray"),
            (pattern == "6-3").then_some("6 3")
        );
        let opacity: f64 = strokes[0]
            .attribute("stroke-opacity")
            .unwrap()
            .parse()
            .unwrap();
        assert!((opacity - 0.502).abs() < 0.001);
        assert!(xml.descendants().any(|node| node.has_tag_name("filter")));
    }
}

#[test]
fn message_labels_span_idle_lanes_and_clear_an_active_intermediate_lane() {
    let source = r#"@startuml
participant A
participant B
participant C
participant D
A -> B : check
A -> D : A long label crosses the idle lifelines without artificial wrapping
activate B
A -> D : A different long label clears the activation between sender and receiver
deactivate B
D --> A : first authored line\nsecond authored line
@enduml
"#;
    let app = app(None);
    let (_, block) = block(&app, source);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let layout = placement(&prepared);
    let messages: Vec<_> = view
        .model()
        .messages_in(Model::ROOT)
        .map(|(id, _, _)| view.event_id(id))
        .collect();
    let label = |index: usize| {
        prepared
            .scene
            .items
            .iter()
            .find_map(|item| match &item.paint {
                Paint::Text { origin, text, .. } if item.occurrence == Some(messages[index]) => {
                    Some((*origin, text))
                }
                _ => None,
            })
            .unwrap()
    };
    let [a, b, c, d] = layout
        .participants
        .values()
        .map(|participant| participant.lifeline[0].x)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let (idle, idle_text) = label(1);
    assert_eq!(idle_text.lines.len(), 1);
    assert!(a < idle.x && idle.x < c && c < idle.x + idle_text.size.width);
    assert!(idle.x + idle_text.size.width < d);
    let (active, active_text) = label(2);
    let bar = layout.activations[&view.activation_id(ActivationId(0))];
    assert_eq!(active_text.lines.len(), 1);
    assert!(active.y >= bar.origin.y && active.y < bar.origin.y + bar.size.height);
    assert!(active.x >= bar.origin.x + bar.size.width + 6.0);
    assert!(active.x + active_text.size.width < d);
    assert_eq!(label(3).1.lines.len(), 2);

    let (_, adjacent) = self::block(
        &app,
        "@startuml\nparticipant A\nparticipant B\nA -> B : check\n@enduml\n",
    );
    let adjacent = app.prepare(&adjacent, RenderOptions::default()).unwrap();
    let lanes: Vec<_> = placement(&adjacent)
        .participants
        .values()
        .map(|participant| participant.lifeline[0].x)
        .collect();
    assert!((b - a - (lanes[1] - lanes[0])).abs() < 1e-6);
}

#[test]
fn message_span_uses_the_idle_area_above_a_parallel_activation_start() {
    let source = "@startuml
!pragma teoz true
participant A
participant B
participant C
A -> B ++ : x
& A -> C : A long label crosses the uninterrupted idle label area
deactivate B
@enduml
";
    let app = app(None);
    let (_, active) = block(&app, source);
    let (_, idle) = block(
        &app,
        &source.replace(" ++", "").replace("deactivate B\n", ""),
    );
    let active = app.prepare(&active, RenderOptions::default()).unwrap();
    let idle = app.prepare(&idle, RenderOptions::default()).unwrap();
    let last = |prepared: &Prepared| {
        placement(prepared)
            .participants
            .values()
            .last()
            .unwrap()
            .lifeline[0]
            .x
    };
    assert!((last(&active) - last(&idle)).abs() < 1e-6);
    let layout = placement(&active);
    let b = layout.participants.values().nth(1).unwrap().lifeline[0].x;
    let message = *layout.messages.keys().last().unwrap();
    let (at, size) = active
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Text { origin, text, .. } if item.occurrence == Some(message) => {
                Some((*origin, text.size))
            }
            _ => None,
        })
        .unwrap();
    let bar = layout.activations.values().next().unwrap();
    assert!(at.x < b && b < at.x + size.width);
    assert!(at.y + size.height < bar.origin.y);
}

#[test]
fn compact_plantuml_footprint_stays_near_java_and_allows_spacing_overrides() {
    let app = app(None);
    let fixtures = [
        (
            include_str!("../../plantuml-baseline/cases/sequence-message/input.puml"),
            130.0,
            121.0,
        ),
        (TEOZ, 191.0, 180.0),
        (
            include_str!("../../plantuml-baseline/cases/m6-theme-sequence/input.puml"),
            290.0,
            226.0,
        ),
        (
            include_str!("../../plantuml-baseline/cases/project-puml-pipeline/input.puml"),
            966.0,
            1245.0,
        ),
    ];
    for (source, java_width, java_height) in fixtures {
        let (_, block) = block(&app, source);
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let size = prepared.scene.size;
        assert!(
            (0.85..=1.25).contains(&(size.width / java_width)),
            "{size:?}"
        );
        assert!(
            (0.85..=1.25).contains(&(size.height / java_height)),
            "{size:?}"
        );
    }
    let (_, block) = block(&app, TEOZ);
    let baseline = app.prepare(&block, RenderOptions::default()).unwrap();
    let spacious = app
        .prepare(
            &block,
            RenderOptions {
                layout: LayoutOptions {
                    node_spacing: Some(72.0),
                    rank_spacing: Some(30.0),
                },
                ..RenderOptions::default()
            },
        )
        .unwrap();
    assert!(spacious.scene.size.width > baseline.scene.size.width);
    assert!(spacious.scene.size.height > baseline.scene.size.height);
}

#[test]
fn batch_sequence_retains_fragment_lifetimes_and_paints_authored_colors() {
    use diagrs::sequence::{EventId, FragmentKind, LineStyle, Presentation};

    let app = app(None);
    let (source, block) = block(
        &app,
        include_str!("../fixtures/compatibility/sequence-batch.puml"),
    );
    let model = block.model::<Sequence>().unwrap();
    let data = block.presentation::<Presentation>().unwrap();
    let implicit_group = &data.document.groups[2];
    let [member] = implicit_group.members.as_slice() else {
        panic!("the box should contain the participant introduced inside it");
    };
    assert_eq!(model.participants[member.0].name, "Lark");
    assert!(model.participants[member.0].implicit);
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let view = view(&prepared);
    let placement = placement(&prepared);

    let (parallel_id, parallel_event) = model.events_in(Model::ROOT).next().unwrap();
    let (kind, parallel) = parallel_event.kind.fragment().unwrap();
    assert_eq!(kind, FragmentKind::Parallel);
    assert_eq!(parallel.branches.len(), 3);
    let green = [0x90, 0xee, 0x90];
    assert_eq!(data.branch_fills[&parallel.branches[2]].value, green);
    let (loop_id, loop_event) = model.events_in(parallel.branches[0]).next().unwrap();
    let (kind, nested_loop) = loop_event.kind.fragment().unwrap();
    assert_eq!(kind, FragmentKind::Loop);
    assert_eq!(data.branch_fills[&nested_loop.branches[0]].value, green);
    let (_, review) = model.events_in(parallel.branches[1]).next().unwrap();
    let (kind, review) = review.kind.fragment().unwrap();
    assert_eq!(kind, FragmentKind::Group);
    assert_eq!(
        model.branches[review.branches[0].0].label.as_deref(),
        Some("manual check")
    );

    let messages: Vec<_> = model.messages_in(nested_loop.branches[0]).collect();
    let (first, message, origin) = messages[0];
    assert_eq!(message.label.as_deref(), Some("Départ"));
    assert_eq!(message.line, LineStyle::Dashed);
    let participant = |endpoint: diagrs::sequence::Endpoint| {
        &model.participants[endpoint.participant().unwrap().0].name
    };
    assert_eq!(participant(message.source), "Pine");
    assert_eq!(participant(message.target), "Finch");
    assert_eq!(
        source.slice(origin.location()),
        Some("Pine ---> Finch ++ : Départ")
    );
    assert_eq!(data.message_notes[&0], first);

    let end = model.activations[0].end.unwrap();
    assert_eq!(
        source.slice(model.events[end.0].origin.location()),
        Some("Finch--")
    );
    assert_eq!(
        placement.event_rows[&view.event_id(first)],
        placement.event_rows[&view.event_id(end)]
    );
    let outer = placement.fragments[&view.event_id(parallel_id)];
    let inner = placement.fragments[&view.event_id(loop_id)];
    assert!(contains(outer, inner.origin));
    assert!(contains(
        outer,
        inner.origin.offset(Point {
            x: inner.size.width,
            y: inner.size.height
        })
    ));
    for (id, _, _) in &messages {
        let arrow = &placement.messages[&view.event_id(*id)];
        assert!(arrow.route.iter().all(|&point| contains(inner, point)));
    }
    let long = messages[1].0;
    let label = prepared
        .scene
        .items
        .iter()
        .find_map(|item| match &item.paint {
            Paint::Text { text, .. } if item.occurrence == Some(view.event_id(long)) => Some(text),
            _ => None,
        })
        .unwrap();
    assert_eq!(label.lines.len(), 1);
    assert!(label.lines[0].text.starts_with("18 Compare"));

    let svg = app
        .export(&prepared.scene, "svg", &ExportOptions::default())
        .unwrap();
    let svg = roxmltree::Document::parse(std::str::from_utf8(&svg.bytes).unwrap()).unwrap();
    assert!(svg
        .descendants()
        .any(|node| node.has_tag_name("title") && node.text() == Some("Weather archive")));
    assert!(!svg
        .descendants()
        .any(|node| node.has_tag_name("title") && node.text() == Some("[Weather archive]")));
    let png = app
        .export(&prepared.scene, "png", &ExportOptions::default())
        .unwrap();
    let (_, _, pixels) = png_pixels(&png.bytes);
    for (hex, rgba) in [
        ("#90ee90", [0x90, 0xee, 0x90, 255]),
        ("#ffb6c1", [0xff, 0xb6, 0xc1, 255]),
        ("#ffd700", [0xff, 0xd7, 0x00, 255]),
        ("#fff8dc", [0xff, 0xf8, 0xdc, 255]),
        ("#add8e6", [0xad, 0xd8, 0xe6, 255]),
        ("#c9ffc9", [0xc9, 0xff, 0xc9, 255]),
        ("#f5deb3", [0xf5, 0xde, 0xb3, 255]),
    ] {
        assert!(
            svg.descendants()
                .any(|node| node.attribute("fill") == Some(hex)),
            "SVG missing {hex}"
        );
        assert!(
            pixels.chunks_exact(4).any(|pixel| pixel == rgba),
            "PNG missing {hex}"
        );
    }
    let first_occurrence = view.event_id(first);
    let route = &placement.messages[&first_occurrence].route;
    let right = route.iter().map(|point| point.x).reduce(f64::max).unwrap();
    let note_on_right = prepared.scene.items.iter().any(|item| {
        item.occurrence == Some(first_occurrence)
            && matches!(&item.paint, Paint::Path { commands, fill: Some(diagrs::graphics::Color(0xff, 0xf8, 0xdc)), .. }
                if matches!(commands.first(), Some(PathCommand::Move(point)) if point.x > right))
    });
    assert!(note_on_right);
    let ready = model
        .events
        .iter()
        .position(|event| {
            matches!(&event.kind,
        EventKind::Message(message) if message.label.as_deref() == Some("Ready"))
        })
        .unwrap();
    assert!(prepared.scene.items.iter().any(|item| {
        item.occurrence == Some(view.event_id(EventId(ready)))
            && matches!(&item.paint, Paint::Text { text, .. } if text.lines[0].text == "19 Ready")
    }));
}

#[test]
fn expanded_sequence_forms_measure_numbers_and_place_local_frames_and_lifetimes() {
    use diagrs::sequence::{EventId, FragmentKind, ParticipantId};

    let app = app(None);
    let source = SourceFile::new(
        "sequence-syntax.puml",
        include_str!("../fixtures/compatibility/sequence-syntax.puml"),
    );
    let blocks = app.analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 4);
    for block in &blocks {
        assert!(block.validate_strict().is_ok(), "{:?}", block.diagnostics());
    }
    let prepare = |index: usize| {
        app.prepare(&blocks[index], RenderOptions::default())
            .unwrap()
    };
    let numbered = prepare(0);
    let measured_labels: Vec<_> = numbered
        .scene
        .items
        .iter()
        .filter_map(|item| {
            let Paint::Text { text, .. } = &item.paint else {
                return None;
            };
            matches!(
                item.occurrence
                    .and_then(|id| view(&numbered).association(id)),
                Some((ModelObject::Event(_), _))
            )
            .then_some(&text.lines)
        })
        .collect();
    let lines: Vec<_> = measured_labels
        .iter()
        .map(|lines| {
            lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(lines.contains(&vec!["(004) Open"]));
    assert!(lines
        .iter()
        .any(|label| label.len() == 1
            && label[0].starts_with("(007) Read the complete station record")));
    assert!(lines.contains(&vec!["(010) Keep", "two lines"]));
    assert!(lines.contains(&vec!["Quiet (010)"]));
    assert!(lines.contains(&vec!["(013) Continue"]));
    assert!(lines.contains(&vec!["[16] Change format"]));
    assert!(lines.contains(&vec!["[18] Increment by two"]));
    assert!(lines.contains(&vec!["2.4.9 Hierarchical"]));
    assert!(lines.contains(&vec!["2.5.1 Increment component"]));
    assert!(lines.contains(&vec!["2.6.1 Increment penultimate"]));
    assert!(lines.contains(&vec!["01 Retry 01"]));

    let framed = prepare(1);
    let frame_view = view(&framed);
    let layout = placement(&framed);
    let model = frame_view.model();
    let (outer, _) = model.events_in(Model::ROOT).next().unwrap();
    let outer = layout.fragments[&frame_view.event_id(outer)];
    let edge = |bounds: Rect| {
        bounds.origin.offset(Point {
            x: bounds.size.width,
            y: bounds.size.height,
        })
    };
    let far = layout.participants[&frame_view.participant_id(ParticipantId(3))].lifeline[0].x;
    assert!(edge(outer).x < far);
    let (critical_id, critical) = model
        .events
        .iter()
        .enumerate()
        .find_map(|(id, event)| {
            let (kind, fragment) = event.kind.fragment()?;
            (kind == FragmentKind::Critical).then_some((EventId(id), fragment))
        })
        .unwrap();
    assert_eq!(critical.branches.len(), 2);
    let critical = layout.fragments[&frame_view.event_id(critical_id)];
    assert!(contains(outer, critical.origin) && contains(outer, edge(critical)));
    let (parallel_id, parallel) = model.events_in(Model::ROOT).last().unwrap();
    let (_, parallel) = parallel.kind.fragment().unwrap();
    let rows: Vec<_> = parallel
        .branches
        .iter()
        .map(|branch| layout.event_rows[&frame_view.event_id(model.branches[branch.0].events[0])])
        .collect();
    assert_eq!(rows[0], rows[1]);
    assert!(!layout
        .fragments
        .contains_key(&frame_view.event_id(parallel_id)));

    let lifetimes = prepare(2);
    let lifetime_view = view(&lifetimes);
    let layout = placement(&lifetimes);
    let model = lifetime_view.model();
    let event = |command: &str| {
        model
            .events
            .iter()
            .enumerate()
            .find_map(|(id, event)| {
                (source.slice(event.origin.location()) == Some(command))
                    .then(|| lifetime_view.event_id(EventId(id)))
            })
            .unwrap()
    };
    let finch = lifetime_view.participant_id(ParticipantId(2));
    let created = event("Birch -> Finch ** : Spawn");
    let destroyed = event("Birch -> Finch !! : Close");
    let participant = &layout.participants[&finch];
    assert_eq!(
        participant.header.origin.y + participant.header.size.height / 2.0,
        layout.event_rows[&created]
    );
    assert_eq!(participant.lifeline[1].y, layout.event_rows[&destroyed]);
    assert_eq!(
        layout.messages[&created].route.last().unwrap().x,
        participant.header.origin.x
    );
    assert!(
        layout.event_rows[&event("Rook--")]
            < layout.event_rows[&event("Birch -> Rook : Separate rows")]
    );
    let slope = &layout.messages[&event("Birch ->(24) Rook : Inclined")].route;
    assert_eq!(slope[1].y - slope[0].y, 24.0);
    assert_eq!(layout.event_rows[&event("activate Rook")], slope[1].y);
    let backwards = &layout.messages[&event("Birch (19)<- Rook : Inclined return")].route;
    assert!(backwards[0].x > backwards[1].x);
    assert_eq!(backwards[1].y - backwards[0].y, 19.0);

    let concurrent = prepare(3);
    let layout = placement(&concurrent);
    let mut frames = layout.fragments.values();
    let first = frames.next().unwrap();
    let second = frames.next().unwrap();
    assert_eq!(first.origin.y, second.origin.y);
    assert!(edge(*first).x < second.origin.x);
}

#[test]
fn colored_activations_keep_their_ink_across_delays() {
    use diagrs::graphics::Color;

    let app = app(None);
    let (_, block) = block(&app, "@startuml\nA -> B : Open\nactivate B #Gold #Blue\n... wait ...\nB -> A -- : Done\n@enduml\n");
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let activation = view(&prepared).activation_id(ActivationId(0));
    let painted_segments = prepared
        .scene
        .items
        .iter()
        .filter(|item| {
            item.occurrence == Some(activation)
                && matches!(
                    item.paint,
                    Paint::Box {
                        fill: Color(255, 215, 0),
                        stroke: Color(0, 0, 255),
                        ..
                    }
                )
        })
        .count();
    assert_eq!(painted_segments, 2);
}

#[test]
fn sequence_dividers_reserve_rows_and_keep_activations_continuous() {
    let app = app(None);
    let source =
        include_str!("../fixtures/compatibility/sequence-input-gaps/divider-lifetime.puml");
    for teoz in [false, true] {
        let input = if teoz {
            source.replacen("@startuml", "@startuml\n!pragma teoz true", 1)
        } else {
            source.to_owned()
        };
        let (source, block) = block(&app, &input);
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let view = view(&prepared);
        let placed = placement(&prepared);
        let model = view.model();
        let bar = placed.activations[&view.activation_id(ActivationId(0))];
        let activation = &model.activations[0];
        let (id, divider) = model
            .events_in(diagrs::sequence::BranchId(1))
            .next()
            .unwrap();
        let id = view.event_id(id);
        assert!(matches!(&divider.kind, EventKind::Divider { label } if label == "Проверка"));
        assert_eq!(placed.dividers.len(), 2);
        let bounds = placed.dividers[&id];
        let after = activation.end.unwrap();
        assert_eq!(
            bar.origin.y,
            placed.event_rows[&view.event_id(activation.start)]
        );
        assert!(bar.origin.y < bounds.origin.y);
        assert!(bounds.origin.y + bounds.size.height < bar.origin.y + bar.size.height);
        assert_eq!(
            bar.origin.y + bar.size.height,
            placed.event_rows[&view.event_id(after)]
        );
        assert_eq!(
            source.slice(view.association(id).unwrap().1.location()),
            Some("== Проверка ==")
        );
        assert!(bounds.size.width > 100.0);
        assert_eq!(
            prepared
                .scene
                .items
                .iter()
                .filter(|item| {
                    item.occurrence == Some(id)
                        && matches!(item.paint, Paint::Path { fill: None, .. })
                })
                .count(),
            2,
        );
        assert_eq!(placed.messages.len(), 2);
    }
}

#[test]
fn sequence_boxes_place_conventional_runs_and_nested_teoz_frames() {
    use diagrs::sequence::{ParticipantBoxId, ParticipantId, Presentation};

    let app = app(None);
    let source = include_str!("../fixtures/compatibility/sequence-input-gaps/box-runs.puml");
    for teoz in [false, true] {
        let input = if teoz {
            source.replacen("@startuml", "@startuml\n!pragma teoz true", 1)
        } else {
            source.to_owned()
        };
        let (source, block) = block(&app, &input);
        let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
        let view = view(&prepared);
        let placed = placement(&prepared);
        let model = view.model();
        let [outer, inner] = model.participant_boxes.as_slice() else {
            panic!("expected authored boxes")
        };
        assert_eq!(inner.parent, Some(ParticipantBoxId(0)));
        assert_eq!(outer.members, [ParticipantId(0), ParticipantId(2)]);
        assert_eq!(inner.members, [ParticipantId(1)]);
        assert_eq!(
            source.slice(inner.end.as_ref().unwrap().location()),
            Some("endbox")
        );
        assert_eq!(
            source.slice(outer.end.as_ref().unwrap().location()),
            Some("end box")
        );
        let fills = &block.presentation::<Presentation>().unwrap().box_fills;
        assert_eq!(fills[&0].value, [173, 216, 230]);
        assert_eq!(fills[&1].value, [255, 192, 203]);
        let header = |index| placed.participants[&view.participant_id(ParticipantId(index))].header;
        let inside = |frame, card: Rect| {
            contains(frame, card.origin)
                && contains(
                    frame,
                    card.origin.offset(Point {
                        x: card.size.width,
                        y: card.size.height,
                    }),
                )
        };
        let outer_id = view.box_id(ParticipantBoxId(0));
        assert!(matches!(
            view.association(outer_id),
            Some((ModelObject::ParticipantBox(ParticipantBoxId(0)), _))
        ));
        if teoz {
            let [outer, inner] = placed.boxes.as_slice() else {
                panic!("expected nested frames")
            };
            assert!(outer.origin.y < inner.origin.y);
            assert!(inside(*outer, *inner));
            assert!(inside(*outer, header(0)));
            assert!(inside(*outer, header(2)));
            assert!(inside(*inner, header(1)));
            assert!(!inside(*outer, header(3)));
        } else {
            let [left, middle, right] = placed.boxes.as_slice() else {
                panic!("expected three runs")
            };
            assert!(inside(*left, header(0)));
            assert!(inside(*middle, header(1)));
            assert!(inside(*right, header(2)));
            assert!(left.origin.x + left.size.width < middle.origin.x);
            assert!(middle.origin.x + middle.size.width < right.origin.x);
            assert_eq!(left.origin.y, middle.origin.y);
        }
    }
}

#[test]
fn sequence_redeclaration_reorders_lanes_with_the_same_message_endpoints() {
    let app = app(None);
    let (_, block) = block(
        &app,
        include_str!("../fixtures/compatibility/sequence-input-gaps/repeated-participant.puml"),
    );
    let prepared = app.prepare(&block, RenderOptions::default()).unwrap();
    let placed = placement(&prepared);
    let message = placed.messages.values().next().unwrap();
    assert!(message.route[0].x > message.route[1].x);
    assert_eq!(placed.participants.len(), 2);
}
