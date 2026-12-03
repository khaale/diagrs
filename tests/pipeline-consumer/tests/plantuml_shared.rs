use std::sync::Mutex;

use diagrs::{
    plantuml::{
        Document, ExpansionLimits, IncludeResolver, InputOptions, InputPermissions, ResourceError,
        ResourceRequest, ResourceTarget,
    },
    structural::Structural,
    DiagnosticKind, SourceFile,
};

const INPUT: &str = include_str!("../fixtures/m6/url/input.puml");
const ROOT: &str = "https://compatibility.example.invalid/fixtures/outer.iuml";
const CHILD: &str = "https://compatibility.example.invalid/fixtures/nested/child.iuml";

#[derive(Default)]
struct Snapshots {
    fetched: Mutex<Vec<String>>,
    missing_child: bool,
}

impl IncludeResolver for Snapshots {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        let ResourceTarget::Url(url) = request.target else {
            panic!("relative URL child changed resource class");
        };
        self.fetched.lock().unwrap().push(url.to_owned());
        let text = match url {
            ROOT => include_str!("../fixtures/m6/url/outer.iuml"),
            CHILD if !self.missing_child => include_str!("../fixtures/m6/url/child.iuml"),
            _ => return Err(ResourceError::NotFound),
        };
        Ok(SourceFile::new(url, text))
    }
}

#[test]
fn url_chain_is_located_and_bounded_by_the_caller_policy() {
    let source = SourceFile::new("input.puml", INPUT);
    let doc = Document::scan(&source);
    let resolver = Snapshots::default();
    let denied = doc.expand(0, &resolver).unwrap();
    assert!(resolver.fetched.lock().unwrap().is_empty());
    assert_eq!(
        denied.diagnostics().next().unwrap().kind,
        DiagnosticKind::PolicyDenied
    );

    let options = InputOptions {
        permissions: InputPermissions {
            urls: true,
            ..InputPermissions::default()
        },
        ..InputOptions::default()
    };
    let expanded = doc.expand_with_options(0, &resolver, options).unwrap();
    let block = expanded.analyze();
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Structural>().unwrap();
    let child = model
        .elements()
        .iter()
        .find(|element| element.name == "Child")
        .unwrap();
    assert!(!child.implicit);
    assert_eq!(child.origin.authored.path().to_str(), Some(CHILD));
    assert_eq!(child.origin.includes.len(), 2);
    assert_eq!(
        source.slice(&child.origin.includes[0]),
        Some("!include https://compatibility.example.invalid/fixtures/outer.iuml")
    );
    assert_eq!(
        expanded.authored_slice(&child.origin.includes[1]),
        Some("!include nested/child.iuml")
    );
    assert_eq!(*resolver.fetched.lock().unwrap(), [ROOT, CHILD]);

    let resolver = Snapshots::default();
    let limits = ExpansionLimits {
        max_operations: 1,
        ..options.limits
    };
    let expanded = doc
        .expand_with_options(0, &resolver, InputOptions { limits, ..options })
        .unwrap();
    let diagnostic = expanded.diagnostics().next().unwrap();
    assert_eq!(diagnostic.kind, DiagnosticKind::ExpansionLimit);
    assert_eq!(
        diagnostic.source.as_ref().unwrap().path().to_str(),
        Some(ROOT)
    );
    assert_eq!(*resolver.fetched.lock().unwrap(), [ROOT]);

    let resolver = Snapshots {
        missing_child: true,
        ..Snapshots::default()
    };
    let expanded = doc.expand_with_options(0, &resolver, options).unwrap();
    let diagnostic = expanded.diagnostics().next().unwrap();
    assert_eq!(diagnostic.kind, DiagnosticKind::Include);
    assert_eq!(
        diagnostic.source.as_ref().unwrap().path().to_str(),
        Some(ROOT)
    );
    assert_eq!(*resolver.fetched.lock().unwrap(), [ROOT, CHILD]);
}

#[test]
fn legacy_url_resolver_receives_literal_exclamation_in_snapshot_identity() {
    struct OfflineSnapshot;

    impl IncludeResolver for OfflineSnapshot {
        fn resolve_resource(
            &self,
            request: ResourceRequest<'_>,
        ) -> Result<SourceFile, ResourceError> {
            let url = "https://fixtures.invalid/a!b.iuml";
            assert_eq!(request.target, ResourceTarget::Url(url));
            Ok(SourceFile::new(url, "component Offline"))
        }
    }

    let source = SourceFile::new(
        "input.puml",
        "@startuml\n!include https://fixtures.invalid/a!b.iuml\n@enduml\n",
    );
    let options = InputOptions {
        permissions: InputPermissions {
            urls: true,
            ..InputPermissions::default()
        },
        ..InputOptions::default()
    };
    let block = Document::scan(&source)
        .expand_with_options(0, &OfflineSnapshot, options)
        .unwrap()
        .analyze();
    assert!(block.validate_strict().is_ok());
    assert_eq!(
        block.model::<Structural>().unwrap().elements()[0].name,
        "Offline"
    );
}

#[test]
fn include_inside_procedure_keeps_invocation_definition_and_include_sites() {
    use std::path::Path;
    let source = SourceFile::new(
        "view/input.puml",
        "@startuml\n!include definitions/commands.iuml\n$add()\n@enduml\n",
    );
    let resolve = |including: &Path, relative: &Path| {
        let path = including.parent()?.join(relative);
        let text = match path.to_str()? {
            "view/definitions/commands.iuml" => {
                "!procedure $add()\n!include child.iuml\n!endprocedure"
            }
            "view/definitions/child.iuml" => "component Inside",
            _ => return None,
        };
        Some(SourceFile::new(path, text))
    };
    let options = InputOptions {
        permissions: InputPermissions {
            local_files: true,
            macros_and_procedures: true,
            ..InputPermissions::default()
        },
        ..InputOptions::default()
    };
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolve, options)
        .unwrap();
    let block = expanded.analyze();
    assert!(block.validate_strict().is_ok());
    let element = &block.model::<Structural>().unwrap().elements()[0];
    assert_eq!(element.name, "Inside");
    assert_eq!(element.origin.includes.len(), 2);
    assert_eq!(element.origin.invocations.len(), 1);
    let call = &element.origin.invocations[0];
    assert_eq!(source.slice(&call.site), Some("$add()"));
    assert_eq!(
        expanded.authored_slice(&call.definition),
        Some("!include child.iuml")
    );
}

#[cfg(feature = "render")]
#[test]
fn an_inline_fill_overrides_only_one_default_property() {
    use diagrs::{
        graphics::{Color, Font, LightTheme, Paint},
        plantuml::{PlantUml, NOTATION},
        structural::presentation::{PlacedGraph, View},
        Application, RenderOptions,
    };
    let mut app = Application::new();
    app.register_frontend(NOTATION, PlantUml::default());
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    app.register_pipeline(diagrs::structural_pipeline(font))
        .unwrap();
    let prepare = |text| {
        let source = SourceFile::new("input.puml", text);
        let blocks = app.analyze(NOTATION, &source).unwrap();
        assert!(blocks[0].validate_strict().is_ok());
        app.prepare(&blocks[0], RenderOptions::default()).unwrap()
    };
    let unstyled = prepare("@startuml\ncomponent \"Payment API\" as API\n@enduml\n");
    let styled = prepare(include_str!(
        "../../plantuml-baseline/cases/m6-theme-override/input.puml"
    ));
    let base = &unstyled.view::<View>().unwrap().nodes[0];
    let changed = &styled.view::<View>().unwrap().nodes[0];
    assert_eq!(base.style.fill, LightTheme::ELEMENT);
    assert_eq!(changed.style.fill, Color(214, 235, 251));
    assert_eq!(base.style.stroke, changed.style.stroke);
    assert_eq!(base.style.text, changed.style.text);
    assert_eq!(base.style.font_size, changed.style.font_size);
    let geometry = |prepared: &diagrs::Prepared| {
        let placed = &prepared.placement::<PlacedGraph>().unwrap().nodes[&base.id];
        (placed.bounds, placed.labels.clone())
    };
    assert_eq!(geometry(&unstyled), geometry(&styled));
    assert!(styled.scene.items.iter().any(|item| matches!(
        item.paint, Paint::Box { fill: Color(214, 235, 251), .. } if item.occurrence == Some(base.id)
    )));
}

#[test]
fn title_markup_and_bad_fill_keep_their_own_meaning() {
    use diagrs::{
        plantuml::BundledLibraries, sequence::Sequence, structural::Presentation, AnnotationKind,
    };

    let source = SourceFile::new(
        "markup.puml",
        concat!(
            "@startuml\ntitle <b>Billing</b>\ncomponent Billing\n@enduml\n",
            "@startuml\ncomponent Billing #wobble\n@enduml\n",
            "@startuml\nparticipant Billing #wobble\n@enduml\n",
        ),
    );
    let doc = Document::scan(&source);
    let block = doc.expand(0, &BundledLibraries).unwrap().analyze();
    assert!(block.validate_strict().is_ok());
    let data = block.presentation::<Presentation>().unwrap();
    let [title] = data.document.annotations.as_slice() else {
        panic!("expected one title");
    };
    assert_eq!(title.kind, AnnotationKind::Title);
    assert_eq!(title.text, "<b>Billing</b>");
    assert_eq!(title.display, "Billing");

    for (index, declaration) in [
        (1, "component Billing #wobble"),
        (2, "participant Billing #wobble"),
    ] {
        let block = doc.expand(index, &BundledLibraries).unwrap().analyze();
        let [diagnostic] = block.validate_strict().unwrap_err() else {
            panic!("expected one diagnostic");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(declaration)
        );
        if index == 1 {
            assert_eq!(
                block.model::<Structural>().unwrap().elements()[0].name,
                "Billing"
            );
        } else {
            assert_eq!(
                block
                    .model::<Sequence>()
                    .unwrap()
                    .participants()
                    .next()
                    .unwrap()
                    .1
                    .name,
                "Billing"
            );
        }
    }
}

#[test]
fn participant_aliases_and_sprite_payloads_are_checked_separately() {
    use diagrs::{plantuml::BundledLibraries, sequence::Sequence, structural::Presentation};

    let source = SourceFile::new("syntax.puml", concat!(
        "@startuml\nparticipant \"Jane Doe\" AS User\nparticipant \"John Doe\" as\tOther\nUser -> Other\n@enduml\n",
        "@startuml\nsprite $mark [2x1/16] F0\ncomponent Existing\n@enduml\n",
        "@startuml\nsprite $mark [2x2/16] {\nXY\n0F\n}\ncomponent Existing\n@enduml\n",
        "@startuml\nsprite $mark [2x2/16] {\nF0\n0F\n}\ncomponent Existing\n@enduml\n",
    ));
    let document = Document::scan(&source);
    let sequence = document.expand(0, &BundledLibraries).unwrap().analyze();
    assert!(sequence.validate_strict().is_ok());
    let aliases: Vec<_> = sequence
        .model::<Sequence>()
        .unwrap()
        .participants()
        .map(|(_, participant)| participant.alias.as_deref().unwrap())
        .collect();
    assert_eq!(aliases, ["User", "Other"]);

    for (index, declaration) in [
        (1, "sprite $mark [2x1/16] F0"),
        (2, "sprite $mark [2x2/16] {"),
    ] {
        let invalid = document.expand(index, &BundledLibraries).unwrap().analyze();
        let [diagnostic] = invalid.validate_strict().unwrap_err() else {
            panic!("expected one located coverage diagnostic");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(declaration)
        );
        assert_eq!(
            invalid.model::<Structural>().unwrap().elements()[0].name,
            "Existing"
        );
    }

    let valid = document.expand(3, &BundledLibraries).unwrap().analyze();
    assert!(valid.validate_strict().is_ok());
    let sprite = &valid
        .presentation::<Presentation>()
        .unwrap()
        .document
        .sprites[0];
    assert_eq!(
        (sprite.format.as_str(), sprite.data.as_str()),
        ("2x2/16", "F0\n0F")
    );
}

#[test]
fn style_cascade_keeps_the_winning_origin_for_each_property() {
    use diagrs::{
        plantuml::BundledLibraries,
        structural::{Presentation, RelationId},
    };

    let text = concat!(
        "@startuml\n",
        "skinparam componentBorderColor #223344\n",
        "<style>\n",
        "component {\n",
        "  FontColor #123456\n",
        "  MaximumWidth 70\n",
        "  .alert {\n",
        "    LineColor #567890\n",
        "    BackgroundColor #334455\n",
        "  }\n",
        "}\n",
        "root {\n",
        "  FontColor #463580\n",
        "}\n",
        "</style>\n",
        "skinparam componentBorderColor #abcdef\n",
        "component Alpha <<alert>> #aabbcc\n",
        "component Beta\n",
        "Alpha -[#178051,dotted,thickness=4]-> Beta\n",
        "@enduml\n",
    );
    let source = SourceFile::new("styles.puml", text);
    let doc = Document::scan(&source);
    let block = doc.expand(0, &BundledLibraries).unwrap().analyze();
    assert!(block.validate_strict().is_ok());
    let model = block.model::<Structural>().unwrap();
    let data = block.presentation::<Presentation>().unwrap();
    let alpha = &data.elements[&model.elements()[0].id];
    let beta = &data.elements[&model.elements()[1].id];
    let authored = |origin: &diagrs_core::Origin| source.slice(origin.location()).unwrap();

    let fill = alpha.fill.as_ref().unwrap();
    assert_eq!(fill.value, [0xaa, 0xbb, 0xcc]);
    assert_eq!(authored(&fill.origin), "component Alpha <<alert>> #aabbcc");
    assert_eq!(
        authored(&alpha.stroke.as_ref().unwrap().origin),
        "LineColor #567890"
    );
    assert_eq!(
        authored(&alpha.text.as_ref().unwrap().origin),
        "FontColor #463580"
    );
    assert_eq!(
        authored(&alpha.wrap_width.as_ref().unwrap().origin),
        "MaximumWidth 70"
    );
    assert_eq!(
        authored(&beta.stroke.as_ref().unwrap().origin),
        "skinparam componentBorderColor #abcdef"
    );

    let dash = data.relation_styles[&RelationId(0)].dash.as_ref().unwrap();
    assert_eq!(dash.value, Some(diagrs_core::DashPattern::DOTTED));
    assert_eq!(
        authored(&dash.origin),
        "Alpha -[#178051,dotted,thickness=4]-> Beta"
    );
}
