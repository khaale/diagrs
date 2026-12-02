use std::path::Path;

use diagrs::{
    plantuml::{
        ast::{shared::Command, NodeKind},
        Dialect, Document, InputOptions, InputPermissions, PlantUml, NOTATION,
    },
    sequence::{Presentation, Sequence},
    Application, DiagnosticKind, Frontend, SourceFile,
};

const ORDERED: &str = include_str!("../fixtures/framing/ordered.puml");
const RECOVERY: &str = include_str!("../fixtures/framing/recovery.puml");
const RAW: &str = include_str!("../fixtures/framing/raw.puml");
const LITERAL: &str = include_str!("../fixtures/framing/literal.puml");

fn no_include(_: &Path, _: &Path) -> Option<SourceFile> {
    panic!("literal payload must not resolve resources");
}

#[test]
fn uml_aliases_own_their_authored_ranges_and_keep_siblings() {
    let source = SourceFile::new("ordered.puml", ORDERED);
    let doc = Document::scan(&source);
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.blocks().len(), 3);
    for (block, closer) in doc.blocks().iter().zip(["@end", "@endyml", "@enduml"]) {
        assert_eq!(block.dialect, Dialect::Uml);
        assert!(block.is_closed());
        assert_eq!(
            block.span.bytes().end - block.body.bytes().end,
            closer.len()
        );
        assert!(source.slice(&block.span).unwrap().ends_with(closer));
    }
    let comments: Vec<_> = doc
        .comments()
        .iter()
        .map(|span| source.slice(span).unwrap())
        .collect();
    assert_eq!(
        comments,
        ["' @end", "/' @endyml '/", "' comment between lines"]
    );
    let blocks = PlantUml::new(no_include).analyze(&source).unwrap();
    assert_eq!(blocks.len(), 3);
    for block in &blocks {
        block.validate_strict().unwrap();
    }
    let presentation = blocks[2].presentation::<Presentation>().unwrap();
    let notes = &presentation.document.annotations;
    assert_eq!(notes[0].text, "!!! First parcel\n\nSecond parcel !!!");
    let blank = ORDERED.find("\n\nSecond parcel").unwrap() + 1;
    let rich = notes[0].rich.as_ref().unwrap();
    assert_eq!(rich.plain_text(), notes[0].text);
    assert!(rich.blocks[0].origins.iter().any(|origin| {
        origin
            .source
            .as_ref()
            .is_some_and(|span| span.bytes() == (blank..blank))
    }));
    assert_eq!(notes[1].text, "!!! One parcel !!!");
    assert_eq!(notes[0].placement, "right");
    assert_eq!(notes[1].placement, "left");
}

#[test]
fn jaws_payload_keeps_utf8_splices_and_inert_text_with_or_without_grants() {
    let source = SourceFile::new("literal.puml", LITERAL.replace('\n', "\r\n"));
    let doc = Document::scan(&source);
    let expanded = doc.expand(0, &no_include).unwrap();
    let ast = expanded.parse();
    let fragments: Vec<Vec<_>> = ast
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Shared(Command::TextLine(_))))
        .map(|node| {
            expanded
                .authored_fragments(&node.span)
                .unwrap()
                .iter()
                .map(|span| source.slice(span).unwrap())
                .collect()
        })
        .collect();
    assert_eq!(
        fragments,
        [
            vec!["!!! Café", " reçu"],
            vec!["!include ignored.puml"],
            vec!["<img:ignored.png>"],
            vec!["$unknown"],
            vec!["Path ends in \\"],
            vec!["Dernière ligne !!!"],
        ]
    );
    for permissions in [
        InputPermissions::default(),
        InputPermissions {
            local_files: true,
            urls: true,
            bundled_libraries: true,
            macros_and_procedures: true,
            functions_and_expressions: true,
            ..InputPermissions::default()
        },
    ] {
        let block = PlantUml::with_options(
            no_include,
            InputOptions {
                permissions,
                ..InputOptions::default()
            },
        )
        .analyze(&source)
        .unwrap()
        .pop()
        .unwrap();
        block.validate_strict().unwrap();
        assert_eq!(block.model::<Sequence>().unwrap().participants().count(), 2);
        let document = &block.presentation::<Presentation>().unwrap().document;
        assert!(document.references.is_empty());
        let note = &document.annotations[0];
        let text = concat!(
            "!!! Café reçu\n!include ignored.puml\n<img:ignored.png>\n",
            "$unknown\nPath ends in \\\nDernière ligne !!!",
        );
        assert_eq!(note.text, text);
        let rich = note.rich.as_ref().unwrap();
        assert_eq!(rich.plain_text(), text);
        assert!(rich.blocks[0].origins.iter().any(|origin| {
            origin.source.as_ref().and_then(|span| source.slice(span)) == Some("Dernière ligne !!!")
        }));
    }
}

#[test]
fn jaws_literal_scope_survives_procedure_replay_and_ends_with_the_note() {
    let source = SourceFile::new(
        "procedure.puml",
        concat!(
            "@startuml\nRider -> Depot : scan\n",
            "!procedure $stamp()\n",
            "note right #pink\n!!! stamp\n!endprocedure\n!include ignored.puml\nlast !!!\nend note\n",
            "!endprocedure\n$stamp()\n",
            "!include denied.puml\n",
            "@enduml\n",
        ),
    );
    let frontend = PlantUml::with_options(
        no_include,
        InputOptions {
            permissions: InputPermissions {
                macros_and_procedures: true,
                ..InputPermissions::default()
            },
            ..InputOptions::default()
        },
    );
    let blocks = frontend.analyze(&source).unwrap();
    let [error] = blocks[0].diagnostics() else {
        panic!("only the directive outside the note should be diagnosed");
    };
    assert_eq!(error.kind, DiagnosticKind::PolicyDenied);
    assert_eq!(
        source.slice(error.source.as_ref().unwrap()),
        Some("!include denied.puml")
    );
    let note = &blocks[0]
        .presentation::<Presentation>()
        .unwrap()
        .document
        .annotations[0];
    assert_eq!(
        note.text,
        "!!! stamp\n!endprocedure\n!include ignored.puml\nlast !!!"
    );
}

#[test]
fn only_actual_uml_boundaries_end_literal_payload_scope() {
    let source = SourceFile::new(
        "literal-frames.puml",
        concat!(
            "@startuml\nRider -> Depot : scan\n",
            "note right #pink\n!!! first\n",
            "@endjson\n@endcreole\n@star/'''join'''/tuml\n",
            "!include ignored.puml\nlast !!!\nend note\n@end",
            "\n@startuml\nRider -> Depot : sibling\n@enduml\n",
        ),
    );
    let doc = Document::scan(&source);
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.blocks().len(), 2);
    let blocks = PlantUml::with_options(
        no_include,
        InputOptions {
            permissions: InputPermissions {
                local_files: true,
                ..InputPermissions::default()
            },
            ..InputOptions::default()
        },
    )
    .analyze(&source)
    .unwrap();
    for block in &blocks {
        block.validate_strict().unwrap();
    }
    let note = &blocks[0]
        .presentation::<Presentation>()
        .unwrap()
        .document
        .annotations[0];
    assert_eq!(
        note.text,
        "!!! first\n@endjson\n@endcreole\n@startuml\n!include ignored.puml\nlast !!!"
    );
}

#[test]
fn existing_annotation_and_sprite_bodies_own_note_like_text() {
    for (open, close) in [("title", "end title"), ("legend right", "endlegend")] {
        let source = SourceFile::new(
            "existing-text.puml",
            format!("@startuml\nRider -> Depot : scan\n{open}\nnote right #pink\n!!! first\nlast !!!\n{close}\nnote right #pink\n!!! real note !!!\nend note\n@enduml\n"),
        );
        let blocks = PlantUml::new(no_include).analyze(&source).unwrap();
        let [diagnostic] = blocks[0].diagnostics() else {
            panic!("only the existing preprocessor diagnostic is expected");
        };
        assert_eq!(diagnostic.message, "Unsupported preprocessor directive");
        let annotations = &blocks[0]
            .presentation::<Presentation>()
            .unwrap()
            .document
            .annotations;
        assert_eq!(annotations[0].text, "note right #pink\nlast !!!");
        assert_eq!(annotations[1].text, "!!! real note !!!");
    }

    let source = SourceFile::new(
        "artwork.puml",
        concat!(
            "@startuml\nRider -> Depot : scan\n",
            "sprite $parcel <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"12\" height=\"12\">\n",
            "<!--\nnote right #pink\n!!! first\nlast !!!\n-->\n",
            "<rect x=\"0\" y=\"0\" width=\"12\" height=\"12\" fill=\"pink\" />\n</svg>\n",
            "Depot -> Rider : after <$parcel>\n@enduml\n",
        ),
    );
    let blocks = PlantUml::new(no_include).analyze(&source).unwrap();
    blocks[0].validate_strict().unwrap();
    let document = &blocks[0].presentation::<Presentation>().unwrap().document;
    assert!(document.annotations.is_empty());
    assert!(document.sprites[0].data.contains("!!! first\nlast !!!"));
}

#[test]
fn skipped_tim_bodies_do_not_claim_the_following_note() {
    let source = SourceFile::new(
        "tim-boundaries.puml",
        concat!(
            "@startuml\n",
            "!if 0\ntitle\n!else\nRider -> Depot : scan\n!endif\n",
            "!procedure $unused()\nlegend\n!endprocedure\n",
            "note right #pink\n!!! first\n!include ignored.puml\nlast !!!\nend note\n@enduml\n",
        ),
    );
    let blocks = PlantUml::with_options(
        no_include,
        InputOptions {
            permissions: InputPermissions {
                local_files: true,
                macros_and_procedures: true,
                conditionals: true,
                functions_and_expressions: true,
                ..InputPermissions::default()
            },
            ..InputOptions::default()
        },
    )
    .analyze(&source)
    .unwrap();
    blocks[0].validate_strict().unwrap();
    let document = &blocks[0].presentation::<Presentation>().unwrap().document;
    assert_eq!(
        document.annotations[0].text,
        "!!! first\n!include ignored.puml\nlast !!!"
    );
}

#[test]
fn malformed_closer_and_unclosed_note_keep_the_valid_sibling() {
    let source = SourceFile::new("recovery.puml", RECOVERY);
    let doc = Document::scan(&source);
    assert!(doc.diagnostics().is_empty());
    assert!(doc.blocks().iter().all(|block| block.is_closed()));
    let blocks = PlantUml::new(no_include).analyze(&source).unwrap();
    assert_eq!(blocks.len(), 3);
    let malformed = blocks[0].validate_strict().unwrap_err();
    assert_eq!(
        source.slice(malformed[0].source.as_ref().unwrap()),
        Some("@ENDYML")
    );
    let note = blocks[1].validate_strict().unwrap_err();
    assert!(note
        .iter()
        .any(|error| error.kind == DiagnosticKind::Syntax));
    blocks[2].validate_strict().unwrap();
    assert!(blocks[2].model::<Sequence>().is_some());
}

#[test]
fn standalone_data_keeps_its_raw_body_and_canonical_delimiters() {
    let source = SourceFile::new("raw.puml", RAW);
    let doc = Document::scan(&source);
    assert!(doc.diagnostics().is_empty());
    assert!(doc.comments().is_empty());
    for (block, (dialect, body)) in doc.blocks().iter().zip([
        (Dialect::Yaml, "value: |-\n  @end\n  @endyml\n  !!!\n"),
        (Dialect::Json, "{\"value\":\"@end @endyml !!!\"}\n"),
        (
            Dialect::Files,
            "/documents/@end\n/documents/@endyml\n/documents/!!!\n",
        ),
    ]) {
        assert_eq!(block.dialect, dialect);
        assert_eq!(source.slice(&block.body), Some(body));
    }
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::new(no_include));
    app.register_data_families().unwrap();
    app.register_family::<Sequence>().unwrap();
    let blocks = app.analyze(NOTATION, &source).unwrap();
    assert_eq!(blocks.len(), 4);
    for block in blocks {
        block.validate_strict().unwrap();
    }
}
