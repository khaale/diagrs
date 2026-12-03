//! Notation-independent models for declared file trees and structured data.

mod inspection;
#[cfg(feature = "presentation")]
pub mod presentation;

use std::collections::HashMap;

use diagrs_core::{inspection::Projection, Family, Origin, Styled};

/// Source-authored appearance for file and structured data outlines.
#[derive(Clone, Debug, Default)]
pub struct Presentation {
    /// YAML booleans and nulls use plain text in PlantUML.
    pub yaml_scalars: bool,
    pub canvas: Option<diagrs_core::Styled<[u8; 3]>>,
    pub canvas_decoration: diagrs_core::CanvasDecoration,
    pub node: diagrs_core::ElementStyle,
    pub header: diagrs_core::ElementStyle,
    pub separator: diagrs_core::ElementStyle,
    pub arrow: diagrs_core::ElementStyle,
    /// Paint for the parent row that displays each selected value.
    pub row_highlights: HashMap<ValueId, RowHighlight>,
}

#[derive(Clone, Debug)]
pub struct RowHighlight {
    pub origin: Origin,
    pub fill: Styled<[u8; 3]>,
    pub fill_opacity: Option<Styled<u8>>,
    pub key_ink: RowInk,
    pub value_ink: RowInk,
}

#[derive(Clone, Debug, Default)]
pub struct RowInk {
    pub color: Option<Styled<[u8; 3]>>,
    pub opacity: Option<Styled<u8>>,
}

pub struct Files;

impl Family for Files {
    const KEY: &'static str = "diagrs.files";
    type Model = FileTree;

    fn model_projector() -> Option<Projection<FileTree>> {
        Some(inspection::files())
    }
}

/// Index into the owning tree's entries.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct EntryId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    Directory,
    File,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub parent: Option<EntryId>,
    pub kind: EntryKind,
    pub name: String,
    /// The authored segment that first introduced this entry.
    pub origin: Origin,
}

#[derive(Clone, Debug, Default)]
pub struct FileTree {
    /// In first appearance order. Each parent precedes its children.
    pub entries: Vec<Entry>,
}

pub struct StructuredData;

impl Family for StructuredData {
    const KEY: &'static str = "diagrs.structured-data";
    type Model = Data;

    fn model_projector() -> Option<Projection<Data>> {
        Some(inspection::data())
    }
}

#[derive(Clone, Debug)]
pub struct Data {
    pub root: ValueId,
    /// Postorder: each value follows its children.
    pub values: Vec<Value>,
}

/// Index into the owning document's values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ValueId(pub usize);

#[derive(Clone, Debug)]
pub struct Value {
    pub kind: ValueKind,
    pub origin: Origin,
}

#[derive(Clone, Debug)]
pub struct Member {
    pub key: String,
    pub key_origin: Origin,
    pub value: ValueId,
}

#[derive(Clone, Debug)]
pub enum ValueKind {
    /// In authored order, including repeated keys.
    Object(Vec<Member>),
    /// In authored index order.
    Array(Vec<ValueId>),
    String(String),
    /// The exact authored number token.
    Number(String),
    Boolean(bool),
    Null,
}
