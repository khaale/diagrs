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
fn plantuml_pipe_reports_automatic_layout_fallback_on_stderr() {
    let cycle = "[A] --> [B]\n[B] --> [A]\n@enduml\n";
    let automatic = plantuml_svg(&format!("@startuml\n{cycle}"));
    let elk = plantuml_svg(&format!("@startuml\n!pragma layout elk\n{cycle}"));
    assert!(automatic.status.success());
    assert!(elk.status.success());
    assert_eq!(automatic.stdout, elk.stdout);
    assert!(String::from_utf8_lossy(&automatic.stderr)
        .contains("Automatic graphviz-rust fell back to elk"));
    assert!(elk.stderr.is_empty());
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
