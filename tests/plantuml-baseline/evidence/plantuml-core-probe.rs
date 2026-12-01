use plantuml_core::{
    classdiagram::ClassDiagram,
    command::UmlSource,
    preproc::split_blocks,
    psystem::create_psystem,
    tim::{
        loader::{preprocess, Defines},
        resolver::MemoryResolver,
    },
};
use std::{fs, path::Path, rc::Rc};

fn main() {
    for case in [
        "nested-packages",
        "hidden-edge",
        "local-include",
        "sequence-branches",
        "invalid-sequence",
        "hidden-plain",
        "hidden-left",
    ] {
        println!("=== {case}");
        let fixture = if case.starts_with("hidden-") {
            "hidden-edge"
        } else {
            case
        };
        let dir = Path::new("tests/plantuml-baseline/cases").join(fixture);
        let source = fs::read_to_string(dir.join("input.puml")).unwrap();
        let source = match case {
            "hidden-plain" => source.replace("right-", ""),
            "hidden-left" => source.replace("right", "left"),
            _ => source,
        };
        let mut resolver = MemoryResolver::default();
        if case == "local-include" {
            let include = fs::read_to_string(dir.join("defs.iuml")).unwrap();
            resolver.files.insert("defs.iuml".into(), include);
        }
        let block = split_blocks(&source, &[]).remove(0);
        let pre = preprocess(
            block,
            &Defines::new(),
            Rc::new(resolver),
            Default::default(),
        );
        println!("preprocess error: {:?}", pre.error);
        for line in &pre.lines {
            println!("{:?} {:?}", line.location(), line.string());
        }
        match create_psystem(&UmlSource::from_lines(pre.lines)) {
            Ok(diagram) => {
                println!("{:?}", diagram.base().diagram_type);
                if let Some(diagram) = diagram.as_any().downcast_ref::<ClassDiagram>() {
                    dump_group(&diagram.cuca.root_group());
                    for edge in diagram.links() {
                        println!(
                            "edge {} -> {} invisible={} hidden={} inverted={} length={} at {:?}",
                            edge.entity1().qualified_name(),
                            edge.entity2().qualified_name(),
                            edge.is_invis(),
                            edge.is_hidden_flag(),
                            edge.is_inverted(),
                            edge.length(),
                            edge.location()
                        );
                    }
                }
            }
            Err(error) => println!("{:?} {} {:?}", error.kind, error.message, error.line),
        }
    }
}

fn dump_group(group: &plantuml_core::abel::entity::Entity) {
    println!("group {:?}", group.qualified_name());
    for leaf in group.leafs() {
        println!(
            "leaf {} parent {:?}",
            leaf.qualified_name(),
            leaf.parent_container().map(|p| p.qualified_name())
        );
    }
    for child in group.groups() {
        dump_group(&child);
    }
}
