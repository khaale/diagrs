use std::{collections::HashMap, sync::OnceLock};

use serde_json::{json, Value};

use super::{InspectionVersion, InspectionView, SCHEMA, SCHEMA_V2};

struct Identity {
    v1: Option<&'static str>,
    v2: &'static str,
    definition: &'static str,
    view: InspectionView,
    family: Option<&'static str>,
}

// The closed wire payloads in the published schemas. A project-defined payload
// uses its own schema instead of adding an entry here.
const BUILT_IN: &[Identity] = &[
    Identity {
        v1: None,
        v2: "urn:diagrs:files:1",
        definition: "files",
        view: InspectionView::Model,
        family: Some("diagrs.files"),
    },
    Identity {
        v1: None,
        v2: "urn:diagrs:structured-data:1",
        definition: "structuredData",
        view: InspectionView::Model,
        family: Some("diagrs.structured-data"),
    },
    Identity {
        v1: Some("urn:diagrs:plantuml-ast:1"),
        v2: "urn:diagrs:plantuml-ast:2",
        definition: "plantumlAst",
        view: InspectionView::Ast,
        family: None,
    },
    Identity {
        v1: Some("urn:diagrs:structural:1"),
        v2: "urn:diagrs:structural:1",
        definition: "structural",
        view: InspectionView::Model,
        family: Some("diagrs.structural"),
    },
    Identity {
        v1: Some("urn:diagrs:sequence:1"),
        v2: "urn:diagrs:sequence:1",
        definition: "sequence",
        view: InspectionView::Model,
        family: Some("diagrs.sequence"),
    },
    Identity {
        v1: None,
        v2: "urn:diagrs:timing:1",
        definition: "timing",
        view: InspectionView::Model,
        family: Some("diagrs.timing"),
    },
    Identity {
        v1: None,
        v2: "urn:diagrs:state:1",
        definition: "state",
        view: InspectionView::Model,
        family: Some("diagrs.state"),
    },
    Identity {
        v1: None,
        v2: "urn:diagrs:activity:1",
        definition: "activity",
        view: InspectionView::Model,
        family: Some("diagrs.activity"),
    },
];

struct Contract {
    identity: &'static Identity,
    validator: jsonschema::Validator,
}

type Contracts = HashMap<&'static str, Contract>;

pub(super) fn validate(
    id: &str,
    version: InspectionVersion,
    view: InspectionView,
    family: Option<&str>,
    data: &Value,
) -> Result<(), String> {
    static V1: OnceLock<Contracts> = OnceLock::new();
    static V2: OnceLock<Contracts> = OnceLock::new();
    let registry = match version {
        InspectionVersion::V1 => &V1,
        InspectionVersion::V2 => &V2,
    };
    let contract = registry
        .get_or_init(|| contracts(version))
        .get(id)
        .ok_or("Unknown built-in payload schema")?;
    if view != contract.identity.view
        || contract
            .identity
            .family
            .is_some_and(|expected| family != Some(expected))
    {
        return Err("Built-in payload schema does not describe this view or family".to_owned());
    }
    contract
        .validator
        .validate(data)
        .map_err(|error| error.to_string())
}

fn contracts(version: InspectionVersion) -> Contracts {
    let wire: Value = serde_json::from_str(match version {
        InspectionVersion::V1 => SCHEMA,
        InspectionVersion::V2 => SCHEMA_V2,
    })
    .expect("embedded inspection schema");
    BUILT_IN
        .iter()
        .filter_map(|identity| {
            let id = match version {
                InspectionVersion::V1 => identity.v1?,
                InspectionVersion::V2 => identity.v2,
            };
            let schema = json!({
                "$defs": wire["$defs"],
                "$ref": format!("#/$defs/{}", identity.definition),
            });
            let validator = jsonschema::draft202012::new(&schema).expect("built-in payload schema");
            Some((
                id,
                Contract {
                    identity,
                    validator,
                },
            ))
        })
        .collect()
}
