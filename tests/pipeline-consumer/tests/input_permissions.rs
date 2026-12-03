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
            "trusted/signals.iuml" => {
                include_str!("../fixtures/library-preprocessing/signals.iuml")
            }
            "trusted/puml-theme-dispatch.puml" => {
                include_str!("../fixtures/library-preprocessing/puml-theme-dispatch.puml")
            }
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
            usize::from(enabled == Some("functions_and_expressions"))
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

#[test]
fn legacy_definitions_require_the_macro_grant_and_preserve_both_origins() {
    for (input, definition, call, command, expected) in [
        (
            include_str!("../fixtures/library-preprocessing/literal.puml"),
            "!define TARGET Storage",
            "component TARGET",
            "component Storage",
            ["Intake", "Storage"],
        ),
        (
            include_str!("../fixtures/library-preprocessing/parameterized.puml"),
            "!define STATION(alias, label) component \"label\" as alias",
            "STATION(Dispatch, \"Dispatch, desk\")",
            "component \"Dispatch, desk\" as Dispatch",
            ["Dispatch, desk", "Archive"],
        ),
    ] {
        let source = SourceFile::new("trusted/legacy.puml", input);
        let document = Document::scan(&source);
        let resolver = Resolver::default();
        let options = grants(InputPermissions {
            macros_and_procedures: true,
            ..Default::default()
        });
        let expanded = document.expand_with_options(0, &resolver, options).unwrap();
        let block = expanded.analyze();
        block.validate_strict().unwrap();
        assert_eq!(names(&block), expected);
        let entry = expanded
            .origin_map()
            .iter()
            .find(|entry| expanded.text().slice(&entry.expanded) == Some(command))
            .unwrap();
        let [invocation] = entry.origin.invocations.as_slice() else {
            panic!("expected the definition and call in the origin");
        };
        assert_eq!(source.slice(&invocation.definition), Some(definition));
        assert_eq!(source.slice(&invocation.site), Some(call));
        assert_eq!(source.slice(entry.origin.location()), Some(call));

        let denied = document.expand(0, &resolver).unwrap();
        assert!(!denied.text().text().contains(command));
        assert!(denied.diagnostics().any(|diagnostic| {
            diagnostic.kind == DiagnosticKind::PolicyDenied
                && diagnostic.message.ends_with("macros_and_procedures")
                && diagnostic
                    .source
                    .as_ref()
                    .and_then(|span| source.slice(span))
                    == Some(definition)
        }));
        assert!(resolver.0.lock().unwrap().requests.is_empty());
    }
}

#[test]
fn legacy_recursion_and_expanded_text_are_bounded() {
    let source = source(
        "component First\n!define AGAIN() AGAIN()\nAGAIN()\n\
         !define LONG abcdefghij\ncomponent \"LONG LONG\" as Expanded\ncomponent Last",
    );
    let resolver = Resolver::default();
    let mut options = grants(InputPermissions {
        macros_and_procedures: true,
        ..Default::default()
    });
    options.limits.max_depth = 4;
    options.limits.max_output_bytes = 40;
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, options)
        .unwrap();
    let block = expanded.analyze();
    assert_eq!(names(&block), ["First", "Last"]);
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 2);
    for (diagnostic, (message, site)) in diagnostics.iter().zip([
        ("depth", "AGAIN()"),
        ("output", "component \"LONG LONG\" as Expanded"),
    ]) {
        assert_eq!(diagnostic.kind, DiagnosticKind::ExpansionLimit);
        assert!(diagnostic.message.contains(message));
        assert_eq!(
            source.slice(diagnostic.source.as_ref().unwrap()),
            Some(site)
        );
    }
}

#[test]
fn nested_library_calls_bind_arguments_and_map_the_expanded_commands() {
    let source = SourceFile::new(
        "trusted/library.puml",
        include_str!("../fixtures/library-preprocessing/library.puml"),
    );
    let document = Document::scan(&source);
    let options = grants(InputPermissions {
        local_files: true,
        macros_and_procedures: true,
        functions_and_expressions: true,
        ..Default::default()
    });
    let expanded = document
        .expand_with_options(0, &Resolver::default(), options)
        .unwrap();
    let block = expanded.analyze();
    block.validate_strict().unwrap();
    assert_eq!(names(&block), ["Relay", "Depot"]);
    let model = block.model::<Structural>().unwrap();
    let [relation] = model.relations() else {
        panic!("expected one relation");
    };
    assert_eq!(model.element(relation.from).unwrap().name, "Relay");
    assert_eq!(model.element(relation.to).unwrap().name, "Depot");
    assert_eq!(relation.label.as_deref(), Some("via courier"));
    assert_eq!(
        relation
            .origin
            .invocations
            .iter()
            .map(|invocation| expanded.authored_slice(&invocation.definition).unwrap())
            .collect::<Vec<_>>(),
        [
            "$id --> $target : $caption($prefix=\"via\", $text=$label)",
            "!function $caption($text, $prefix=\"via\") !return $prefix + \" \" + $text",
        ]
    );
    for element in model.elements() {
        assert_eq!(
            expanded.authored_slice(element.origin.location()),
            Some("$connect(\"Relay\", $target=\"Depot\")")
        );
        assert_eq!(element.origin.invocations.len(), 2);
        assert_eq!(
            expanded.authored_slice(&element.origin.invocations[1].definition),
            Some("$shape $id")
        );
        assert_eq!(element.origin.includes.len(), 1);
    }
}

#[test]
fn bounded_foreach_and_theme_require_each_grant_and_stop_at_the_limit() {
    let source = SourceFile::new(
        "trusted/control.puml",
        include_str!("../fixtures/library-preprocessing/control.puml"),
    );
    let document = Document::scan(&source);
    let permissions = InputPermissions {
        local_files: true,
        functions_and_expressions: true,
        conditionals: true,
        loops: true,
        ..Default::default()
    };
    let expanded = document
        .expand_with_options(0, &Resolver::default(), grants(permissions))
        .unwrap();
    let block = expanded.analyze();
    block.validate_strict().unwrap();
    assert_eq!(names(&block), ["Hub", "West", "East"]);
    assert_eq!(block.model::<Structural>().unwrap().relations().len(), 2);
    assert!(expanded
        .text()
        .text()
        .contains("skinparam componentBackgroundColor #CCEEFF"));
    assert!(!expanded.text().text().contains("#FF0000"));

    for (permissions, field, location) in [
        (
            InputPermissions {
                local_files: false,
                ..permissions
            },
            "local_files",
            "!theme",
        ),
        (
            InputPermissions {
                functions_and_expressions: false,
                ..permissions
            },
            "functions_and_expressions",
            "!foreach",
        ),
        (
            InputPermissions {
                conditionals: false,
                ..permissions
            },
            "conditionals",
            "!if $station",
        ),
        (
            InputPermissions {
                loops: false,
                ..permissions
            },
            "loops",
            "!foreach",
        ),
    ] {
        let resolver = Resolver::default();
        let expanded = document
            .expand_with_options(0, &resolver, grants(permissions))
            .unwrap();
        assert!(expanded.diagnostics().any(|diagnostic| {
            diagnostic.kind == DiagnosticKind::PolicyDenied
                && diagnostic.message.ends_with(field)
                && diagnostic
                    .source
                    .as_ref()
                    .and_then(|span| expanded.authored_slice(span))
                    .is_some_and(|text| text.starts_with(location))
        }));
        if !permissions.local_files {
            assert!(resolver.0.lock().unwrap().requests.is_empty());
            assert!(!expanded.text().text().contains("#CCEEFF"));
        } else {
            assert_eq!(names(&expanded.analyze()), ["Hub"]);
        }
    }

    let mut options = grants(permissions);
    options.limits.max_operations = 0;
    let expanded = document
        .expand_with_options(0, &Resolver::default(), options)
        .unwrap();
    assert_eq!(names(&expanded.analyze()), ["Hub"]);
    assert!(expanded.diagnostics().any(|diagnostic| {
        diagnostic.kind == DiagnosticKind::ExpansionLimit
            && diagnostic.message.contains("operation")
            && diagnostic
                .source
                .as_ref()
                .and_then(|span| expanded.authored_slice(span))
                == Some("!foreach $station in %splitstr(\"West,,East\", \",\")")
    }));
}

#[test]
fn legacy_existence_guards_recover_without_a_conditional_grant() {
    let source = SourceFile::new(
        "trusted/guards.puml",
        include_str!("../fixtures/library-preprocessing/definition-guards.puml"),
    );
    let document = Document::scan(&source);
    let resolver = Resolver::default();
    let enabled = grants(InputPermissions {
        conditionals: true,
        macros_and_procedures: true,
        ..Default::default()
    });
    let block = document
        .expand_with_options(0, &resolver, enabled)
        .unwrap()
        .analyze();
    block.validate_strict().unwrap();
    assert_eq!(names(&block), ["Open", "Reset"]);

    let expanded = document
        .expand_with_options(
            0,
            &resolver,
            grants(InputPermissions {
                conditionals: false,
                ..enabled.permissions
            }),
        )
        .unwrap();
    assert!(expanded
        .diagnostics()
        .all(|d| d.kind == DiagnosticKind::PolicyDenied && d.message.ends_with("conditionals")));
    assert_eq!(expanded.diagnostics().count(), 2);
    assert!(!expanded.text().text().contains("component"));
}

#[test]
fn foreach_scalar_arrays_preserve_order_and_a_denied_loop_skips_its_body() {
    let source = source(
        "component First\n!foreach $item in [\"North wing\", \"South wing\"]\n\
         component \"$item\"\n!endfor\n!foreach $item in []\n!include never.iuml\n!endfor\ncomponent Last",
    );
    let resolver = Resolver::default();
    let document = Document::scan(&source);
    let enabled = grants(InputPermissions {
        loops: true,
        functions_and_expressions: true,
        local_files: true,
        ..Default::default()
    });
    let block = document
        .expand_with_options(0, &resolver, enabled)
        .unwrap()
        .analyze();
    block.validate_strict().unwrap();
    assert_eq!(names(&block), ["First", "North wing", "South wing", "Last"]);
    let denied = grants(InputPermissions {
        loops: false,
        ..enabled.permissions
    });
    let block = document
        .expand_with_options(0, &resolver, denied)
        .unwrap()
        .analyze();
    assert_eq!(names(&block), ["First", "Last"]);
    let diagnostics = block.validate_strict().unwrap_err();
    assert_eq!(diagnostics.len(), 2);
    assert!(diagnostics
        .iter()
        .all(|d| d.kind == DiagnosticKind::PolicyDenied
            && d.message.ends_with("loops")
            && source
                .slice(d.source.as_ref().unwrap())
                .unwrap()
                .starts_with("!foreach")));
    assert!(resolver.0.lock().unwrap().requests.is_empty());
}

#[test]
fn foreach_rebinds_an_unshadowed_loop_variable_between_iterations() {
    let source = SourceFile::new(
        "trusted/foreach-scope.puml",
        include_str!("../fixtures/library-preprocessing/foreach-scope.puml"),
    );
    let options = grants(InputPermissions {
        loops: true,
        conditionals: true,
        functions_and_expressions: true,
        ..Default::default()
    });
    let expanded = Document::scan(&source)
        .expand_with_options(0, &Resolver::default(), options)
        .unwrap();
    let block = expanded.analyze();
    block.validate_strict().unwrap();
    assert_eq!(names(&block), ["West station 1 -2 East "]);
}

#[test]
fn foreach_budget_recovers_authored_commands_and_sibling_blocks() {
    let source = SourceFile::new(
        "trusted/budget.puml",
        "@startuml
!foreach $station in [\"West\", \"East\"]
component $station
!endfor
component Last
@enduml
@startuml
component Sibling
@enduml
",
    );
    let mut options = grants(InputPermissions {
        loops: true,
        functions_and_expressions: true,
        ..Default::default()
    });
    let resolver = Resolver::default();
    let blocks = app(PlantUml::with_options(resolver.clone(), options))
        .analyze(NOTATION, &source)
        .unwrap();
    assert_eq!(names(&blocks[0]), ["West", "East", "Last"]);
    options.limits.max_operations = 7;
    let blocks = app(PlantUml::with_options(resolver, options))
        .analyze(NOTATION, &source)
        .unwrap();
    assert_eq!(names(&blocks[0]), ["West", "Last"]);
    let [diagnostic] = blocks[0].validate_strict().unwrap_err() else {
        panic!("expected one located operation limit");
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::ExpansionLimit);
    assert!(diagnostic.message.contains("operation"));
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("!foreach $station in [\"West\", \"East\"]")
    );
    blocks[1].validate_strict().unwrap();
    assert_eq!(names(&blocks[1]), ["Sibling"]);
}

#[test]
fn nested_procedures_forward_named_and_positional_values_with_commas() {
    let source = SourceFile::new(
        "trusted/named-macro-only.puml",
        include_str!("../fixtures/library-preprocessing/named-macro-only.puml"),
    );
    let options = grants(InputPermissions {
        macros_and_procedures: true,
        ..Default::default()
    });
    let expanded = Document::scan(&source)
        .expand_with_options(0, &Resolver::default(), options)
        .unwrap();
    let block = expanded.analyze();
    block.validate_strict().unwrap();
    assert_eq!(names(&block), ["Arrival, north", "Arrival, north", "Relay"]);
    let model = block.model::<Structural>().unwrap();
    assert_eq!(
        model
            .relations()
            .iter()
            .map(|edge| edge.label.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["dispatches", "continues"]
    );
    for (element, definition) in model.elements().iter().zip([
        r#"$endpoint($label=$label, $alias="Depot")"#,
        r#"$endpoint($label, "Station")"#,
    ]) {
        let [outer, inner] = element.origin.invocations.as_slice() else {
            panic!("expected both call sites");
        };
        assert_eq!(source.slice(&outer.definition), Some(definition));
        assert_eq!(
            source.slice(&inner.definition),
            Some(r#"$shape "$label" as $alias"#)
        );
    }
}

#[test]
fn inline_function_return_cannot_dispatch_a_generated_directive() {
    let source = source(
        "component Existing\n!function $directive() !return \"!include plain.iuml\"\n$directive()\ncomponent Last",
    );
    let resolver = Resolver::default();
    let options = grants(InputPermissions {
        functions_and_expressions: true,
        local_files: true,
        ..Default::default()
    });
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, options)
        .unwrap();
    let block = expanded.analyze();
    assert_eq!(names(&block), ["Existing", "Last"]);
    let [diagnostic] = block.validate_strict().unwrap_err() else {
        panic!("expected one coverage diagnostic");
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("$directive()")
    );
    assert!(resolver.0.lock().unwrap().requests.is_empty());
}

#[test]
fn interpolation_cannot_replace_the_authored_directive_keyword() {
    let source = source(
        "component Existing\n!$keyword = \"include\"\n!if %true()\n         !%get_variable_value(\"$keyword\") plain.iuml\n!endif\ncomponent Last",
    );
    let resolver = Resolver::default();
    let options = grants(InputPermissions {
        functions_and_expressions: true,
        local_files: true,
        conditionals: true,
        ..Default::default()
    });
    let expanded = Document::scan(&source)
        .expand_with_options(0, &resolver, options)
        .unwrap();
    let block = expanded.analyze();
    assert_eq!(names(&block), ["Existing", "Last"]);
    let [diagnostic] = block.validate_strict().unwrap_err() else {
        panic!("expected one coverage diagnostic");
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some(r#"!%get_variable_value("$keyword") plain.iuml"#)
    );
    assert!(resolver.0.lock().unwrap().requests.is_empty());
}

#[test]
fn invalid_named_calls_leave_argument_state_untouched() {
    for (call, in_conditional) in [
        (
            r#"$procedure(%set_variable_value("$changed", "yes"), $unknown="wrong")"#,
            false,
        ),
        (
            r#"$procedure($id="first", $id=%set_variable_value("$changed", "yes"))"#,
            false,
        ),
        (
            r#"$procedure($label=%set_variable_value("$changed", "yes"))"#,
            false,
        ),
        (
            r#"$function(%set_variable_value("$changed", "yes"), $unknown="wrong")"#,
            false,
        ),
        (
            r#"component $function($id="first", $id=%set_variable_value("$changed", "yes"))"#,
            false,
        ),
        (
            r#"component $function($label=%set_variable_value("$changed", "yes"))"#,
            false,
        ),
        (
            r#"Unquoted(P, Gateway API, %set_variable_value("$changed", "yes"), $unknown="wrong")"#,
            true,
        ),
    ] {
        let statement = if in_conditional {
            format!("!if 1\n{call}\n!endif")
        } else {
            call.to_owned()
        };
        let authored = source(&format!(
            "!procedure $procedure($id, $label = \"Default\")\ncomponent $label as $id\n!endprocedure\n\
             !unquoted procedure Unquoted($id, $label, $note = \"\")\ncomponent $label as $id\n!endprocedure\n\
             !function $function($id, $label = \"Default\") !return $id\n{statement}\n\
             !ifdef $changed\ncomponent Unwanted\n!endif\ncomponent After"
        ));
        let expanded = Document::scan(&authored)
            .expand_with_options(
                0,
                &Resolver::default(),
                grants(InputPermissions {
                    macros_and_procedures: true,
                    functions_and_expressions: true,
                    conditionals: true,
                    ..Default::default()
                }),
            )
            .unwrap();
        let diagnostics: Vec<_> = expanded.diagnostics().collect();
        let [diagnostic] = diagnostics.as_slice() else {
            panic!("expected one diagnostic for {call}, got {diagnostics:?}");
        };
        assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
        assert_eq!(
            authored.slice(diagnostic.source.as_ref().unwrap()),
            Some(call)
        );
        assert_eq!(names(&expanded.analyze()), ["After"], "{call}");
    }
}

#[test]
fn theme_object_define_captures_the_caller_value_and_retains_its_origin() {
    let source = SourceFile::new(
        "trusted/theme-capture.puml",
        include_str!("../fixtures/library-preprocessing/theme-capture.puml"),
    );
    let theme = SourceFile::new(
        "trusted/puml-theme-capture.puml",
        include_str!("../fixtures/library-preprocessing/puml-theme-capture.puml"),
    );
    let resolver = |_: &std::path::Path, path: &std::path::Path| {
        assert_eq!(path, std::path::Path::new("puml-theme-capture.puml"));
        Some(theme.clone())
    };
    let permissions = InputPermissions {
        local_files: true,
        macros_and_procedures: true,
        functions_and_expressions: true,
        conditionals: true,
        ..Default::default()
    };
    let document = Document::scan(&source);
    let expanded = document
        .expand_with_options(0, &resolver, grants(permissions))
        .unwrap();
    assert_eq!(
        expanded.diagnostics().count(),
        0,
        "{:?}",
        expanded.diagnostics().collect::<Vec<_>>()
    );
    let block = expanded.analyze();
    block.validate_strict().unwrap();
    assert_eq!(expanded.text().text().trim(), "component Example #EAF2F8");
    let element = &block.model::<Structural>().unwrap().elements()[0];
    let [invocation] = element.origin.invocations.as_slice() else {
        panic!("expected the macro invocation");
    };
    assert_eq!(
        theme.slice(&invocation.definition),
        Some("!define THM_BG #$color")
    );
    assert_eq!(
        source.slice(&invocation.site),
        Some("component Example THM_BG")
    );
    assert_eq!(invocation.includes.len(), 1);

    let denied = document
        .expand_with_options(
            0,
            &resolver,
            grants(InputPermissions {
                functions_and_expressions: false,
                ..permissions
            }),
        )
        .unwrap();
    assert!(denied.diagnostics().any(|diagnostic| {
        diagnostic.kind == DiagnosticKind::PolicyDenied
            && diagnostic.message.ends_with("functions_and_expressions")
            && diagnostic
                .source
                .as_ref()
                .and_then(|span| theme.slice(span))
                == Some("!define THM_BG #$color")
    }));
    assert!(!denied.text().text().contains("component Example #"));
}
