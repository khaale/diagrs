use diagrs::{
    data::{EntryId, EntryKind, Files, StructuredData, ValueKind},
    inspection::{InspectionVersion, InspectionView},
    plantuml::{
        Dialect, Document, IncludeResolver, InputOptions, InputPermissions, PlantUml,
        ResourceError, ResourceRequest, NOTATION,
    },
    Application, DiagnosticKind, SourceFile,
};
use serde_json::json;

const FILES: &str = include_str!("../../plantuml-files-json/interleaved.puml");
const JSON: &str = include_str!("../../plantuml-files-json/nested.puml");
const ARRAY: &str = include_str!("../../plantuml-files-json/array.puml");
const YAML: &str = include_str!("../../plantuml-yaml/nested.puml");
const YAML_RECOVERY: &str = include_str!("../../plantuml-yaml/recovery.puml");
const RECOVERY: &str = include_str!("../../plantuml-files-json/recovery.puml");

struct NoResources;

impl IncludeResolver for NoResources {
    fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        panic!("standalone data requested input resolution")
    }
}

fn app() -> Application {
    app_with_limits(Default::default())
}

fn app_with_limits(limits: diagrs::plantuml::ExpansionLimits) -> Application {
    let mut app = Application::new();
    app.register_frontend(
        NOTATION,
        PlantUml::with_options(
            NoResources,
            InputOptions {
                permissions: InputPermissions {
                    local_files: true,
                    urls: true,
                    ..InputPermissions::default()
                },
                limits,
            },
        ),
    );
    app.register_data_families().unwrap();
    app.register_family::<diagrs::sequence::Sequence>().unwrap();
    app.register_family::<diagrs::structural::Structural>()
        .unwrap();
    app
}

#[test]
fn files_preserve_first_prefix_and_distinct_leaf_identities() {
    let source = SourceFile::new("paths.puml", FILES);
    let doc = Document::scan(&source);
    assert_eq!(doc.blocks()[0].dialect, Dialect::Files);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let tree = blocks[0].model::<Files>().unwrap();
    let rows: Vec<_> = tree
        .entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.parent, entry.kind))
        .collect();
    use EntryKind::{Directory, File};
    assert_eq!(
        rows,
        [
            ("A", None, Directory),
            ("same.txt", Some(EntryId(0)), File),
            ("B", None, Directory),
            ("same.txt", Some(EntryId(2)), File),
            ("readme.md", Some(EntryId(0)), File),
            ("nested", Some(EntryId(0)), Directory),
            ("code.rs", Some(EntryId(5)), File),
            ("overview.txt", None, File),
        ]
    );
    for entry in &tree.entries {
        assert_eq!(
            source.slice(&entry.origin.authored),
            Some(entry.name.as_str())
        );
    }
    assert_eq!(
        tree.entries[0].origin.authored.bytes().start,
        FILES.find("/A/").unwrap() + 1
    );
    assert_ne!(tree.entries[1].origin, tree.entries[3].origin);

    let literal = SourceFile::new(
        "literal.puml",
        "@startfiles\r\n/../é/\r\n/'literal/!include x\r\n/'literal/!include x\r\n@endfiles",
    );
    let blocks = app().analyze(NOTATION, &literal).unwrap();
    blocks[0].validate_strict().unwrap();
    let entries = &blocks[0].model::<Files>().unwrap().entries;
    assert_eq!(entries[0].name, "..");
    assert_eq!(entries[1].name, "é");
    assert_eq!(entries[1].kind, Directory);
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.name == "!include x")
            .count(),
        2
    );
}

#[test]
fn json_preserves_types_order_duplicates_and_independent_spans() {
    let source = SourceFile::new("nested.puml", JSON);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let data = blocks[0].model::<StructuredData>().unwrap();
    let ValueKind::Object(members) = &data.values[data.root.0].kind else {
        panic!("expected object")
    };
    assert_eq!(
        members
            .iter()
            .map(|member| member.key.as_str())
            .collect::<Vec<_>>(),
        ["café", "items", "count"]
    );
    let ValueKind::Object(nested) = &data.values[members[0].value.0].kind else {
        panic!("expected nested object")
    };
    let value = &data.values[nested[0].value.0];
    assert_eq!(
        source.slice(&nested[0].key_origin.authored),
        Some(r#""clé""#)
    );
    assert_eq!(
        source.slice(&value.origin.authored),
        Some(r#""ligne\n\"été\"""#)
    );
    assert!(matches!(&value.kind, ValueKind::String(text) if text == "ligne\n\"été\""));
    let ValueKind::Array(items) = &data.values[members[1].value.0].kind else {
        panic!("expected array")
    };
    assert_eq!(items.len(), 7);
    assert!(matches!(
        data.values[items[0].0].kind,
        ValueKind::Boolean(true)
    ));
    assert!(matches!(
        data.values[items[1].0].kind,
        ValueKind::Boolean(false)
    ));
    assert!(matches!(data.values[items[2].0].kind, ValueKind::Null));
    assert!(
        matches!(&data.values[items[3].0].kind, ValueKind::Number(token) if token == "-1.2300e+42")
    );
    assert!(matches!(&data.values[items[4].0].kind, ValueKind::String(text) if text == "null"));
    assert!(matches!(&data.values[items[5].0].kind, ValueKind::Object(empty) if empty.is_empty()));
    assert!(matches!(&data.values[items[6].0].kind, ValueKind::Array(empty) if empty.is_empty()));
    assert!(
        matches!(&data.values[members[2].value.0].kind, ValueKind::Number(token) if token == "9007199254740993")
    );

    let source = SourceFile::new("array.puml", ARRAY);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    let data = blocks[0].model::<StructuredData>().unwrap();
    let ValueKind::Array(items) = &data.values[data.root.0].kind else {
        panic!("expected array root")
    };
    let ValueKind::Object(duplicates) = &data.values[items[1].0].kind else {
        panic!("expected object item")
    };
    assert_eq!(duplicates.len(), 2);
    assert!(duplicates.iter().all(|member| member.key == "same"));
    assert_ne!(duplicates[0].value, duplicates[1].value);
    assert_ne!(duplicates[0].key_origin, duplicates[1].key_origin);
}

#[test]
fn malformed_json_recovers_siblings_and_old_inspection_stays_valid() {
    let source = SourceFile::new(
        "recovery.puml",
        format!("{RECOVERY}@startuml\ncomponent Existing\n@enduml\n"),
    );
    let app = app();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 3);
    assert!(!blocks[0].has_model());
    let error = &blocks[0].diagnostics()[0];
    assert_eq!(error.kind, DiagnosticKind::Syntax);
    assert_eq!(source.slice(error.source.as_ref().unwrap()), Some("]"));
    assert!(blocks[1].model::<Files>().is_some());
    assert!(blocks[2]
        .model::<diagrs::structural::Structural>()
        .is_some());

    for (version, schema) in [
        (InspectionVersion::V1, diagrs::inspection::SCHEMA),
        (InspectionVersion::V2, diagrs::inspection::SCHEMA_V2),
    ] {
        let wire = serde_json::to_value(
            app.inspect_versioned(NOTATION, &source, InspectionView::Model, version)
                .unwrap(),
        )
        .unwrap();
        let schema = serde_json::from_str(schema).unwrap();
        jsonschema::draft202012::new(&schema)
            .unwrap()
            .validate(&wire)
            .unwrap();
        assert_eq!(wire["blocks"][0]["data"], json!(null));
        assert_eq!(wire["blocks"][2]["data"]["kind"], "structural");
        if version == InspectionVersion::V1 {
            assert_eq!(wire["blocks"][1]["data"], json!(null));
            assert!(wire["blocks"][1].get("projection").is_none());
        } else {
            assert_eq!(wire["blocks"][0]["projection"]["status"], "missing_model");
            assert_eq!(
                wire["blocks"][1]["projection"]["schema_id"],
                "urn:diagrs:files:1"
            );
            assert_eq!(wire["blocks"][1]["data"]["entries"][1]["name"], "next.txt");
        }
    }

    let unclosed = SourceFile::new("unclosed.puml", format!("@startjson\n{{\n@enduml\n{FILES}"));
    let recovered = app.analyze(NOTATION, &unclosed).unwrap();
    assert_eq!(recovered.len(), 2);
    assert!(!recovered[0].has_model());
    assert!(recovered[1].model::<Files>().is_some());

    for body in [
        "{'bad':1}",
        "[true,]",
        "[01]",
        "[1e+]",
        "[\"\\uD800\"]",
        "[] {}",
        "null",
    ] {
        let source = SourceFile::new("bad.puml", format!("@startjson\n{body}\n@endjson\n{FILES}"));
        let blocks = app.analyze(NOTATION, &source).unwrap();
        assert!(!blocks[0].has_model(), "accepted {body}");
        assert!(blocks[0].diagnostics()[0].source.is_some());
        assert!(blocks[1].has_model());
    }
}

#[test]
fn yaml_projects_ordered_typed_values_with_utf8_byte_spans() {
    let source = SourceFile::new("nested-yaml.puml", YAML.replace('\n', "\r\n"));
    let app = app();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let data = blocks[0].model::<StructuredData>().unwrap();
    let ValueKind::Object(members) = &data.values[data.root.0].kind else {
        panic!("expected a mapping")
    };
    assert_eq!(
        members
            .iter()
            .map(|member| member.key.as_str())
            .collect::<Vec<_>>(),
        ["café", "items", "empty", "count"]
    );
    for member in members {
        assert_eq!(
            source.slice(&member.key_origin.authored),
            Some(member.key.as_str())
        );
    }
    assert_eq!(
        source.slice(&data.values[members[2].value.0].origin.authored),
        Some("{}")
    );
    assert_eq!(
        source.slice(&data.values[members[3].value.0].origin.authored),
        Some("9007199254740993123456789")
    );
    let wire = serde_json::to_value(
        app.inspect_versioned(
            NOTATION,
            &source,
            InspectionView::Model,
            InspectionVersion::V2,
        )
        .unwrap(),
    )
    .unwrap();
    let schema = serde_json::from_str(diagrs::inspection::SCHEMA_V2).unwrap();
    jsonschema::draft202012::new(&schema)
        .unwrap()
        .validate(&wire)
        .unwrap();
    let values = wire["blocks"][0]["data"]["values"].as_array().unwrap();
    let kinds = values
        .iter()
        .map(|v| (&v["kind"], &v["value"]))
        .collect::<Vec<_>>();
    for (index, kind, value) in [
        (0, "string", json!("été \"quoted\" # data")),
        (2, "boolean", json!(true)),
        (3, "boolean", json!(false)),
        (4, "null", json!(null)),
        (5, "number", json!("-1.2300e+42")),
        (6, "string", json!("null")),
        (9, "array", json!([])),
        (11, "object", json!([])),
        (12, "number", json!("9007199254740993123456789")),
    ] {
        assert_eq!(kinds[index], (&json!(kind), &value));
    }
}

#[test]
fn yaml_frames_follow_literal_indentation_and_keep_indentless_dashes() {
    let source = SourceFile::new(
        "indented.puml",
        concat!(
            "  @startyaml\n",
            "note: |-\n",
            "  @endyaml\n",
            "  @startuml\n",
            "  raw text\n",
            "quoted: \"before\n",
            "  @endyaml\n",
            "  @startuml\n",
            "  after\"\n",
            "items:\n",
            "- # first item on the next line\n",
            "  name: 1\n",
            "- 2\n",
            "count: 2\n",
            "  @endyaml\n",
            "  @startuml\n",
            "Alice -> Bob : sibling\n",
            "  @enduml\n",
        ),
    );
    let doc = Document::scan(&source);
    assert!(source
        .slice(&doc.blocks()[0].body)
        .unwrap()
        .ends_with("count: 2\n"));
    let blocks = app().analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 2);
    for block in &blocks {
        block.validate_strict().unwrap();
    }
    let data = blocks[0].model::<StructuredData>().unwrap();
    assert!(
        matches!(&data.values[0].kind, ValueKind::String(text) if text == "@endyaml\n@startuml\nraw text")
    );
    assert!(
        matches!(&data.values[1].kind, ValueKind::String(text) if text == "before @endyaml @startuml after")
    );
    let sequence = data
        .values
        .iter()
        .find(|value| matches!(value.kind, ValueKind::Array(_)))
        .unwrap();
    assert!(matches!(&sequence.kind, ValueKind::Array(items) if items.len() == 2));
    assert_eq!(
        source.slice(&sequence.origin.authored),
        Some("- # first item on the next line\n  name: 1\n- 2\n")
    );
    assert!(blocks[1].model::<diagrs::sequence::Sequence>().is_some());

    let source = SourceFile::new(
        "unclosed.puml",
        "@startyaml\nkey: [invalid\n  @startuml\nAlice -> Bob\n  @enduml\n",
    );
    let blocks = app().analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 2);
    assert!(blocks[0].validate_strict().is_err());
    blocks[1].validate_strict().unwrap();
}

#[test]
fn yaml_raw_body_is_literal_and_located_failures_preserve_siblings() {
    let text = concat!(
        "@startyaml\n",
        "# préface 🚀\n",
        "literal: |-\n",
        "  /' raw \x5c\n",
        "  @endyaml\n",
        "  !include raw.puml\n",
        "escaped: \"\\u00e9\\nline\"\n",
        "@endyaml\n",
    );
    let source = SourceFile::new("raw.puml", text);
    let doc = Document::scan(&source);
    assert_eq!(doc.blocks().len(), 1);
    assert_eq!(doc.blocks()[0].dialect, Dialect::Yaml);
    assert!(doc.comments().is_empty());
    let blocks = app().analyze(NOTATION, &source).unwrap();
    blocks[0].validate_strict().unwrap();
    let data = blocks[0].model::<StructuredData>().unwrap();
    assert!(
        matches!(&data.values[0].kind, ValueKind::String(text) if text == "/' raw \x5c\n@endyaml\n!include raw.puml")
    );
    assert!(matches!(&data.values[1].kind, ValueKind::String(text) if text == "é\nline"));
    assert_eq!(
        source.slice(&data.values[1].origin.authored),
        Some(r#""\u00e9\nline""#)
    );

    let source = SourceFile::new("malformed.puml", YAML_RECOVERY);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 2);
    assert!(!blocks[0].has_model());
    let error = &blocks[0].diagnostics()[0];
    assert_eq!(error.kind, DiagnosticKind::Syntax);
    assert_eq!(source.slice(error.source.as_ref().unwrap()), Some("b"));
    blocks[1].validate_strict().unwrap();
    assert!(blocks[1].model::<diagrs::sequence::Sequence>().is_some());

    for content in [
        "a: &anchor [*anchor]".to_owned(),
        "a: !tag value".to_owned(),
        "? [key]\n: value".to_owned(),
        "a: first\n---\nb: second".to_owned(),
        format!("a: {}0{}", "[".repeat(130), "]".repeat(130)),
    ] {
        let source = SourceFile::new(
            "unsupported.puml",
            format!("@startyaml\n{content}\n@endyaml\n{FILES}"),
        );
        let blocks = app().analyze(NOTATION, &source).unwrap();
        assert!(!blocks[0].has_model(), "accepted {content}");
        assert!(blocks[0].diagnostics()[0].source.is_some());
        assert!(blocks[1].model::<Files>().is_some());
    }
    let limited = app_with_limits(diagrs::plantuml::ExpansionLimits {
        max_output_bytes: 4,
        ..Default::default()
    });
    let blocks = limited
        .analyze(NOTATION, &SourceFile::new("limit.puml", YAML))
        .unwrap();
    assert_eq!(
        blocks[0].diagnostics()[0].kind,
        DiagnosticKind::ExpansionLimit
    );
}

#[cfg(feature = "data-render")]
#[test]
fn both_presenters_link_scene_occurrences_to_authored_tokens() {
    use diagrs::{
        data::presentation::{
            MeasuredOutline, Outline, OutlineElement, OutlineLayout, OutlinePresenter,
            PlacedOutline, Tables,
        },
        graphics::{Font, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, Paint},
        RenderOptions, RenderPipeline,
    };

    let mut app = app();
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    app.register_data_pipelines(font.clone()).unwrap();

    struct ShiftRight;
    impl LayoutEngine<MeasuredOutline, PlacedOutline> for ShiftRight {
        fn place(
            &self,
            measured: &MeasuredOutline,
            options: LayoutOptions,
        ) -> Result<LayoutOutput<PlacedOutline>, LayoutIssue> {
            assert_eq!(measured.rows[1].parent, Some(measured.rows[0].occurrence));
            let mut output = OutlineLayout.place(measured, options)?;
            for row in output.placement.rows.values_mut() {
                row.bounds.origin.x += 20.0;
                row.value_x += 20.0;
            }
            output.placement.size.width += 20.0;
            Ok(output)
        }
    }

    let mut file_pipeline = RenderPipeline::new(OutlinePresenter::files(font));
    file_pipeline.register_engine("outline", OutlineLayout);
    file_pipeline.register_engine("shifted", ShiftRight);
    file_pipeline.set_library_engine("outline");
    app.register_pipeline(file_pipeline).unwrap();

    let source = SourceFile::new("data.puml", format!("{FILES}{JSON}"));
    let blocks = app.analyze(NOTATION, &source).unwrap();
    let locations = |block, data| {
        let prepared = app.prepare(block, RenderOptions::default()).unwrap();
        assert_eq!(prepared.engine, "outline");

        prepared
            .scene
            .items
            .iter()
            .filter_map(|item| {
                let Paint::Text { .. } = item.paint else {
                    return None;
                };
                let id = item.occurrence.unwrap();
                let occurrence = if data {
                    prepared.view::<Tables>().unwrap().occurrence(id)
                } else {
                    prepared.view::<Outline>().unwrap().occurrence(id)
                }
                .unwrap();
                source
                    .slice(&occurrence.origin.authored)
                    .map(|text| (text, occurrence.element))
            })
            .collect::<Vec<_>>()
    };
    let files = locations(&blocks[0], false);
    assert_eq!(
        files.iter().map(|(text, _)| *text).collect::<Vec<_>>(),
        [
            "A",
            "same.txt",
            "readme.md",
            "nested",
            "code.rs",
            "B",
            "same.txt",
            "overview.txt"
        ]
    );
    assert_eq!(files[1].1, OutlineElement::FileEntry(EntryId(1)));
    assert_eq!(files[6].1, OutlineElement::FileEntry(EntryId(3)));
    let json = locations(&blocks[1], true);
    let key = json
        .iter()
        .position(|(text, _)| *text == r#""clé""#)
        .unwrap();
    let data = blocks[1].model::<StructuredData>().unwrap();
    let ValueKind::Object(root) = &data.values[data.root.0].kind else {
        panic!("expected root object")
    };
    let nested = root[0].value;
    let ValueKind::Object(members) = &data.values[nested.0].kind else {
        panic!("expected nested object")
    };
    assert_eq!(
        json[key].1,
        OutlineElement::ObjectKey {
            object: nested,
            index: 0
        }
    );
    assert_eq!(
        json[key + 1],
        (
            r#""ligne\n\"été\"""#,
            OutlineElement::DataValue(members[0].value)
        )
    );

    let standard = app.prepare(&blocks[0], RenderOptions::default()).unwrap();
    let shifted = app
        .prepare(
            &blocks[0],
            RenderOptions {
                engine: Some("shifted"),
                ..RenderOptions::default()
            },
        )
        .unwrap();
    assert_eq!(shifted.scene.size.width, standard.scene.size.width + 20.0);
}

#[test]
fn yaml_extensions_keep_authored_crlf_ranges_and_literal_payloads() {
    let source = SourceFile::new(
        "compatibility.puml",
        concat!(
            "@startyaml\n",
            "# édition 🚀\n",
            "[ouest] région  :\n",
            "  - [v2] tâche: % # authored percent\n",
            "  - [v3] préparé # authored item\n",
            "flow: [west,\n",
            "  [east], {\"[a]\": check}\n",
            "]\n",
            "literal: |-\n",
            "  [v2] tâche: %\n",
            "  @enduml\n",
            "quoted: \"start\n",
            "  [v2] tâche: %\n",
            "  @enduml\n",
            "  end\"\n",
            "  @enduml\n",
            "\n",
            "' trailing comment\n",
            "  @endyaml\n",
            "@startuml\nRook -> Finch : ping\n@enduml\n",
        )
        .replace('\n', "\r\n"),
    );
    let doc = Document::scan(&source);
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.blocks().len(), 2);
    assert!(source
        .slice(&doc.blocks()[0].body)
        .unwrap()
        .ends_with("  end\"\r\n"));

    let blocks = app().analyze(NOTATION, &source).unwrap();
    for block in &blocks {
        block.validate_strict().unwrap();
    }
    let data = blocks[0].model::<StructuredData>().unwrap();
    let ValueKind::Object(fields) = &data.values[data.root.0].kind else {
        panic!("expected a mapping");
    };
    assert_eq!(
        fields
            .iter()
            .map(|field| field.key.as_str())
            .collect::<Vec<_>>(),
        ["[ouest] région", "flow", "literal", "quoted"]
    );
    assert_eq!(
        source.slice(&fields[0].key_origin.authored),
        Some("[ouest] région")
    );
    let ValueKind::Array(items) = &data.values[fields[0].value.0].kind else {
        panic!("expected a sequence");
    };
    let item = &data.values[items[1].0];
    assert!(matches!(&item.kind, ValueKind::String(value) if value == "[v3] préparé"));
    assert_eq!(source.slice(&item.origin.authored), Some("[v3] préparé"));
    let ValueKind::Object(row) = &data.values[items[0].0].kind else {
        panic!("expected a mapping");
    };
    assert_eq!(row[0].key, "[v2] tâche");
    assert_eq!(
        source.slice(&row[0].key_origin.authored),
        Some("[v2] tâche")
    );
    let percent = &data.values[row[0].value.0];
    assert_eq!(source.slice(&percent.origin.authored), Some("%"));
    assert!(matches!(&percent.kind, ValueKind::String(value) if value == "%"));
    assert!(
        matches!(&data.values[fields[1].value.0].kind, ValueKind::Array(items) if items.len() == 3)
    );
    assert!(
        matches!(&data.values[fields[2].value.0].kind, ValueKind::String(value) if value == "[v2] tâche: %\n@enduml")
    );
    let quote = &data.values[fields[3].value.0];
    assert!(
        matches!(&quote.kind, ValueKind::String(value) if value == "start [v2] tâche: % @enduml end")
    );
    assert_eq!(
        source.slice(&quote.origin.authored),
        Some("\"start\r\n  [v2] tâche: %\r\n  @enduml\r\n  end\"")
    );
    assert!(blocks[1].model::<diagrs::sequence::Sequence>().is_some());
}

#[test]
fn yaml_legacy_close_preserves_recovery_and_rejects_flow_extensions() {
    for body in ["known: %\ninvalid: [broken", "invalid: {value: %\n}"] {
        let source = SourceFile::new(
            "malformed-compatibility.puml",
            format!("@startyaml\n{body}\n@enduml\n@endyaml\n{FILES}"),
        );
        let blocks = app().analyze(NOTATION, &source).unwrap();
        assert_eq!(blocks.len(), 2);
        assert!(blocks[0].validate_strict().is_err());
        assert_eq!(blocks[0].diagnostics()[0].kind, DiagnosticKind::Syntax);
        assert!(blocks[0].diagnostics()[0].source.is_some());
        blocks[1].validate_strict().unwrap();
        assert!(blocks[1].model::<Files>().is_some());
    }
}

#[test]
fn yaml_highlight_commands_preserve_comments_literals_and_recovery() {
    use diagrs::data::Presentation;

    let text = concat!(
        "@startyaml\n",
        "#highlight target\n",
        "<style>\n",
        "  ' A comment in the style block\n",
        "  node {\n",
        "    highlight {\n",
        "      BackgroundColor #EAB47C\n",
        "    }\n",
        "  }\n",
        "</style>\n",
        "# Ordinary YAML comment\n",
        "target: true # authored inline comment\n",
        "literal: |-\n",
        "  #highlight literal\n",
        "  <style>\n",
        "  @endyaml\n",
        "  !include raw.puml\n",
        "quoted: \"start\n",
        "  #highlight quoted\n",
        "  end\"\n",
        "  @endyaml\n",
        "@startjson\n",
        "#highlight broken\n",
        "{\"broken\": ]}\n",
        "@endjson\n",
        "@startuml\n",
        "Alice -> Bob : sibling\n",
        "@enduml\n",
    )
    .replace('\n', "\r\n");
    let source = SourceFile::new("highlight-literals.puml", text);
    let blocks = app().analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 3);
    blocks[0].validate_strict().unwrap();
    assert!(!blocks[1].has_model());
    assert_eq!(blocks[1].diagnostics()[0].kind, DiagnosticKind::Syntax);
    assert!(blocks[2].model::<diagrs::sequence::Sequence>().is_some());

    let data = blocks[0].model::<StructuredData>().unwrap();
    assert!(matches!(data.values[0].kind, ValueKind::Boolean(true)));
    assert!(matches!(&data.values[1].kind, ValueKind::String(text)
        if text == "#highlight literal\n<style>\n@endyaml\n!include raw.puml"));
    let quote = &data.values[2];
    assert!(
        matches!(&quote.kind, ValueKind::String(text) if text == "start #highlight quoted end")
    );
    assert_eq!(
        source.slice(&quote.origin.authored),
        Some("\"start\r\n  #highlight quoted\r\n  end\"")
    );
    let presentation = blocks[0].presentation::<Presentation>().unwrap();
    assert_eq!(presentation.row_highlights.len(), 1);
    let paint = &presentation.row_highlights[&diagrs::data::ValueId(0)];
    assert_eq!(
        source.slice(&paint.origin.authored),
        Some("#highlight target")
    );
    assert_eq!(
        source.slice(&paint.fill.origin.authored),
        Some("BackgroundColor #EAB47C")
    );
}

#[cfg(feature = "data-render")]
#[test]
fn highlighted_rows_keep_view_occurrences_and_portable_facts() {
    use diagrs::{
        data::presentation::Tables,
        graphics::{Color, Font, Paint, PathFill},
        RenderOptions,
    };

    let mut app = app();
    app.register_data_pipelines(
        Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap(),
    )
    .unwrap();
    let lime = Color(204, 255, 2);
    let peach = Color(234, 180, 124);
    let blue = Color(32, 85, 131);
    let cases: [(&str, &[(&str, Color, u8)]); 5] = [
        (
            include_str!("../../plantuml-data-highlights/yaml-default.puml"),
            &[("Cedar", lime, 255), ("50", lime, 255)],
        ),
        (
            include_str!("../../plantuml-data-highlights/json-styled.puml"),
            &[
                ("true", peach, 255),
                ("5", peach, 255),
                ("7", peach, 255),
                ("8", peach, 255),
                ("10", peach, 255),
                ("13", peach, 255),
                ("false", peach, 255),
                ("12", blue, 128),
            ],
        ),
        (
            include_str!("../../plantuml-data-highlights/yaml-styled.puml"),
            &[
                ("true", peach, 255),
                ("5", peach, 255),
                ("false", peach, 255),
                ("12", blue, 128),
            ],
        ),
        (
            include_str!("../../plantuml-data-highlights/json-root-array.puml"),
            &[("null", lime, 255), ("3", lime, 255)],
        ),
        (
            include_str!("../../plantuml-data-highlights/yaml-root-array.puml"),
            &[("null", lime, 255), ("3", lime, 255)],
        ),
    ];
    for (text, expected) in cases {
        let mut in_style = false;
        let control: String = text
            .split_inclusive('\n')
            .map(|line| {
                in_style |= line.trim() == "<style>";
                let blank = in_style || line.starts_with("#highlight ");
                in_style &= line.trim() != "</style>";
                if blank {
                    format!("{}\n", " ".repeat(line.len() - 1))
                } else {
                    line.to_owned()
                }
            })
            .collect();
        let source = SourceFile::new("compare.puml", text);
        let control = SourceFile::new("compare.puml", control);
        for view in [InspectionView::Ast, InspectionView::Model] {
            let facts = |input| {
                serde_json::to_value(
                    app.inspect_versioned(NOTATION, input, view, InspectionVersion::V2)
                        .unwrap(),
                )
                .unwrap()
            };
            assert_eq!(facts(&source), facts(&control));
        }
        let prepare = |input| {
            let blocks = app.analyze(NOTATION, input).unwrap();
            blocks[0].validate_strict().unwrap();
            app.prepare(&blocks[0], RenderOptions::default()).unwrap()
        };
        let prepared = prepare(&source);
        let control = prepare(&control);
        assert_eq!(prepared.scene.size, control.scene.size);
        let tables = prepared.view::<Tables>().unwrap();
        let mut highlighted = Vec::new();
        let mut plain_items = control.scene.items.iter();
        for item in &prepared.scene.items {
            let paint = match item.paint {
                Paint::Path {
                    fill: Some(color),
                    stroke: None,
                    ..
                } if [lime, peach].contains(&color) => Some((color, 255)),
                Paint::StyledPath {
                    fill: Some(PathFill::SolidAlpha { color, opacity }),
                    ..
                } => Some((color, opacity)),
                _ => None,
            };
            if let Some((color, opacity)) = paint {
                let occurrence = tables.occurrence(item.occurrence.unwrap()).unwrap();
                highlighted.push((
                    source.slice(&occurrence.origin.authored).unwrap(),
                    color,
                    opacity,
                ));
            } else {
                assert_eq!(item.occurrence, plain_items.next().unwrap().occurrence);
            }
        }
        assert!(plain_items.next().is_none());
        assert_eq!(highlighted, expected);
    }
}
