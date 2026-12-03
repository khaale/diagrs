use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn plantuml_mode_keeps_pipe_and_syntax_exit_status() {
    let binary = env!("CARGO_BIN_EXE_diagrs");
    for (mode, source, status, expected) in [
        (
            "-pipe",
            "@startuml\nAlice -> Bob : hello\n@enduml\n",
            0,
            "<svg",
        ),
        (
            "-syntax",
            "@startuml\nAlice -> Bob : hello\n@enduml\n",
            0,
            "SEQUENCE",
        ),
    ] {
        let mut child = Command::new(binary)
            .args(["plantuml", mode, "-tsvg"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(status));
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}

#[test]
fn mmdc_mode_forwards_file_paths_with_spaces() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("input sequence.mmd");
    let destination = directory.path().join("output diagram.svg");
    fs::write(&source, "sequenceDiagram\n  Alice->>Bob: hello\n").unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_diagrs"))
        .args(["mmdc", "-i"])
        .arg(&source)
        .arg("-o")
        .arg(&destination)
        .output()
        .unwrap();

    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let svg = fs::read_to_string(destination).unwrap();
    assert!(svg.starts_with("<svg"));
}

#[test]
fn metadata_free_plantuml_pipe_preserves_order() {
    let source = concat!(
        "@startuml\nPine -> Finch : déjà vu\n@enduml\n",
        "@startuml\ncomponent \"入口\"\n@enduml\n",
    );
    let output = plantuml_svg(source);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let mut documents = stdout.trim().split_inclusive("</svg>");
    for text in ["déjà vu", "入口"] {
        let svg = documents.next().unwrap();
        assert!(svg.trim_start().starts_with("<svg"));
        assert!(svg.contains(text));
        assert!(!svg.contains("<metadata"));
        assert!(!svg.contains("@startuml"));
    }
    assert!(documents.next().is_none());
}

#[test]
fn plantuml_pipe_keeps_alternate_closers_and_literal_notes_in_order() {
    let diagrams = [
        "@startuml\nRider -> Depot : scan\n@end\n",
        "@startuml\nclass Spare\n@endyml\n@enduml\n",
        include_str!("../../../../tests/pipeline-consumer/fixtures/framing/literal.puml"),
    ];
    let singletons: Vec<_> = diagrams
        .iter()
        .map(|diagram| {
            let output = plantuml_svg(diagram);
            assert!(output.status.success(), "{:?}", output.stderr);
            output.stdout
        })
        .collect();
    let batch = plantuml_svg(&diagrams.concat());
    assert!(batch.status.success(), "{:?}", batch.stderr);
    assert_eq!(batch.stdout, singletons.concat());
    let svg = std::str::from_utf8(&singletons[2]).unwrap();
    for text in [
        "!!! Café reçu",
        "!include ignored.puml",
        "&lt;img:ignored.png&gt;",
        "Dernière ligne !!!",
        "#ffc0cb",
    ] {
        assert!(svg.contains(text), "missing {text:?}");
    }

    let blank_note = "@startuml\nRider -> Depot : scan\nnote right #pink\n!!! first\n' comment\n\nlast !!!\nend note\n@enduml\n";
    let adjacent = blank_note.replace("' comment\n\n", "' comment\n");
    let height = |diagram: &str| {
        let output = plantuml_svg(diagram);
        assert!(output.status.success());
        std::str::from_utf8(&output.stdout)
            .unwrap()
            .split_once(" height=\"")
            .unwrap()
            .1
            .split_once('"')
            .unwrap()
            .0
            .parse::<f64>()
            .unwrap()
    };
    assert!(height(blank_note) > height(&adjacent));

    let recovery = plantuml_svg(include_str!(
        "../../../../tests/pipeline-consumer/fixtures/framing/recovery.puml"
    ));
    assert_eq!(recovery.status.code(), Some(200));
    let diagnostics = String::from_utf8(recovery.stderr).unwrap();
    assert_eq!(diagnostics.matches("ERROR\n2\n").count(), 2);
    assert!(String::from_utf8(recovery.stdout)
        .unwrap()
        .contains("surviving message"));
}

#[test]
fn plantuml_pipe_uses_rust_graphviz_for_cycles_unless_explicitly_overridden() {
    let cycle = "[A] --> [B]\n[B] --> [A]\n@enduml\n";
    let automatic = plantuml_svg(&format!("@startuml\n{cycle}"));
    let elk = plantuml_svg(&format!("@startuml\n!pragma layout elk\n{cycle}"));
    let graphviz = plantuml_svg(&format!("@startuml\n!pragma layout graphviz-rust\n{cycle}"));
    assert!(automatic.status.success());
    assert!(elk.status.success());
    assert!(graphviz.status.success());
    assert_eq!(automatic.stdout, graphviz.stdout);
    assert_ne!(automatic.stdout, elk.stdout);
    assert!(automatic.stderr.is_empty());
    assert!(elk.stderr.is_empty());
}

#[test]
fn plantuml_pipe_keeps_class_dispatch_and_recovers_in_order() {
    let source =
        include_str!("../../../../tests/plantuml-baseline/cases/class-dispatch/input.puml");
    let singletons: Vec<_> = source
        .split_inclusive("@enduml")
        .filter_map(|block| {
            let block = block.trim();
            (!block.is_empty()).then(|| plantuml_svg(block))
        })
        .collect();
    assert_eq!(singletons.len(), 16);
    for (index, output) in singletons.iter().enumerate() {
        let expected = if matches!(index, 11..=13) { 200 } else { 0 };
        assert_eq!(output.status.code(), Some(expected), "block {}", index + 1);
        assert_eq!(
            output.stderr.is_empty(),
            expected == 0,
            "block {}",
            index + 1
        );
    }

    let batch = plantuml_svg(source);
    assert_eq!(batch.status.code(), Some(200));
    let expected: Vec<_> = singletons
        .into_iter()
        .flat_map(|output| output.stdout)
        .collect();
    assert_eq!(batch.stdout, expected);
    assert!(std::str::from_utf8(&batch.stdout)
        .unwrap()
        .contains("hands off"));
}

#[test]
fn plantuml_pipe_renders_numbered_extended_arrows() {
    let source = concat!(
        "@startuml\nautonumber\n",
        "Pine ---> Finch ++ : Départ\nFinch--\n",
        "Pine -> Finch : Continue\n",
        "autonumber 17\nFinch -> Pine : Ready\n@enduml\n",
    );
    let output = plantuml_svg(source);
    assert!(output.status.success(), "{:?}", output.stderr);
    let svg = String::from_utf8(output.stdout).unwrap();
    for text in [">1<", "Départ", ">2<", "Continue", ">17<", "Ready"] {
        assert!(svg.contains(text), "missing {text}");
    }

    let stepped =
        plantuml_svg(&source.replace("autonumber 17", "autonumber 17 2\nPine -> Finch : Step"));
    assert!(stepped.status.success(), "{:?}", stepped.stderr);
    let svg = String::from_utf8(stepped.stdout).unwrap();
    assert!(svg.contains(">17<") && svg.contains(">19<"));
}

#[test]
fn plantuml_named_fills_match_the_oracle() {
    for (name, rgb) in [
        ("Application", "#c2f0ff"),
        ("Business", "#ffffcc"),
        ("Implementation", "#ffe0e0"),
        ("Motivation", "#ccccff"),
        ("Physical", "#97ff97"),
        ("Strategy", "#f8e7c0"),
        ("Technology", "#c9ffc9"),
    ] {
        let output = plantuml_svg(&format!(
            "@startuml\ncomponent Sample #{name}\n@enduml\n\
             @startuml\nparticipant Pine #{name}\nPine -> Finch\n@enduml\n",
        ));
        assert!(output.status.success(), "{name}");
        let svg = String::from_utf8(output.stdout)
            .unwrap()
            .to_ascii_lowercase();
        assert_eq!(
            svg.split_inclusive("</svg>")
                .filter(|svg| svg.contains(&format!("fill=\"{rgb}\"")))
                .count(),
            2,
            "{name}"
        );
    }
    let unknown = plantuml_svg("@startuml\ncomponent Sample #NotAnOracleColor\n@enduml\n");
    assert!(!unknown.status.success());
}

fn plantuml_svg(source: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_diagrs"))
        .args([
            "plantuml",
            "-pipe",
            "-tsvg",
            "-charset",
            "UTF-8",
            "-nometadata",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn metadata_free_plantuml_pipe_keeps_valid_siblings_of_a_failed_block() {
    let output = plantuml_svg(concat!(
        "@startuml\nPine -> Finch : Before\n@enduml\n",
        "@startuml\nparticipant Pine\nautonumber 1 \"0#\"\n@enduml\n",
        "@startuml\nPine -> Finch : After\n@enduml\n",
    ));
    assert_eq!(output.status.code(), Some(200));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let documents: Vec<_> = stdout.trim().split_inclusive("</svg>").collect();
    assert_eq!(documents.len(), 2);
    assert!(documents[0].contains(">Before<"));
    assert!(documents[1].contains(">After<"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Unsupported autonumber format"));
}
