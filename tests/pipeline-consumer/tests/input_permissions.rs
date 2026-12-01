use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use diagrs::{
    plantuml::{
        ast::NodeKind, Document, ExpansionLimits, IncludeResolver, InputOptions, InputPermissions,
        PlantUml, ResourceError, ResourceRequest, ResourceTarget, NOTATION,
    },
    structural::Structural,
    Application, Block, Completeness, DiagnosticKind, Frontend, SourceFile,
};

#[derive(Default)]
struct Activity {
    requests: Vec<PathBuf>,
    reads: Vec<PathBuf>,
}

#[derive(Clone, Default)]
struct Resolver(Arc<Mutex<Activity>>);

impl IncludeResolver for Resolver {
    fn resolve_resource(&self, request: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
        let relative = match request.target {
            ResourceTarget::LocalFile(relative) => relative,
            ResourceTarget::BundledLibrary(name @ ("C4/C4_Container" | "themes/Example"))
            | ResourceTarget::Url(
                name @ ("https://invalid.example/input.iuml"
                | "https://invalid.example/themes/puml-theme-Example.puml"),
            ) => {
                self.0.lock().unwrap().requests.push(name.into());
                return Err(ResourceError::NotFound);
            }
            _ => panic!("unexpected resource class or identifier"),
        };
        let path = request.site.path().parent().unwrap().join(relative);
        let mut activity = self.0.lock().unwrap();
        activity.requests.push(path.clone());
        let text = match path.to_str().unwrap() {
            "trusted/plain.iuml" => "component Included",
            "trusted/outer.iuml" => include_str!("../fixtures/m4a/outer.iuml"),
            "trusted/sub/nested.iuml" => include_str!("../fixtures/m4a/nested.iuml"),
            "trusted/sub/restricted.iuml" => "!include ../../outside.iuml",
            "trusted/redirect.iuml" => return Err(ResourceError::Denied),
            "trusted/../themes/puml-theme-Example.puml" => return Err(ResourceError::NotFound),
            "trusted/sub/../../outside.iuml" => return Err(ResourceError::Denied),
            _ => panic!("unexpected resource access to {}", path.display()),
        };
        activity.reads.push(path.clone());
        Ok(SourceFile::new(path, text))
    }
}

fn source(body: &str) -> SourceFile {
    SourceFile::new(
        "trusted/input.puml",
        format!("@startuml\n{body}\n@enduml\n"),
    )
}

fn app(frontend: PlantUml) -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, frontend);
    app.register_family::<Structural>().unwrap();
    app
}

fn names(block: &Block) -> Vec<&str> {
    block
        .model::<Structural>()
        .unwrap()
        .elements()
        .iter()
        .map(|element| element.name.as_str())
        .collect()
}

fn grants(permissions: InputPermissions) -> InputOptions {
    InputOptions {
        permissions,
        ..InputOptions::default()
    }
}

#[test]
fn defaults_deny_includes_on_direct_and_facade_paths_and_keep_authored_command() {
    let resolver = Resolver::default();
    let source = source("component First\n!include plain.iuml\ncomponent Last");
    let document = Document::scan(&source);
    let expanded = document.expand(0, &resolver).unwrap();
    assert_eq!(expanded.files().len(), 1);
    let ast = expanded.parse();
    let node = &ast.nodes()[1];
    let NodeKind::Recovery { diagnostic } = &node.kind else {
        panic!("expected an inspectable denial");
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
    let authored = &expanded.origin(&node.span).unwrap().authored;
    assert_eq!(
        expanded.authored_slice(authored),
        Some("!include plain.iuml")
    );
    assert_eq!(diagnostic.source.as_ref(), Some(authored));

    let frontend = PlantUml::new(resolver.clone());
    let direct = frontend.analyze(&source).unwrap();
    let facade = app(frontend).analyze(NOTATION, &source).unwrap();
    for block in [&ast.analyze(), &direct[0], &facade[0]] {
        assert_eq!(names(block), ["First", "Last"]);
        assert_eq!(block.completeness(), Completeness::Partial);
        let [diagnostic] = block.validate_strict().unwrap_err() else {
            panic!("expected exactly one diagnostic");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
        assert!(diagnostic.message.contains("local_files"));
        assert_eq!(diagnostic.source.as_ref(), Some(authored));
    }
    assert!(resolver.0.lock().unwrap().requests.is_empty());
}

#[test]
fn all_seven_permissions_are_independent() {
    let source = source(
        "component Existing\n!include plain.iuml\n!include <C4/C4_Container>\n\
         !include https://invalid.example/input.iuml\n!define Legacy 1\n\
         component \"%version()\" as Version\n!if (1)\n!include forbidden.iuml\n!endif\n\
         !while (1)\n!include forbidden.iuml\n!endwhile",
    );
    let fields = [
        (
            "local_files",
            InputPermissions {
                local_files: true,
                ..Default::default()
            },
        ),
        (
            "bundled_libraries",
            InputPermissions {
                bundled_libraries: true,
                ..Default::default()
            },
        ),
        (
            "urls",
            InputPermissions {
                urls: true,
                ..Default::default()
            },
        ),
        (
            "macros_and_procedures",
            InputPermissions {
                macros_and_procedures: true,
                ..Default::default()
            },
        ),
        (
            "functions_and_expressions",
            InputPermissions {
                functions_and_expressions: true,
                ..Default::default()
            },
        ),
        (
            "conditionals",
            InputPermissions {
                conditionals: true,
                ..Default::default()
            },
        ),
        (
            "loops",
            InputPermissions {
                loops: true,
                ..Default::default()
            },
        ),
    ];
    let document = Document::scan(&source);
    for (enabled, permissions) in std::iter::once((None, InputPermissions::default())).chain(
        fields
            .iter()
            .map(|(name, permissions)| (Some(*name), *permissions)),
    ) {
        let resolver = Resolver::default();
        let expanded = document
            .expand_with_options(0, &resolver, grants(permissions))
            .unwrap();
        let diagnostics: Vec<_> = expanded.diagnostics().collect();
        for (field, _) in fields {
            assert_eq!(
                diagnostics.iter().filter(|d| d.kind == DiagnosticKind::PolicyDenied && d.message.ends_with(field)).count(),
                usize::from(enabled != Some(field)) + usize::from(
                    field == "functions_and_expressions" && matches!(enabled, Some("conditionals" | "loops"))
                ),
                "grant {enabled:?}, denial {field}"
            );
        }
        let local = enabled == Some("local_files");
        let bundled = enabled == Some("bundled_libraries");
        let remote = enabled == Some("urls");
        assert_eq!(
            resolver.0.lock().unwrap().requests.len(),
            usize::from(local || bundled || remote)
        );
        assert_eq!(
            diagnostics
                .iter()
                .filter(|d| d.kind == DiagnosticKind::Include)
                .count(),
            usize::from(bundled || remote)
        );
        let coverage = diagnostics
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Unsupported)
            .count();
        assert_eq!(
            coverage,
            usize::from(matches!(
                enabled,
                Some("macros_and_procedures" | "functions_and_expressions")
            ))
        );
        assert_eq!(names(&expanded.analyze()).contains(&"Included"), local);
    }
}

#[test]
fn conditional_keyword_with_adjacent_variable_keeps_body_opaque() {
    let source = source(
        "component First\n!if$flag\ncomponent Hidden\n!include forbidden.iuml\n!endif\n\
         !include plain.iuml\ncomponent Last",
    );
    for conditionals in [false, true] {
        let resolver = Resolver::default();
        let options = grants(InputPermissions {
            local_files: true,
            conditionals,
            ..Default::default()
        });
        let expanded = Document::scan(&source)
            .expand_with_options(0, &resolver, options)
            .unwrap();
        let block = expanded.analyze();
        assert_eq!(names(&block), ["First", "Included", "Last"]);
        let [diagnostic] = block.validate_strict().unwrap_err() else {
            panic!("expected exactly one diagnostic");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
        assert!(diagnostic.message.ends_with(if conditionals {
            "functions_and_expressions"
        } else {
            "conditionals"
        }));
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some("!if$flag")
        );
        assert_eq!(
            resolver.0.lock().unwrap().requests,
            [PathBuf::from("trusted/plain.iuml")]
        );
    }
}

#[test]
fn unsupported_function_bodies_are_opaque_and_inline_functions_preserve_following_commands() {
    let source = source(
        "component First\n!final unquoted function $blocked($arg = \") return text\")\n\
         !include forbidden.iuml\n!end function\n\
         !function $alsoBlocked($arg = ') return text')\n!include forbidden.iuml\n!endfunction\n\
         !function $inline($arg = ')') return$arg\n\
         $inline()\n!unrecognized $value\n!include plain.iuml\ncomponent Last",
    );
    for expressions in [false, true] {
        let resolver = Resolver::default();
        let options = grants(InputPermissions {
            local_files: true,
            macros_and_procedures: true,
            functions_and_expressions: expressions,
            ..Default::default()
        });
        let expanded = Document::scan(&source)
            .expand_with_options(0, &resolver, options)
            .unwrap();
        let block = expanded.analyze();
        assert_eq!(names(&block), ["First", "Included", "Last"]);
        let diagnostics = block.validate_strict().unwrap_err();
        assert_eq!(diagnostics.len(), 5);
        let expected = if expressions {
            DiagnosticKind::Unsupported
        } else {
            DiagnosticKind::PolicyDenied
        };
        assert!(diagnostics[..4].iter().all(|d| d.kind == expected));
        assert_eq!(diagnostics[4].kind, DiagnosticKind::Unsupported);
        assert_eq!(
            resolver.0.lock().unwrap().requests,
            [PathBuf::from("trusted/plain.iuml")]
        );
    }
}

#[test]
fn unsupported_procedure_terminators_preserve_following_commands() {
    let resolver = Resolver::default();
    let options = grants(InputPermissions {
        macros_and_procedures: true,
        local_files: true,
        ..Default::default()
    });
    for terminator in ["!end procedure", "!endfunction"] {
        let source = source(&format!(
            "component First\n!procedure $p()\n!include forbidden.iuml\n{terminator}\ncomponent Last"
        ));
        let expanded = Document::scan(&source)
            .expand_with_options(0, &resolver, options)
            .unwrap();
        let block = expanded.analyze();
        assert_eq!(names(&block), ["First", "Last"]);
        let [diagnostic] = block.validate_strict().unwrap_err() else {
            panic!("expected exactly one diagnostic");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some("!procedure $p()")
        );
    }
    assert!(resolver.0.lock().unwrap().requests.is_empty());
}

#[test]
fn theme_targets_require_matching_grants_and_plain_links_never_dispatch() {
    let source = source(
        "component \"See [[https://invalid.example/help]]\" as A\n\
         !theme Example\n!theme Example from ../themes\n\
         !theme Example from https://invalid.example/themes",
    );
    let resolver = Resolver::default();
    let document = Document::scan(&source);
    let denied = document.expand(0, &resolver).unwrap();
    let diagnostics: Vec<_> = denied.diagnostics().collect();
    assert_eq!(diagnostics.len(), 3);
    for (diagnostic, permission) in
        diagnostics
            .iter()
            .zip(["bundled_libraries", "local_files", "urls"])
    {
        assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
        assert!(diagnostic.message.ends_with(permission));
    }
    assert!(resolver.0.lock().unwrap().requests.is_empty());
    let allowed = document
        .expand_with_options(
            0,
            &resolver,
            grants(InputPermissions {
                bundled_libraries: true,
                local_files: true,
                urls: true,
                ..Default::default()
            }),
        )
        .unwrap();
    let diagnostics: Vec<_> = allowed.diagnostics().collect();
    assert_eq!(diagnostics.len(), 3);
    assert!(diagnostics
        .iter()
        .all(|d| d.kind == DiagnosticKind::Include));
    assert_eq!(
        names(&allowed.analyze()),
        ["See [[https://invalid.example/help]]"]
    );
    let requests = &resolver.0.lock().unwrap().requests;
    assert_eq!(
        requests,
        &[
            PathBuf::from("themes/Example"),
            PathBuf::from("trusted/../themes/puml-theme-Example.puml"),
            PathBuf::from("https://invalid.example/themes/puml-theme-Example.puml"),
        ]
    );
}

#[test]
fn nested_requests_keep_caller_policy_and_a_separate_consumer_stays_restricted() {
    let source = source("component First\n!include outer.iuml\n$entry()\ncomponent Last");
    let resolver = Resolver::default();
    let options = grants(InputPermissions {
        local_files: true,
        macros_and_procedures: true,
        ..Default::default()
    });
    let enabled = app(PlantUml::with_options(resolver.clone(), options));
    let restricted = app(PlantUml::new(resolver.clone()));

    let blocks = enabled.analyze(NOTATION, &source).unwrap();
    assert_eq!(
        names(&blocks[0]),
        ["First", "Included", "Generated", "Last"]
    );
    let diagnostics = blocks[0].validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 5);
    for (diagnostic, capability) in diagnostics.iter().zip([
        "urls",
        "functions_and_expressions",
        "conditionals",
        "loops",
        "functions_and_expressions",
    ]) {
        assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
        assert!(diagnostic.message.ends_with(capability), "{diagnostic:?}");
        assert_eq!(
            diagnostic.source.as_ref().unwrap().path().to_str(),
            Some("trusted/sub/nested.iuml")
        );
    }
    let blocks = restricted.analyze(NOTATION, &source).unwrap();
    assert_eq!(names(&blocks[0]), ["First", "Last"]);
    let diagnostics = blocks[0].validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 2);
    assert!(diagnostics
        .iter()
        .all(|d| d.kind == DiagnosticKind::PolicyDenied));
    let activity = resolver.0.lock().unwrap();
    assert_eq!(
        activity.requests,
        [
            PathBuf::from("trusted/outer.iuml"),
            PathBuf::from("trusted/sub/nested.iuml")
        ]
    );
    assert_eq!(activity.requests, activity.reads);
}

#[test]
fn resolver_refuses_nested_destinations_before_reading_them() {
    let source = source("component Existing\n!include sub/restricted.iuml\n!include redirect.iuml");
    let resolver = Resolver::default();
    let options = grants(InputPermissions {
        local_files: true,
        ..Default::default()
    });
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, options)
        .unwrap();
    let denied: Vec<_> = expanded
        .diagnostics()
        .filter(|d| d.message.contains("destination refused"))
        .collect();
    assert_eq!(denied.len(), 2);
    for (diagnostic, command) in denied
        .into_iter()
        .zip(["!include ../../outside.iuml", "!include redirect.iuml"])
    {
        assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
        assert_eq!(
            expanded.authored_slice(diagnostic.source.as_ref().unwrap()),
            Some(command)
        );
    }
    let activity = resolver.0.lock().unwrap();
    assert_eq!(activity.requests.len(), 3);
    assert_eq!(activity.reads.len(), 1);
    assert!(activity
        .reads
        .iter()
        .all(|path| !path.ends_with("outside.iuml") && !path.ends_with("redirect.iuml")));
}

#[test]
fn nested_depth_operations_and_output_are_bounded() {
    let source = source(
        "component First\n!procedure $p($arg)\ncomponent $arg\n!endprocedure\n\
         !procedure $outer()\n$p(Generated)\n!endprocedure\n\
         $outer()\ncomponent Last",
    );
    let resolver = Resolver::default();
    for (limits, expected, site) in [
        (
            ExpansionLimits {
                max_depth: 1,
                ..Default::default()
            },
            "depth",
            "$p(Generated)",
        ),
        (
            ExpansionLimits {
                max_operations: 1,
                ..Default::default()
            },
            "operation",
            "$p(Generated)",
        ),
        (
            ExpansionLimits {
                max_output_bytes: "$p(Generated)\n".len(),
                ..Default::default()
            },
            "output",
            "$p(Generated)",
        ),
        (
            ExpansionLimits {
                max_output_bytes: "$p(Generated)\ncomponent Gen".len(),
                ..Default::default()
            },
            "output",
            "component $arg",
        ),
    ] {
        let mut options = grants(InputPermissions {
            macros_and_procedures: true,
            ..Default::default()
        });
        options.limits = limits;
        let expanded = Document::scan(&source)
            .expand_with_options(0, &resolver, options)
            .unwrap();
        let block = expanded.analyze();
        assert_eq!(names(&block), ["First", "Last"]);
        assert_eq!(block.completeness(), Completeness::Partial);
        let [diagnostic] = block.validate_strict().unwrap_err() else {
            panic!("expected one budget diagnostic");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::ExpansionLimit);
        assert!(diagnostic.message.contains(expected));
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(site)
        );
    }
    assert!(resolver.0.lock().unwrap().requests.is_empty());
}

#[test]
fn facade_shares_operation_budget_across_blocks_and_resets_it_on_next_request() {
    let source = SourceFile::new(
        "trusted/input.puml",
        "@startuml\ncomponent First\n!include plain.iuml\n@enduml\n\
         @startuml\ncomponent Last\n!include plain.iuml\n@enduml",
    );
    let resolver = Resolver::default();
    let mut options = grants(InputPermissions {
        local_files: true,
        ..Default::default()
    });
    options.limits.max_operations = 1;
    let app = app(PlantUml::with_options(resolver.clone(), options));
    for _ in 0..2 {
        let blocks = app.analyze(NOTATION, &source).unwrap();
        assert_eq!(names(&blocks[0]), ["First", "Included"]);
        assert_eq!(names(&blocks[1]), ["Last"]);
        let [diagnostic] = blocks[1].validate_strict().unwrap_err() else {
            panic!("expected one budget diagnostic");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::ExpansionLimit);
    }
    assert_eq!(resolver.0.lock().unwrap().requests.len(), 2);
}

#[cfg(feature = "render")]
#[test]
fn rendering_the_recovered_block_uses_the_same_facade_analysis() {
    use diagrs::{graphics::Font, structural_pipeline, svg::Svg};
    let resolver = Resolver::default();
    let mut app = app(PlantUml::new(resolver.clone()));
    let font = Font::new(include_bytes!("../fixtures/m3/font/GolosText.ttf").as_slice()).unwrap();
    app.register_pipeline(structural_pipeline(font)).unwrap();
    let source = source("component Existing\n!include plain.iuml");
    let blocks = app.analyze(NOTATION, &source).unwrap();
    assert_eq!(
        blocks[0].validate_strict().unwrap_err()[0].kind,
        DiagnosticKind::PolicyDenied
    );
    let rendered = app.render(&blocks[0], None, &Svg).unwrap();
    let svg = std::str::from_utf8(&rendered.artifact.bytes).unwrap();
    assert!(svg.contains("Existing"));
    assert!(!svg.contains("Included"));
    assert!(resolver.0.lock().unwrap().requests.is_empty());
}
