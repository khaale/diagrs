use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use diagrs::{
    plantuml::{Document, InputOptions, InputPermissions},
    structural::Structural,
    DiagnosticKind, SourceFile,
};

const BLOCKS: &str = include_str!("../fixtures/include-selection/blocks.puml");
const PARTS: &str = include_str!("../fixtures/include-selection/defs/parts.iuml");
const LEAF: &str = include_str!("../fixtures/include-selection/defs/leaf.iuml");
const LOCAL: InputOptions = InputOptions {
    permissions: InputPermissions {
        local_files: true,
        bundled_libraries: false,
        urls: false,
        macros_and_procedures: false,
        functions_and_expressions: false,
        conditionals: false,
        loops: false,
    },
    limits: diagrs::plantuml::ExpansionLimits {
        max_depth: 32,
        max_operations: 10_000,
        max_output_bytes: 8 * 1024 * 1024,
    },
};

#[test]
fn selects_blocks_and_ordered_subparts_with_original_byte_spans() {
    let source = SourceFile::new(
        "input.puml",
        "@startuml\n!include blocks.puml!detail\n!include blocks.puml!0\n!includesub defs/parts.iuml!network\n@enduml\n",
    );
    let requests = Mutex::new(Vec::new());
    let resolver = |including: &Path, relative: &Path| {
        requests
            .lock()
            .unwrap()
            .push((including.to_owned(), relative.to_owned()));
        let path = including.parent()?.join(relative);
        let text = match path.to_str()? {
            "blocks.puml" => BLOCKS,
            "defs/parts.iuml" => PARTS,
            "defs/leaf.iuml" => LEAF,
            _ => return None,
        };
        Some(SourceFile::new(path, text))
    };
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, LOCAL)
        .unwrap();
    assert_eq!(
        expanded.text().text(),
        concat!(
            "component \"Сервис\" as Service\n",
            "component \"Не выбран\" as Other\n",
            "component \"Клиент\" as Client\n",
            "component \"Хранилище\" as Store\n",
            "Client --> Store : чтение\n",
        ),
    );
    let block = expanded.analyze();
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Structural>().unwrap();
    assert_eq!(model.elements().len(), 4);
    let store = model
        .elements()
        .iter()
        .find(|e| e.name == "Хранилище")
        .unwrap();
    assert_eq!(store.origin.authored.path(), Path::new("defs/leaf.iuml"));
    assert_eq!(
        store.origin.authored.bytes().start,
        LEAF.find("component").unwrap()
    );
    assert_eq!(
        expanded.authored_slice(&store.origin.authored),
        Some("component \"Хранилище\" as Store")
    );
    assert_eq!(store.origin.includes.len(), 2);
    assert_eq!(
        source.slice(&store.origin.includes[0]),
        Some("!includesub defs/parts.iuml!network")
    );
    assert_eq!(
        expanded.authored_slice(&store.origin.includes[1]),
        Some("!include leaf.iuml")
    );
    assert_eq!(
        *requests.lock().unwrap(),
        [
            ("input.puml".into(), "blocks.puml".into()),
            ("input.puml".into(), "blocks.puml".into()),
            ("input.puml".into(), "defs/parts.iuml".into()),
            ("defs/parts.iuml".into(), "leaf.iuml".into()),
        ],
    );
}

#[test]
fn repetition_and_cycles_use_the_resolved_snapshot_and_selected_body() {
    let source = SourceFile::new(
        "input.puml",
        concat!(
            "@startuml\n",
            "!include alias.puml!one\n",
            "!include_once actual.puml!1\n",
            "!include_many alias.puml!two\n",
            "@enduml\n",
        ),
    );
    let resolver = |_: &Path, relative: &Path| {
        assert!(matches!(
            relative.to_str(),
            Some("alias.puml" | "actual.puml")
        ));
        Some(SourceFile::new(
            "actual.puml",
            concat!(
                "@startuml(id=one)\n!include actual.puml!two\n@enduml\n",
                "@startuml(id=two)\ncomponent Leaf\n!include alias.puml!1\n@enduml\n",
            ),
        ))
    };
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, LOCAL)
        .unwrap();
    assert_eq!(expanded.text().text().matches("component Leaf").count(), 3);
    let diagnostics: Vec<_> = expanded.diagnostics().collect();
    assert_eq!(diagnostics.len(), 3);
    for diagnostic in diagnostics {
        assert_eq!(diagnostic.kind, DiagnosticKind::Include);
        assert!(diagnostic.message.contains("Recursive"));
        let span = diagnostic.source.as_ref().unwrap();
        assert_eq!(span.path(), Path::new("actual.puml"));
        assert_eq!(expanded.authored_slice(span), Some("!include alias.puml!1"));
    }
}

#[test]
fn missing_and_denied_selections_are_located_and_leave_sibling_blocks_valid() {
    let source = SourceFile::new(
        "input.puml",
        "@startuml\n!include blocks.puml!9\n!includesub parts.iuml!absent\n@enduml\n@startuml\ncomponent Sibling\n@enduml\n",
    );
    let requests = Mutex::new(Vec::<PathBuf>::new());
    let resolver = |_: &Path, target: &Path| {
        requests.lock().unwrap().push(target.to_owned());
        Some(SourceFile::new(
            target,
            if target == Path::new("blocks.puml") {
                BLOCKS
            } else {
                PARTS
            },
        ))
    };
    let doc = Document::scan(&source);
    let denied = doc.expand(0, &resolver).unwrap();
    assert!(requests.lock().unwrap().is_empty());
    let allowed = doc.expand_with_options(0, &resolver, LOCAL).unwrap();
    for (expanded, kind) in [
        (&denied, DiagnosticKind::PolicyDenied),
        (&allowed, DiagnosticKind::Include),
    ] {
        let spans: Vec<_> = expanded
            .diagnostics()
            .map(|diagnostic| {
                assert_eq!(diagnostic.kind, kind);
                source.slice(diagnostic.source.as_ref().unwrap()).unwrap()
            })
            .collect();
        assert_eq!(
            spans,
            ["!include blocks.puml!9", "!includesub parts.iuml!absent"]
        );
    }
    assert_eq!(requests.lock().unwrap().len(), 2);
    assert!(doc
        .expand(1, &resolver)
        .unwrap()
        .analyze()
        .validate_strict()
        .is_ok());
}

#[test]
fn same_document_subpart_executes_then_replays_its_latest_definition() {
    let source = SourceFile::new(
        "input.puml",
        concat!(
            "@startuml\n",
            "!startsub unit\ncomponent First\n!endsub\n",
            "!startsub unit\ncom/'''gap'''/ponent Second\n!endsub\n",
            "!includesub unit\n",
            "@enduml\n",
        ),
    );
    let resolver = |_: &Path, _: &Path| panic!("same-document subpart resolved a file");
    let expanded = Document::scan(&source).expand(0, &resolver).unwrap();
    assert_eq!(
        expanded.text().text(),
        "component First\ncomponent Second\ncomponent Second\n"
    );
    let replayed = &expanded.origin_map()[2];
    assert_eq!(
        source.slice(&replayed.origin.authored),
        Some("com/'''gap'''/ponent Second")
    );
    assert_eq!(
        expanded
            .authored_fragments(&replayed.expanded)
            .unwrap()
            .iter()
            .map(|span| source.slice(span).unwrap())
            .collect::<Vec<_>>(),
        ["com", "ponent Second"]
    );
    assert_eq!(
        source.slice(&replayed.origin.includes[0]),
        Some("!includesub unit")
    );
    assert!(expanded.analyze().validate_strict().is_ok());
}

#[test]
fn subpart_replay_keeps_both_definition_and_replay_ancestry() {
    let source = SourceFile::new(
        "input.puml",
        "@startuml\n!include defs.iuml\n!includesub example\n@enduml\n",
    );
    let resolver = |_: &Path, target: &Path| {
        assert_eq!(target, Path::new("defs.iuml"));
        Some(SourceFile::new(
            target,
            concat!(
                "!startsub example\ncomponent Unit\n!endsub\n",
                "!includesub example\n",
            ),
        ))
    };
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, LOCAL)
        .unwrap();
    assert!(expanded.analyze().validate_strict().is_ok());
    let expected = [
        [("input.puml", "!include defs.iuml")].as_slice(),
        [
            ("input.puml", "!include defs.iuml"),
            ("defs.iuml", "!includesub example"),
        ]
        .as_slice(),
        [
            ("input.puml", "!include defs.iuml"),
            ("input.puml", "!includesub example"),
        ]
        .as_slice(),
    ];
    assert_eq!(expanded.origin_map().len(), expected.len());
    for (entry, expected) in expanded.origin_map().iter().zip(expected) {
        assert_eq!(
            expanded.authored_slice(&entry.origin.authored),
            Some("component Unit")
        );
        let includes: Vec<_> = entry
            .origin
            .includes
            .iter()
            .map(|site| {
                (
                    site.path().to_str().unwrap(),
                    expanded.authored_slice(site).unwrap(),
                )
            })
            .collect();
        assert_eq!(includes, expected);
    }
}

#[test]
fn named_frames_are_shared_by_the_document_and_include_scanners() {
    let source = SourceFile::new(
        "input.puml",
        concat!(
            "@startuml(id=first)\n!include input.puml!second\n@enduml\n",
            "@startuml(id=second)\ncomponent Second\n@enduml\n",
        ),
    );
    let resolver = |_: &Path, target: &Path| {
        assert_eq!(target, Path::new("input.puml"));
        Some(source.clone())
    };
    let document = Document::scan(&source);
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.blocks().len(), 2);
    let first = document.expand_with_options(0, &resolver, LOCAL).unwrap();
    assert!(first.analyze().validate_strict().is_ok());
    assert_eq!(first.text().text(), "component Second\n");
    assert_eq!(
        source.slice(&first.origin_map()[0].origin.includes[0]),
        Some("!include input.puml!second")
    );
    assert!(document
        .expand(1, &resolver)
        .unwrap()
        .analyze()
        .validate_strict()
        .is_ok());
}

#[test]
fn included_opening_keywords_distinguish_inline_splices_from_continuations() {
    let source = SourceFile::new(
        "input.puml",
        "@startuml\n!include probe.iuml\ncomponent Main\n@enduml\n",
    );
    for (opening, selected) in [
        ("@sta/'''gap'''/rtuml", "component Valid"),
        ("/' prefix '/ @startuml", "component Valid"),
        ("@st/'''gap'''/a\\\nrtuml", "component Valid"),
        ("@sta\\\nrtuml", "component First"),
        ("@sta\\\nrt/'''gap'''/uml", "component First"),
        ("@startuml/'''suffix'''/", "component First"),
    ] {
        let probe = SourceFile::new(
            "probe.iuml",
            format!(
                "{opening}\ncomponent First\n@enduml\n@startuml(id=real)\ncomponent Valid\n@enduml\n"
            ),
        );
        let resolver = |_: &Path, path: &Path| {
            assert_eq!(path, Path::new("probe.iuml"));
            Some(probe.clone())
        };
        let expanded = Document::scan(&source)
            .expand_with_options(0, &resolver, LOCAL)
            .unwrap();
        assert_eq!(
            expanded.text().text(),
            format!("{selected}\ncomponent Main\n")
        );
        assert!(expanded.analyze().validate_strict().is_ok());
    }
}

#[test]
fn malformed_external_subpart_is_located_in_the_snapshot() {
    let source = SourceFile::new(
        "input.puml",
        "@startuml\n!includesub invalid.iuml!example\n@enduml\n",
    );
    let resolver = |_: &Path, target: &Path| {
        assert_eq!(target, Path::new("invalid.iuml"));
        Some(SourceFile::new(
            target,
            concat!(
                "' 入口\n!startsub not-valid\ncomponent Ignore\n!endsub\n",
                "!startsub example\ncomponent Leaf\n!endsub\n",
            ),
        ))
    };
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, LOCAL)
        .unwrap();
    let diagnostic = expanded.diagnostics().next().unwrap();
    assert_eq!(diagnostic.kind, DiagnosticKind::Syntax);
    let span = diagnostic.source.as_ref().unwrap();
    assert_eq!(span.path(), Path::new("invalid.iuml"));
    assert_eq!(span.bytes().start, "' 入口\n".len());
    assert_eq!(expanded.authored_slice(span), Some("!startsub not-valid"));
    assert!(!expanded.text().text().contains("component"));
}
