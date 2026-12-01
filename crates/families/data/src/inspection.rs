use diagrs_core::inspection::{origin, PayloadSchema, Projection};
use serde_json::{json, Value};

use crate::{Data, EntryKind, FileTree, ValueKind};

pub(crate) fn files() -> Projection<FileTree> {
    Projection::new(
        PayloadSchema::built_in_v2("urn:diagrs:files:1").expect("built-in schema URI"),
        |model, _| {
            let entries: Vec<_> = model
                .entries
                .iter()
                .enumerate()
                .map(|(id, entry)| {
                    json!({
                        "id": id,
                        "parent": entry.parent.map(|parent| parent.0),
                        "kind": match entry.kind {
                            EntryKind::Directory => "directory",
                            EntryKind::File => "file",
                        },
                        "name": entry.name,
                        "origin": origin(&entry.origin),
                    })
                })
                .collect();
            json!({"kind": "files", "entries": entries})
        },
    )
}

pub(crate) fn data() -> Projection<Data> {
    Projection::new(
        PayloadSchema::built_in_v2("urn:diagrs:structured-data:1").expect("built-in schema URI"),
        |model, _| {
            let values: Vec<_> = model
                .values
                .iter()
                .enumerate()
                .map(|(id, value)| {
                    let (kind, content): (&str, Value) = match &value.kind {
                        ValueKind::Object(members) => (
                            "object",
                            Value::Array(
                                members
                                    .iter()
                                    .map(|member| {
                                        json!({
                                            "key": member.key,
                                            "key_origin": origin(&member.key_origin),
                                            "value": member.value.0,
                                        })
                                    })
                                    .collect(),
                            ),
                        ),
                        ValueKind::Array(items) => {
                            ("array", json!(items.iter().map(|item| item.0).collect::<Vec<_>>()))
                        }
                        ValueKind::String(text) => ("string", json!(text)),
                        ValueKind::Number(token) => ("number", json!(token)),
                        ValueKind::Boolean(value) => ("boolean", json!(value)),
                        ValueKind::Null => ("null", Value::Null),
                    };
                    json!({"id": id, "kind": kind, "value": content, "origin": origin(&value.origin)})
                })
                .collect();
            json!({"kind": "structured_data", "root": model.root.0, "values": values})
        },
    )
}
