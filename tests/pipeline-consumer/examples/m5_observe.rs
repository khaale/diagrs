//! Emit per-block observations from the analysis-only public PlantUML API.
use std::{env, fs, path::Path};

use diagrs::{
    plantuml::{
        BundledLibraries, Document, IncludeResolver, InputOptions, InputPermissions, PlantUml,
        ResourceError, ResourceRequest, ResourceTarget, NOTATION,
    },
    sequence::Sequence,
    structural::Structural,
    Application, SourceFile,
};
use serde_json::{json, Map};

#[path = "../support/plantuml_observation.rs"]
mod plantuml_observation;

const CASES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../plantuml-baseline/cases");

#[derive(Clone, Copy)]
struct Resolver {
    drop_relation: bool,
}

impl IncludeResolver for Resolver {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        match request.target {
            ResourceTarget::LocalFile(path) if path == Path::new("defs.iuml") => {
                let text = include_str!("../../plantuml-baseline/cases/local-person/defs.iuml");
                Ok(SourceFile::new("defs.iuml", text))
            }
            ResourceTarget::BundledLibrary(name) => {
                let file = BundledLibraries.resolve_resource(request)?;
                if self.drop_relation && name == "C4/C4" {
                    let body = concat!(
                        r#"$getRel("-->>", $from, $to, $label, $techn, $descr, $sprite, $tags, $link)"#,
                        "\n"
                    );
                    assert_eq!(file.text().matches(body).count(), 1);
                    return Ok(SourceFile::new(
                        file.path(),
                        file.text().replace(body, "\n"),
                    ));
                }
                Ok(file)
            }
            _ => Err(ResourceError::Denied),
        }
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let case = args.next().expect("expected a case directory name");
    let mode = args.next();
    assert!(args.next().is_none());
    assert!(matches!(
        mode.as_deref(),
        None | Some("--drop-relation" | "--deny-macros")
    ));
    let resolver = Resolver {
        drop_relation: mode.as_deref() == Some("--drop-relation"),
    };
    let source = SourceFile::new(
        "input.puml",
        fs::read_to_string(Path::new(CASES).join(&case).join("input.puml")).unwrap(),
    );
    let options = InputOptions {
        permissions: InputPermissions {
            local_files: case == "local-person",
            bundled_libraries: case == "c4-container",
            macros_and_procedures: mode.as_deref() != Some("--deny-macros"),
            functions_and_expressions: case == "c4-container",
            conditionals: case == "c4-container",
            loops: case == "c4-container",
            ..Default::default()
        },
        ..Default::default()
    };
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::with_options(resolver, options));
    app.register_family::<Structural>().unwrap();
    app.register_family::<Sequence>().unwrap();
    app.register_family::<diagrs::activity::Activity>().unwrap();
    let document = Document::scan(&source);
    let blocks: Map<_, _> = app
        .analyze(NOTATION, &source)
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, block)| {
            let expanded = document
                .expand_with_options(index, &resolver, options)
                .unwrap();
            let observed = plantuml_observation::observe(block, &expanded);
            ((index + 1).to_string(), observed)
        })
        .collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"blocks": blocks})).unwrap()
    );
}
