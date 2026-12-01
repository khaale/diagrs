use std::collections::HashMap;

use diagrs_core::Origin;

#[derive(Clone, Debug)]
pub struct Process {
    pub id: String,
    pub name: Option<String>,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeKind {
    StartEvent,
    EndEvent,
    Task,
    ExclusiveGateway,
}

impl NodeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StartEvent => "start_event",
            Self::EndEvent => "end_event",
            Self::Task => "task",
            Self::ExclusiveGateway => "exclusive_gateway",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub id: String,
    pub process: String,
    pub kind: NodeKind,
    pub name: Option<String>,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct SequenceFlow {
    pub id: String,
    pub process: String,
    pub source: String,
    pub target: String,
    pub name: Option<String>,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InsertError {
    EmptyId,
    DuplicateId,
    UnknownProcess,
    InvalidSource,
    InvalidTarget,
}

#[derive(Clone, Copy, Debug)]
enum Entry {
    Process(usize),
    Node(usize),
    Flow(usize),
}

/// A document's process inventory. Authored IDs are unique across all three
/// inventories. Each slice retains insertion order.
#[derive(Clone, Debug, Default)]
pub struct Model {
    processes: Vec<Process>,
    nodes: Vec<Node>,
    flows: Vec<SequenceFlow>,
    ids: HashMap<String, Entry>,
}

impl Model {
    pub fn processes(&self) -> &[Process] {
        &self.processes
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn flows(&self) -> &[SequenceFlow] {
        &self.flows
    }

    pub fn process(&self, id: &str) -> Option<&Process> {
        match self.ids.get(id)? {
            Entry::Process(index) => self.processes.get(*index),
            _ => None,
        }
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        match self.ids.get(id)? {
            Entry::Node(index) => self.nodes.get(*index),
            _ => None,
        }
    }

    pub fn flow(&self, id: &str) -> Option<&SequenceFlow> {
        match self.ids.get(id)? {
            Entry::Flow(index) => self.flows.get(*index),
            _ => None,
        }
    }

    pub fn nodes_in<'a>(&'a self, process: &'a str) -> impl Iterator<Item = &'a Node> {
        self.nodes
            .iter()
            .filter(move |node| node.process == process)
    }

    pub fn flows_in<'a>(&'a self, process: &'a str) -> impl Iterator<Item = &'a SequenceFlow> {
        self.flows
            .iter()
            .filter(move |flow| flow.process == process)
    }

    pub fn outgoing<'a>(&'a self, node: &'a str) -> impl Iterator<Item = &'a SequenceFlow> {
        self.flows.iter().filter(move |flow| flow.source == node)
    }

    pub fn incoming<'a>(&'a self, node: &'a str) -> impl Iterator<Item = &'a SequenceFlow> {
        self.flows.iter().filter(move |flow| flow.target == node)
    }

    pub fn insert_process(&mut self, process: Process) -> Result<(), InsertError> {
        self.register(&process.id, Entry::Process(self.processes.len()))?;
        self.processes.push(process);
        Ok(())
    }

    pub fn insert_node(&mut self, node: Node) -> Result<(), InsertError> {
        self.require_process(&node.process)?;
        self.register(&node.id, Entry::Node(self.nodes.len()))?;
        self.nodes.push(node);
        Ok(())
    }

    pub fn insert_flow(&mut self, flow: SequenceFlow) -> Result<(), InsertError> {
        self.require_process(&flow.process)?;
        if self
            .node(&flow.source)
            .is_none_or(|node| node.process != flow.process)
        {
            return Err(InsertError::InvalidSource);
        }
        if self
            .node(&flow.target)
            .is_none_or(|node| node.process != flow.process)
        {
            return Err(InsertError::InvalidTarget);
        }
        self.register(&flow.id, Entry::Flow(self.flows.len()))?;
        self.flows.push(flow);
        Ok(())
    }

    fn require_process(&self, id: &str) -> Result<(), InsertError> {
        self.process(id)
            .map(|_| ())
            .ok_or(InsertError::UnknownProcess)
    }

    fn register(&mut self, id: &str, value: Entry) -> Result<(), InsertError> {
        use std::collections::hash_map::Entry as MapEntry;

        if id.is_empty() {
            return Err(InsertError::EmptyId);
        }
        match self.ids.entry(id.to_owned()) {
            MapEntry::Occupied(_) => Err(InsertError::DuplicateId),
            MapEntry::Vacant(entry) => {
                entry.insert(value);
                Ok(())
            }
        }
    }
}
