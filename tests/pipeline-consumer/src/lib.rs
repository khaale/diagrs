//! A downstream application used to exercise the public pipeline contracts.

use diagrs::{Application, Block, Diagnostic, Family, Frontend, SourceFile, SourceSpan};

#[cfg(feature = "render")]
pub mod presentation;

pub const NOTATION: &str = "pipeline-consumer";
pub const FIXTURE: &str = include_str!("../fixtures/inventory.diagram");
pub const FIXTURE_PATH: &str = "inventory.diagram";

pub struct Inventory;

impl Family for Inventory {
    const KEY: &'static str = "pipeline-consumer.inventory";
    type Model = InventoryModel;
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct NodeId(usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RelationId(usize);

pub struct Node {
    pub id: NodeId,
    pub name: String,
    pub name_source: SourceSpan,
}

pub struct Relation {
    pub id: RelationId,
    pub from: NodeId,
    pub to: NodeId,
    pub from_source: SourceSpan,
    pub to_source: SourceSpan,
    pub source: SourceSpan,
}

#[derive(Default)]
pub struct InventoryModel {
    pub nodes: Vec<Node>,
    pub relations: Vec<Relation>,
}

impl InventoryModel {
    pub fn relation(&self, id: RelationId) -> Option<&Relation> {
        self.relations.get(id.0)
    }
}

struct Name<'a> {
    text: &'a str,
    source: SourceSpan,
}

enum Command<'a> {
    Declare(Name<'a>),
    Connect {
        from: Name<'a>,
        to: Name<'a>,
        source: SourceSpan,
    },
}

fn parse(source: &SourceFile) -> Result<Vec<Command<'_>>, Diagnostic> {
    let mut commands = Vec::new();
    let mut offset = 0;
    for raw in source.text().split_inclusive('\n') {
        let line = raw.trim_end_matches(['\r', '\n']);
        let start = offset;
        offset += raw.len();

        let span = |position, len| {
            source
                .span(start + position..start + position + len)
                .unwrap()
        };
        let name = |text: &str, position| {
            let range = span(position, text.len());
            if text.is_empty() || text.contains(char::is_whitespace) {
                return Err(Diagnostic::at("Expected a single name", range));
            }
            Ok(range)
        };
        let command = if let Some(text) = line.strip_prefix("node ") {
            Command::Declare(Name {
                text,
                source: name(text, "node ".len())?,
            })
        } else if let Some((from, to)) = line.split_once(" -> ") {
            Command::Connect {
                from: Name {
                    text: from,
                    source: name(from, 0)?,
                },
                to: Name {
                    text: to,
                    source: name(to, from.len() + " -> ".len())?,
                },
                source: span(0, line.len()),
            }
        } else {
            return Err(Diagnostic::at("Unknown command", span(0, line.len())));
        };
        commands.push(command);
    }
    Ok(commands)
}

fn lower(commands: Vec<Command<'_>>) -> Result<InventoryModel, Diagnostic> {
    let mut model = InventoryModel::default();
    for command in &commands {
        if let Command::Declare(name) = command {
            if model.nodes.iter().any(|node| node.name == name.text) {
                return Err(Diagnostic::at("Duplicate node", name.source.clone()));
            }
            model.nodes.push(Node {
                id: NodeId(model.nodes.len()),
                name: name.text.to_owned(),
                name_source: name.source.clone(),
            });
        }
    }

    let resolve = |name: &Name<'_>| {
        model
            .nodes
            .iter()
            .find(|node| node.name == name.text)
            .map(|node| node.id)
            .ok_or_else(|| Diagnostic::at("Unknown node", name.source.clone()))
    };
    for command in commands {
        if let Command::Connect { from, to, source } = command {
            model.relations.push(Relation {
                id: RelationId(model.relations.len()),
                from: resolve(&from)?,
                to: resolve(&to)?,
                from_source: from.source,
                to_source: to.source,
                source,
            });
        }
    }
    Ok(model)
}

struct InventoryFrontend;

impl Frontend for InventoryFrontend {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic> {
        let model = lower(parse(source)?)?;
        Ok(vec![Block::new::<Inventory>(source.full_span(), model)])
    }
}

pub fn application() -> Application {
    let mut app = Application::new();
    app.register_frontend(NOTATION, InventoryFrontend);
    app.register_family::<Inventory>().unwrap();
    app
}
