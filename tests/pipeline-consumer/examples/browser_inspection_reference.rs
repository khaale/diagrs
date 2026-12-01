//! Native facade results for the browser tarball's portable inspection tests.
use diagrs::{
    inspection::{InspectionVersion::V2, InspectionView},
    plantuml::{InputOptions, InputPermissions, PlantUml, NOTATION},
    sequence, structural, Application, SourceFile,
};
use serde_json::{json, Map, Value};
use std::path::Path;

fn main() {
    let mut fixtures = Map::new();
    for (name, text, grant) in [
        (
            "mixed",
            include_str!("../../portable-inspection/mixed.puml"),
            false,
        ),
        (
            "partial",
            include_str!("../../portable-inspection/partial.puml"),
            false,
        ),
        (
            "invalid",
            include_str!("../../portable-inspection/invalid.puml"),
            false,
        ),
        (
            "granted",
            include_str!("../../portable-inspection/partial.puml"),
            true,
        ),
    ] {
        let options = InputOptions {
            permissions: InputPermissions {
                local_files: grant,
                ..InputPermissions::default()
            },
            ..InputOptions::default()
        };
        let mut app = Application::new();
        app.register_frontend(
            NOTATION,
            PlantUml::with_options(
                |_: &Path, path: &Path| {
                    (path == Path::new("denied.iuml")).then(|| {
                        SourceFile::new(path, include_str!("../../portable-inspection/denied.iuml"))
                    })
                },
                options,
            ),
        );
        app.register_family::<structural::Structural>().unwrap();
        app.register_family::<sequence::Sequence>().unwrap();
        let id = if grant {
            "partial.puml".to_owned()
        } else {
            format!("{name}.puml")
        };
        let source = SourceFile::new(id, text);
        let ast = app.inspect(NOTATION, &source, InspectionView::Ast).unwrap();
        let model = app
            .inspect(NOTATION, &source, InspectionView::Model)
            .unwrap();
        let ast_v2 = app
            .inspect_versioned(NOTATION, &source, InspectionView::Ast, V2)
            .unwrap();
        let model_v2 = app
            .inspect_versioned(NOTATION, &source, InspectionView::Model, V2)
            .unwrap();
        fixtures.insert(
            name.into(),
            json!({"ast": ast, "model": model, "astV2": ast_v2, "modelV2": model_v2}),
        );
    }
    println!("{}", Value::Object(fixtures));
}
