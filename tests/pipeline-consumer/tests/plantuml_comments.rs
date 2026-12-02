use std::{path::Path, sync::Mutex};

use diagrs::{
    plantuml::{Document, InputOptions, InputPermissions, PlantUml},
    sequence::{Presentation, Sequence},
    structural::Structural,
    DiagnosticKind, Frontend, SourceFile,
};

const SPLIT: &str = include_str!("../fixtures/comments/split.puml");
const BOUNDARIES: &str = include_str!("../fixtures/comments/boundaries.puml");
const INCLUDED: &str = include_str!("../fixtures/comments/included.iuml");

fn no_include(_: &Path, _: &Path) -> Option<SourceFile> {
    panic!("unexpected resource resolution");
}

#[test]
fn continued_or_commented_preamble_does_not_create_an_opening_marker() {
    for opening in [
        "@sta\\\nrtuml",
        "@sta/'''gap'''/rtuml",
        "/' prefix '/ @startuml",
    ] {
        let source = SourceFile::new(
            "preamble.puml",
            format!(
                "{opening}\ncomponent Here\n@enduml\n@startuml(sibling.svg)\ncomponent Sibling\n@enduml\n"
            ),
        );
        let document = Document::scan(&source);
        assert_eq!(document.blocks().len(), 1, "{opening}");
        let sibling = document.expand(0, &no_include).unwrap().analyze();
        assert!(sibling.validate_strict().is_ok());
        assert_eq!(
            sibling.model::<Structural>().unwrap().elements()[0].name,
            "Sibling"
        );
    }
}

#[test]
fn split_commands_retain_utf8_fragments_and_block_local_recovery() {
    // Exercise authored bytes and line offsets independently of platform newlines.
    let text = SPLIT.replace('\n', "\r\n");
    let source = SourceFile::new("split.puml", &text);
    let doc = Document::scan(&source);
    assert_eq!(doc.blocks().len(), 3);
    assert!(doc.diagnostics().is_empty());
    assert_eq!(
        doc.comments()
            .iter()
            .map(|span| source.slice(span).unwrap())
            .collect::<Vec<_>>(),
        ["/'''keyword'''/", "/'''arrow-2'''/", "/'''gap'''/"]
    );

    let expanded = doc.expand(0, &no_include).unwrap();
    let ast = expanded.parse();
    assert_eq!(ast.nodes().len(), 3);
    for (node, visible, expected) in [
        (
            &ast.nodes()[0],
            "component \"Café\" as A",
            ["com", "ponent \"Café\" as A"],
        ),
        (&ast.nodes()[2], "A --> B : livré", ["A -", "-> B : livré"]),
    ] {
        assert_eq!(expanded.text().slice(&node.span), Some(visible));
        let fragments = expanded.authored_fragments(&node.span).unwrap();
        assert_eq!(
            fragments
                .iter()
                .map(|span| source.slice(span).unwrap())
                .collect::<Vec<_>>(),
            expected
        );
    }
    let report = ast.analyze();
    assert!(report.validate_strict().is_ok());
    let model = report.model::<Structural>().unwrap();
    assert_eq!(model.elements()[0].name, "Café");
    assert_eq!(model.relations().len(), 1);

    let invalid = doc.expand(1, &no_include).unwrap();
    let suffix = "???";
    let offset = invalid.text().text().find(suffix).unwrap();
    let span = invalid.text().span(offset..offset + suffix.len()).unwrap();
    let fragments = invalid.authored_fragments(&span).unwrap();
    assert_eq!(fragments[0].bytes().start, text.find(suffix).unwrap());
    assert_eq!(source.slice(&fragments[0]), Some(suffix));
    let report = invalid.analyze();
    let diagnostics = report.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    let authored = diagnostics[0].source.as_ref().unwrap();
    assert_eq!(
        authored.bytes().end,
        text.find(suffix).unwrap() + suffix.len()
    );
    assert_eq!(
        source.slice(authored),
        Some("component \"Échec\" /'''gap'''/ as C ???")
    );
    let model = report.model::<Structural>().unwrap();
    assert_eq!(model.elements()[0].name, "Recovery");

    let sibling = doc.expand(2, &no_include).unwrap().analyze();
    assert!(sibling.validate_strict().is_ok());
    assert_eq!(
        sibling.model::<Structural>().unwrap().elements()[0].name,
        "Sibling"
    );
}

#[test]
fn ordinary_comments_and_special_splices_follow_distinct_lexical_rules() {
    let source = SourceFile::new("boundaries.puml", BOUNDARIES);
    let doc = Document::scan(&source);
    let comments: Vec<_> = doc
        .comments()
        .iter()
        .map(|span| source.slice(span).unwrap())
        .collect();
    assert!(comments.contains(&"/' both '/ component Hidden /' boundaries '/"));
    assert!(comments.contains(&"/'''tag'''/"));
    assert!(comments.contains(&"' skipped continuation line"));
    assert!(comments.contains(&"discard this"));
    assert!(!comments.contains(&"/' raw '/"));

    let expanded = doc.expand(0, &no_include).unwrap();
    let ast = expanded.parse();
    let continuation = expanded.authored_fragments(&ast.nodes()[2].span).unwrap();
    assert_eq!(
        continuation
            .iter()
            .map(|span| source.slice(span).unwrap())
            .collect::<Vec<_>>(),
        ["compo", "nent C"]
    );
    let analysis = ast.analyze();
    assert!(analysis.validate_strict().is_ok());
    let model = analysis.model::<Structural>().unwrap();
    assert_eq!(
        model
            .elements()
            .iter()
            .map(|element| element.name.as_str())
            .collect::<Vec<_>>(),
        ["Café /' raw '/", "Thé chaud", "C"]
    );
    assert_eq!(model.relations().len(), 2);

    let sibling = doc.expand(1, &no_include).unwrap().analyze();
    assert!(sibling.validate_strict().is_ok());
    assert_eq!(
        sibling.model::<Sequence>().unwrap().participants().count(),
        2
    );
}

#[test]
fn malformed_comment_controls_leave_a_following_frame_independent() {
    for suffix in ["/' ordinary '/", "/'''with space'''/", "/'''été'''/"] {
        let source = SourceFile::new(
            "negative.puml",
            format!("@startuml\ncomponent \"Café\" {suffix} as A\n@enduml\n@startuml\ncomponent Sibling\n@enduml\n"),
        );
        let doc = Document::scan(&source);
        assert!(doc.comments().is_empty());
        assert!(doc
            .expand(0, &no_include)
            .unwrap()
            .analyze()
            .validate_strict()
            .is_err());
        assert!(doc
            .expand(1, &no_include)
            .unwrap()
            .analyze()
            .validate_strict()
            .is_ok());
    }

    let source = SourceFile::new(
        "interrupted.puml",
        "@startuml\n/' début\n'/ component Hidden\n@enduml\n@startuml\ncomponent Sibling\n@enduml\n",
    );
    let doc = Document::scan(&source);
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.blocks()[0].diagnostics().len(), 1);
    let diagnostic = &doc.blocks()[0].diagnostics()[0];
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("/' début")
    );
    let sibling = doc.expand(1, &no_include).unwrap().analyze();
    assert!(sibling.validate_strict().is_ok());
}

#[test]
fn commented_includes_stay_inert_and_live_includes_keep_origins() {
    let text = "@startuml\n' !include hidden.iuml\n!inc/'''gap'''/lude included.iuml\ncomponent Main\n@enduml\n";
    let source = SourceFile::new("input.puml", text);
    let doc = Document::scan(&source);
    let requests = Mutex::new(Vec::new());
    let resolver = |_: &Path, path: &Path| {
        requests.lock().unwrap().push(path.to_owned());
        (path == Path::new("included.iuml")).then(|| SourceFile::new(path, INCLUDED))
    };

    let denied = doc.expand(0, &resolver).unwrap();
    assert_eq!(
        denied.diagnostics().next().unwrap().kind,
        DiagnosticKind::PolicyDenied
    );
    assert!(requests.lock().unwrap().is_empty());

    let options = InputOptions {
        permissions: InputPermissions {
            local_files: true,
            ..InputPermissions::default()
        },
        ..InputOptions::default()
    };
    let allowed = doc.expand_with_options(0, &resolver, options).unwrap();
    assert_eq!(requests.into_inner().unwrap(), [Path::new("included.iuml")]);
    let ast = allowed.parse();
    let declaration = &ast.nodes()[0].span;
    let origin = allowed.origin(declaration).unwrap();
    assert_eq!(origin.includes.len(), 1);
    assert_eq!(
        source.slice(&origin.includes[0]),
        Some("!inc/'''gap'''/lude included.iuml")
    );
    let fragments = allowed.authored_fragments(declaration).unwrap();
    assert_eq!(
        fragments
            .iter()
            .map(|span| allowed.authored_slice(span).unwrap())
            .collect::<Vec<_>>(),
        ["com", "ponent \"Pièce\" as Part"]
    );
    let analysis = ast.analyze();
    assert!(analysis.validate_strict().is_ok());
    let model = analysis.model::<Structural>().unwrap();
    assert_eq!(
        model
            .elements()
            .iter()
            .map(|el| el.name.as_str())
            .collect::<Vec<_>>(),
        ["Pièce", "Main"]
    );
}

#[test]
fn quoted_tim_values_use_the_same_comment_rules_and_require_the_expression_grant() {
    let source = SourceFile::new(
        "tim.puml",
        "@startuml\n!$ordinary = \"Café /' raw '/\"\n!$special = 'Thé /'''tag'''/chaud'\ncomponent \"$ordinary\" as A\ncomponent \"$special\" as B\n@enduml\n",
    );
    let doc = Document::scan(&source);
    assert_eq!(doc.comments().len(), 1);
    assert_eq!(source.slice(&doc.comments()[0]), Some("/'''tag'''/"));
    let denied = doc.expand(0, &no_include).unwrap();
    assert!(denied
        .diagnostics()
        .all(|diagnostic| diagnostic.kind == DiagnosticKind::PolicyDenied));
    assert!(denied.diagnostics().count() > 0);

    let options = InputOptions {
        permissions: InputPermissions {
            functions_and_expressions: true,
            ..InputPermissions::default()
        },
        ..InputOptions::default()
    };
    let allowed = doc.expand_with_options(0, &no_include, options).unwrap();
    let report = allowed.analyze();
    assert!(report.validate_strict().is_ok());
    let model = report.model::<Structural>().unwrap();
    assert_eq!(
        model
            .elements()
            .iter()
            .map(|el| el.name.as_str())
            .collect::<Vec<_>>(),
        ["Café /' raw '/", "Thé chaud"]
    );
}

#[test]
fn comment_boundaries_match_overlapping_markers_and_pinned_whitespace() {
    for command in [
        "/'/ garbage '/ component Hidden",
        "\u{a0}/' first '/ component Hidden",
    ] {
        let source = SourceFile::new("negative.puml", format!("@startuml\n{command}\n@enduml\n"));
        let doc = Document::scan(&source);
        assert!(doc
            .expand(0, &no_include)
            .unwrap()
            .analyze()
            .validate_strict()
            .is_err());
    }

    let source = SourceFile::new(
        "empty-prefix.puml",
        "@startuml\n/'/ Alice -> Bob : text '/ end\n@enduml\n",
    );
    let doc = Document::scan(&source);
    assert_eq!(source.slice(&doc.comments()[0]), Some("/'/"));
    assert!(doc
        .expand(0, &no_include)
        .unwrap()
        .analyze()
        .validate_strict()
        .is_ok());
}

#[test]
fn continuation_filter_runs_before_multiline_comments_and_keeps_siblings() {
    let source = SourceFile::new(
        "continuation.puml",
        "@startuml\ncomponent Before\n/' opener\nsomething\\\n'/\ncomponent Hidden\n@enduml\n@startuml\ncomponent Sibling\n@enduml\n",
    );
    let doc = Document::scan(&source);
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.blocks().len(), 2);
    let first = doc.expand(0, &no_include).unwrap().analyze();
    assert!(first.validate_strict().is_err());
    assert_eq!(
        first.model::<Structural>().unwrap().elements()[0].name,
        "Before"
    );
    assert_eq!(first.model::<Structural>().unwrap().elements().len(), 1);
    let sibling = doc.expand(1, &no_include).unwrap().analyze();
    assert!(sibling.validate_strict().is_ok());

    let source = SourceFile::new(
        "continued-opener.puml",
        "@startuml\ncomponent Before\n/' début\\\ncomponent Hidden\n@enduml\n",
    );
    let doc = Document::scan(&source);
    let issue = &doc.blocks()[0].diagnostics()[0];
    assert_eq!(
        source.slice(issue.source.as_ref().unwrap()),
        Some("/' début")
    );
}

#[test]
fn comment_affected_end_markers_and_redundant_closes_leave_siblings_queryable() {
    for close in [
        "@en/'''a'''/duml",
        "@end/'''a'''/uml",
        "@en\\\nduml",
        "/' c '/ @enduml",
    ] {
        let source = SourceFile::new(
            "commented-frame.puml",
            format!("@startuml\ncomponent Before\n{close}\ncomponent After\n@enduml\n@startuml\ncomponent Sibling\n@enduml\n"),
        );
        let blocks = PlantUml::new(no_include).analyze(&source).unwrap();
        assert_eq!(blocks.len(), 2);
        for (block, name) in blocks.iter().zip(["Before", "Sibling"]) {
            assert!(block.validate_strict().is_ok());
            let model = block.model::<Structural>().unwrap();
            assert_eq!(model.elements().len(), 1);
            assert_eq!(model.elements()[0].name, name);
        }
    }
}

#[test]
fn spliced_physical_end_interrupts_an_open_block_comment() {
    let source = SourceFile::new(
        "interrupted.puml",
        "@startuml\ncomponent Before\n/' opener é\n@enduml/'''gap'''/\ncomponent After\n@enduml\n@startuml\ncomponent Sibling\n@enduml\n",
    );
    let document = Document::scan(&source);
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.blocks().len(), 2);
    assert!(document.blocks()[0].is_closed());
    let [diagnostic] = document.blocks()[0].diagnostics() else {
        panic!("expected one block-local diagnostic");
    };
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("/' opener é")
    );
    let first = document.expand(0, &no_include).unwrap().analyze();
    assert!(first.validate_strict().is_err());
    let model = first.model::<Structural>().unwrap();
    assert_eq!(model.elements().len(), 1);
    assert_eq!(model.elements()[0].name, "Before");
    let sibling = document.expand(1, &no_include).unwrap().analyze();
    assert!(sibling.validate_strict().is_ok());
    assert_eq!(
        sibling.model::<Structural>().unwrap().elements()[0].name,
        "Sibling"
    );
}

#[test]
fn a_rich_reference_after_a_splice_keeps_its_exact_diagnostic_and_reference_span() {
    let text = "@startuml\nA -> B : read\nnote over A, B\nCafé/'''tag'''/ <img:chip.jpg> [[https://example.test/guide Guide]]\nend note\n@enduml\n";
    let source = SourceFile::new("image.puml", text);
    let mut blocks = PlantUml::new(no_include).analyze(&source).unwrap();
    let block = blocks.pop().unwrap();
    let errors = block.validate_strict().unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].kind, DiagnosticKind::PolicyDenied);
    let site = errors[0].source.as_ref().unwrap();
    assert_eq!(site.bytes().start, text.find("<img:chip.jpg>").unwrap());
    assert_eq!(source.slice(site), Some("<img:chip.jpg>"));
    let presentation = block.presentation::<Presentation>().unwrap();
    let reference = &presentation.document.references[0];
    assert_eq!(
        source.slice(reference.source.as_ref().unwrap()),
        Some("[[https://example.test/guide Guide]]")
    );
}
