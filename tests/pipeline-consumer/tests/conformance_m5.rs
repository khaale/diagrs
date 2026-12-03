use std::path::Path;

use diagrs::{
    activity::{Activity, NodeKind},
    plantuml::{
        BundledLibraries, Document, IncludeResolver, InputOptions, InputPermissions, PlantUml,
        ResourceError, ResourceRequest, ResourceTarget, NOTATION,
    },
    sequence::{Model as SequenceModel, Sequence},
    structural::{ElementKind, Structural},
    Application, DiagnosticKind, SourceFile,
};

const C4: &str = include_str!("../../plantuml-baseline/cases/c4-container/input.puml");
const LOCAL: &str = include_str!("../../plantuml-baseline/cases/local-person/input.puml");
const MIXED: &str =
    include_str!("../../plantuml-baseline/cases/mixed-sequence-activity/input.puml");

fn app(resolver: impl IncludeResolver + 'static, permissions: InputPermissions) -> Application {
    let mut app = Application::new();
    app.register_frontend(
        NOTATION,
        PlantUml::with_options(
            resolver,
            InputOptions {
                permissions,
                ..Default::default()
            },
        ),
    );
    app.register_family::<Structural>().unwrap();
    app.register_family::<Sequence>().unwrap();
    app.register_family::<Activity>().unwrap();
    app
}

fn c4_permissions() -> InputPermissions {
    InputPermissions {
        bundled_libraries: true,
        macros_and_procedures: true,
        functions_and_expressions: true,
        conditionals: true,
        loops: true,
        ..Default::default()
    }
}

#[test]
fn unchanged_c4_uses_structural_queries_and_keeps_transitive_origins() {
    let source = SourceFile::new("input.puml", C4);
    let blocks = app(BundledLibraries, c4_permissions())
        .analyze(NOTATION, &source)
        .unwrap();
    let [block] = blocks.as_slice() else {
        panic!("expected one block")
    };
    block.validate_strict().unwrap();
    let model = block.model::<Structural>().unwrap();
    assert_eq!(model.elements().len(), 2);

    let lookup = |role: &str, alias: &str, name: &str, call: &str| {
        let matches: Vec<_> = model.with_role(role).collect();
        let [element] = matches.as_slice() else {
            panic!("expected one {role}")
        };
        assert_eq!(element.alias.as_deref(), Some(alias));
        assert_eq!(element.name, name);
        assert_eq!(element.kind, ElementKind::Rectangle);
        assert_eq!(element.roles, [role]);
        assert_eq!(source.slice(element.origin.location()), Some(call));
        assert!(element
            .origin
            .invocations
            .iter()
            .any(|invocation| { invocation.definition.path().ends_with("C4/C4.puml") }));
        element.id
    };
    let person = lookup("person", "U", "User", r#"Person(U, "User")"#);
    let container = lookup(
        "container",
        "Api",
        "API",
        r#"Container(Api, "API", "Rust")"#,
    );
    let [relation] = model.relations() else {
        panic!("expected one relation")
    };
    assert_eq!(
        (relation.from, relation.to, relation.label.as_deref()),
        (person, container, Some("calls"))
    );
    assert_eq!(
        source.slice(relation.origin.location()),
        Some(r#"Rel(U, Api, "calls")"#)
    );

    let expanded = Document::scan(&source)
        .expand_with_options(
            0,
            &BundledLibraries,
            InputOptions {
                permissions: c4_permissions(),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        expanded
            .origin_map()
            .last()
            .unwrap()
            .origin
            .includes
            .iter()
            .map(|site| expanded.authored_slice(site))
            .collect::<Vec<_>>(),
        [
            Some("!include <C4/C4_Container>"),
            Some("!include <C4/C4_Context>"),
            Some("!include <C4/C4>")
        ]
    );
    assert_eq!(relation.origin.invocations.len(), 2);
    let expanded_relation = expanded.origin_map().last().unwrap();
    let [public_call, helper_call] = expanded_relation.origin.invocations.as_slice() else {
        panic!("expected a nested call");
    };
    assert_eq!(
        expanded.authored_slice(&public_call.definition),
        Some(r#"$getRel("-->>", $from, $to, $label, $techn, $descr, $sprite, $tags, $link)"#)
    );
    assert_eq!(
        expanded.authored_slice(&helper_call.definition),
        Some("!return $rel")
    );
    assert_eq!(
        expanded.text().slice(&expanded_relation.expanded),
        Some("U -->> Api : **calls**")
    );
}

#[test]
fn local_same_name_procedure_has_the_role_emitted_by_its_body() {
    fn resolver(including: &Path, relative: &Path) -> Option<SourceFile> {
        (including == Path::new("input.puml") && relative == Path::new("defs.iuml")).then(|| {
            SourceFile::new(
                relative,
                include_str!("../../plantuml-baseline/cases/local-person/defs.iuml"),
            )
        })
    }

    let source = SourceFile::new("input.puml", LOCAL);
    let blocks = app(
        resolver,
        InputPermissions {
            local_files: true,
            macros_and_procedures: true,
            ..Default::default()
        },
    )
    .analyze(NOTATION, &source)
    .unwrap();
    blocks[0].validate_strict().unwrap();
    let model = blocks[0].model::<Structural>().unwrap();
    let [element] = model.elements() else {
        panic!("expected one rectangle")
    };
    assert_eq!(element.kind, ElementKind::Rectangle);
    assert_eq!(element.alias.as_deref(), Some("Worker"));
    assert_eq!(element.name, "Batch worker");
    assert_eq!(element.roles, ["service"]);
    assert_eq!(model.with_role("person").count(), 0);
    assert_eq!(
        source.slice(element.origin.location()),
        Some(r#"Person(Worker, "Batch worker")"#)
    );
}

#[test]
fn disabled_bundled_include_and_procedure_have_independent_denials() {
    struct NoResources;
    impl IncludeResolver for NoResources {
        fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
            panic!("a denied include reached the resolver");
        }
    }

    let source = SourceFile::new("input.puml", C4);
    let defaults = app(NoResources, InputPermissions::default())
        .analyze(NOTATION, &source)
        .unwrap();
    let denied = defaults[0]
        .diagnostics()
        .iter()
        .find(|problem| problem.kind == DiagnosticKind::PolicyDenied)
        .unwrap();
    assert_eq!(
        source.slice(denied.source.as_ref().unwrap()),
        Some("!include <C4/C4_Container>")
    );
    assert!(denied.message.ends_with("bundled_libraries"));

    let blocks = app(
        BundledLibraries,
        InputPermissions {
            bundled_libraries: true,
            ..Default::default()
        },
    )
    .analyze(NOTATION, &source)
    .unwrap();
    assert!(blocks[0].model::<Structural>().is_none());
    let diagnostics = blocks[0].validate_strict().unwrap_err();
    for call in [
        r#"Person(U, "User")"#,
        r#"Container(Api, "API", "Rust")"#,
        r#"Rel(U, Api, "calls")"#,
    ] {
        assert!(
            diagnostics.iter().any(|problem| {
                problem.kind == DiagnosticKind::PolicyDenied
                    && problem.message.ends_with("macros_and_procedures")
                    && problem
                        .source
                        .as_ref()
                        .and_then(|location| source.slice(location))
                        == Some(call)
            }),
            "missing denial at {call}"
        );
    }
}

#[test]
fn nested_bundled_destination_remains_under_resolver_control() {
    struct AllowFirstInclude;
    impl IncludeResolver for AllowFirstInclude {
        fn resolve_resource(
            &self,
            request: ResourceRequest<'_>,
        ) -> Result<SourceFile, ResourceError> {
            match request.target {
                ResourceTarget::BundledLibrary("C4/C4_Container") => {
                    BundledLibraries.resolve_resource(request)
                }
                ResourceTarget::BundledLibrary("C4/C4_Context") => Err(ResourceError::Denied),
                _ => panic!("unexpected resource access"),
            }
        }
    }

    let source = SourceFile::new("input.puml", C4);
    let blocks = app(AllowFirstInclude, c4_permissions())
        .analyze(NOTATION, &source)
        .unwrap();
    let diagnostics = blocks[0].validate_strict().unwrap_err();
    let denied = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.kind == DiagnosticKind::PolicyDenied)
        .unwrap();
    assert!(denied.message.contains("bundled_libraries"));
    assert_eq!(
        denied.source.as_ref().unwrap().path(),
        Path::new("<stdlib>/C4/C4_Container.puml")
    );
}

#[test]
fn sequence_and_activity_keep_independent_models() {
    let source = SourceFile::new("input.puml", MIXED);
    let blocks = app(BundledLibraries, InputPermissions::default())
        .analyze(NOTATION, &source)
        .unwrap();
    let [covered, activity] = blocks.as_slice() else {
        panic!("expected two blocks")
    };
    covered.validate_strict().unwrap();
    let sequence = covered.model::<Sequence>().unwrap();
    let [(_, message, _)] = sequence
        .messages_in(SequenceModel::ROOT)
        .collect::<Vec<_>>()[..]
    else {
        panic!("expected the first block's message");
    };
    assert_eq!(
        sequence
            .participant(message.source.participant().unwrap())
            .unwrap()
            .name,
        "A"
    );
    assert_eq!(
        sequence
            .participant(message.target.participant().unwrap())
            .unwrap()
            .name,
        "B"
    );
    assert_eq!(message.label.as_deref(), Some("request"));
    activity.validate_strict().unwrap();
    let model = activity.model::<Activity>().unwrap();
    assert_eq!(
        model.nodes[1].kind,
        NodeKind::Action("Process request".to_owned())
    );
    assert_eq!(
        source.slice(model.nodes[1].origin.location()),
        Some(":Process request;")
    );
    assert!(activity.model::<Sequence>().is_none());
    assert!(activity.model::<Structural>().is_none());
}

#[test]
fn original_library_evaluates_its_shape_condition() {
    let source = SourceFile::new(
        "portrait.puml",
        C4.replace("Person(U", "!$portraitPerson = \"portrait\"\nPerson(U"),
    );
    let expanded = Document::scan(&source)
        .expand_with_options(
            0,
            &BundledLibraries,
            InputOptions {
                permissions: c4_permissions(),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(expanded.diagnostics().next().is_none());
    let person = expanded
        .origin_map()
        .iter()
        .find(|entry| source.slice(entry.origin.location()) == Some(r#"Person(U, "User")"#))
        .unwrap();
    assert!(expanded
        .text()
        .slice(&person.expanded)
        .unwrap()
        .starts_with("actor "));
    assert!(expanded
        .authored_slice(&person.origin.authored)
        .unwrap()
        .starts_with("actor "));
}

#[test]
fn c4_evaluation_respects_the_three_additional_grants() {
    let source = SourceFile::new("input.puml", C4);
    let allowed = c4_permissions();
    for (permission, options) in [
        (
            "functions_and_expressions",
            InputPermissions {
                functions_and_expressions: false,
                ..allowed
            },
        ),
        (
            "conditionals",
            InputPermissions {
                conditionals: false,
                ..allowed
            },
        ),
        (
            "loops",
            InputPermissions {
                loops: false,
                ..allowed
            },
        ),
    ] {
        let blocks = app(BundledLibraries, options)
            .analyze(NOTATION, &source)
            .unwrap();
        let diagnostics = blocks[0].validate_strict().unwrap_err();
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.kind == DiagnosticKind::PolicyDenied
                    && diagnostic.message.ends_with(permission)
                    && diagnostic
                        .source
                        .as_ref()
                        .is_some_and(|span| span.path().starts_with("<stdlib>"))
            }),
            "expected a located policy denial for {permission}: {diagnostics:?}"
        );
    }
}

#[test]
fn tim_loop_exhausts_the_request_budget_and_recovers_following_commands() {
    use diagrs::plantuml::ExpansionLimits;

    let source = SourceFile::new(
        "loop.puml",
        "@startuml\ncomponent Before\n\
         !function $spin()\n!while (%true())\n!endwhile\n!return \"\"\n!endfunction\n\
         !unquoted procedure Spin()\n$spin()\n!endprocedure\nSpin()\n\
         component After\n@enduml\n",
    );
    let expanded = Document::scan(&source)
        .expand_with_options(
            0,
            &BundledLibraries,
            InputOptions {
                permissions: c4_permissions(),
                limits: ExpansionLimits {
                    max_operations: 40,
                    ..Default::default()
                },
            },
        )
        .unwrap();
    let block = expanded.analyze();
    let model = block.model::<Structural>().unwrap();
    let names: Vec<_> = model
        .elements()
        .iter()
        .map(|element| element.name.as_str())
        .collect();
    assert_eq!(names, ["Before", "After"]);
    let [diagnostic] = block.diagnostics() else {
        panic!("expected an expansion limit")
    };
    assert_eq!(diagnostic.kind, DiagnosticKind::ExpansionLimit);
    assert_eq!(
        source.slice(diagnostic.source.as_ref().unwrap()),
        Some("Spin()")
    );
}

#[test]
fn literal_procedure_argument_can_select_a_conditional_branch() {
    let source = SourceFile::new(
        "conditional.puml",
        "@startuml\n!unquoted procedure Display($flag)\n\
         !if ($flag == \"yes\")\nrectangle Shown\n!else\nrectangle Hidden\n!endif\n\
         !endprocedure\nDisplay(\"yes\")\n@enduml\n",
    );
    let permissions = InputPermissions {
        macros_and_procedures: true,
        functions_and_expressions: true,
        conditionals: true,
        ..Default::default()
    };
    let blocks = app(BundledLibraries, permissions)
        .analyze(NOTATION, &source)
        .unwrap();
    blocks[0].validate_strict().unwrap();
    let [element] = blocks[0].model::<Structural>().unwrap().elements() else {
        panic!("expected exactly the selected rectangle");
    };
    assert_eq!(element.name, "Shown");
    assert_eq!(
        source.slice(element.origin.location()),
        Some(r#"Display("yes")"#)
    );
}

#[test]
fn function_resource_requests_are_diagnosed_without_dispatch() {
    struct NoResources;
    impl IncludeResolver for NoResources {
        fn resolve_resource(&self, _: ResourceRequest<'_>) -> Result<SourceFile, ResourceError> {
            panic!("requests inside functions are outside the executable subset");
        }
    }

    let source = SourceFile::new(
        "nested.puml",
        "@startuml\ncomponent Existing\n\
         !function $inner()\n!include https://invalid.example/input.puml\n\
         !return \"\"\n!endfunction\n\
         !unquoted procedure Entry()\n$inner()\n!endprocedure\nEntry()\n@enduml\n",
    );
    for urls in [false, true] {
        let options = InputPermissions {
            urls,
            macros_and_procedures: true,
            functions_and_expressions: true,
            ..Default::default()
        };
        let blocks = app(NoResources, options)
            .analyze(NOTATION, &source)
            .unwrap();
        let [diagnostic] = blocks[0].validate_strict().unwrap_err() else {
            panic!("expected the resource diagnostic");
        };
        if urls {
            assert_eq!(diagnostic.kind, DiagnosticKind::Unsupported);
        } else {
            assert_eq!(diagnostic.kind, DiagnosticKind::PolicyDenied);
            assert!(diagnostic.message.ends_with("urls"));
            assert_eq!(
                source.slice(diagnostic.source.as_ref().unwrap()),
                Some("!include https://invalid.example/input.puml")
            );
        }
    }
}

#[test]
fn bundled_container_accepts_named_label_and_technology_in_either_order() {
    let source = SourceFile::new(
        "named.puml",
        include_str!("../fixtures/library-preprocessing/c4-named.puml"),
    );
    let blocks = app(BundledLibraries, c4_permissions())
        .analyze(NOTATION, &source)
        .unwrap();
    blocks[0].validate_strict().unwrap();
    let model = blocks[0].model::<Structural>().unwrap();
    let visitor = model.with_role("person").next().unwrap();
    let checkout = model.with_role("container").next().unwrap();
    assert_eq!(visitor.name, "Site visitor");
    assert_eq!(checkout.name, "Checkout API");
    assert_eq!(checkout.alias.as_deref(), Some("Checkout"));
    assert_eq!(
        source.slice(checkout.origin.location()),
        Some(r#"Container(Checkout, $techn="Rust", $label="Checkout API")"#)
    );
    assert!(checkout.origin.invocations.iter().any(|invocation| {
        invocation
            .definition
            .path()
            .ends_with("C4/C4_Container.puml")
    }));
    let [relation] = model.relations() else {
        panic!("expected one relation");
    };
    assert_eq!(
        (relation.from, relation.to, relation.label.as_deref()),
        (visitor.id, checkout.id, Some("places order"))
    );
}

#[test]
fn bundled_container_accepts_unquoted_multiword_text_and_named_arguments() {
    let source = SourceFile::new(
        "c4-arguments.puml",
        include_str!("../fixtures/library-preprocessing/c4-arguments.puml"),
    );
    let blocks = app(BundledLibraries, c4_permissions())
        .analyze(NOTATION, &source)
        .unwrap();
    blocks[0].validate_strict().unwrap();
    let model = blocks[0].model::<Structural>().unwrap();
    let [reader, api] = model.elements() else {
        panic!("expected two elements");
    };
    assert_eq!(api.name, "Gateway API");
    assert_eq!(api.roles, ["container"]);
    let call = r#"Container(Api, Gateway API, $descr="Receives calls", $techn="Rust")"#;
    assert_eq!(source.slice(api.origin.location()), Some(call));
    let [relation] = model.relations() else {
        panic!("expected one relationship");
    };
    assert_eq!((relation.from, relation.to), (reader.id, api.id));
    assert!(relation.label.as_ref().unwrap().contains("calls, reads"));

    let denied = Document::scan(&source)
        .expand_with_options(
            0,
            &BundledLibraries,
            InputOptions {
                permissions: InputPermissions {
                    macros_and_procedures: false,
                    ..c4_permissions()
                },
                ..Default::default()
            },
        )
        .unwrap();
    assert!(denied.diagnostics().any(|diagnostic| {
        diagnostic.kind == DiagnosticKind::PolicyDenied
            && diagnostic.message.ends_with("macros_and_procedures")
            && diagnostic
                .source
                .as_ref()
                .and_then(|span| source.slice(span))
                == Some(call)
    }));
}
