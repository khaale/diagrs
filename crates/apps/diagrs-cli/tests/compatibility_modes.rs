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
