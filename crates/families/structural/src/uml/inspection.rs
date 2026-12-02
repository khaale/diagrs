use diagrs_core::inspection::{origin, InspectionVersion, PayloadSchema, Projection};
use serde_json::{json, Value};

use super::{class, deployment, object, use_case, Graph};

pub(super) fn projection<M>(project: fn(&M, InspectionVersion) -> Value) -> Projection<M> {
    projection_with_schema(include_str!("structural-uml-v1.schema.json"), project)
}

pub(super) fn projection_with_schema<M>(
    schema: &str,
    project: fn(&M, InspectionVersion) -> Value,
) -> Projection<M> {
    let schema = serde_json::from_str(schema).expect("structural UML schema JSON");
    Projection::new(
        PayloadSchema::extension(&schema).expect("structural UML payload schema"),
        project,
    )
}

fn elements<K: Copy, R>(graph: &Graph<K, R>, kind: impl Fn(K) -> &'static str) -> Vec<Value> {
    graph
        .elements()
        .iter()
        .map(|element| {
            json!({
                "id": element.id.0, "kind": kind(element.kind), "name": element.name,
                "alias": element.alias, "parent": element.parent.map(|id| id.0),
                "origin": origin(&element.origin),
            })
        })
        .collect()
}

fn relations<K, R: Copy>(graph: &Graph<K, R>, kind: impl Fn(R) -> &'static str) -> Vec<Value> {
    graph
        .relations()
        .iter()
        .map(|relation| {
            json!({
                "id": relation.id.0, "kind": kind(relation.kind),
                "from": relation.from.0, "to": relation.to.0, "label": relation.label,
                "origin": origin(&relation.origin),
            })
        })
        .collect()
}

pub(super) fn class(model: &class::Model, version: InspectionVersion) -> Value {
    use class::{ClassifierKind::*, MemberKind::*, RelationKind::*};
    let members: Vec<_> = model
        .members()
        .iter()
        .map(|member| {
            let kind = match member.kind {
                Attribute => "attribute",
                Operation => "operation",
                EnumLiteral => "enum_literal",
                Separator => "separator",
            };
            let mut fact = json!({
                "id": member.id.0, "owner": member.owner.0, "kind": kind,
                "name": member.name, "type_name": member.type_name, "origin": origin(&member.origin),
            });
            if let Some(visibility) = member.visibility {
                fact["visibility"] = json!(visibility.as_str());
            }
            if member.details.required {
                fact["required"] = json!(true);
            }
            if !member.details.stereotypes.is_empty() {
                fact["stereotypes"] = json!(member.details.stereotypes);
            }
            if member.details.is_static {
                fact["is_static"] = json!(true);
            }
            if member.details.is_abstract {
                fact["is_abstract"] = json!(true);
            }
            if !member.parameters.is_empty() {
                fact["parameters"] = Value::Array(
                    member.parameters.iter().map(|parameter| json!({
                        "name": parameter.name, "type_name": parameter.type_name,
                        "origin": origin(&parameter.origin),
                    })).collect(),
                );
            }
            fact
        })
        .collect();
    let mut classifiers = elements(model.graph(), |kind| match kind {
        Class => "class",
        AbstractClass => "abstract_class",
        Interface => "interface",
        Enum => "enum",
        Entity => "entity",
    });
    for (fact, classifier) in classifiers.iter_mut().zip(model.graph().elements()) {
        let roles = model.stereotypes(classifier.id);
        if !roles.is_empty() {
            fact["stereotypes"] = json!(roles);
        }
        if let Some(spot) = model.spot(classifier.id) {
            fact["spot"] = json!({"letter": spot.letter, "color": spot.color});
        }
    }
    let mut links = relations(model.graph(), |kind| match kind {
        Inheritance => "inheritance",
        Realization => "realization",
        Association => "association",
        DirectedAssociation => "directed_association",
        Composition => "composition",
        Aggregation => "aggregation",
        EntityRelationship => "entity_relationship",
    });
    for (fact, link) in links.iter_mut().zip(model.graph().relations()) {
        if let Some(details) = model.relation_details(link.id) {
            for (key, endpoint) in [("from_end", &details.from), ("to_end", &details.to)] {
                let mut end = serde_json::Map::new();
                if let Some(text) = &endpoint.multiplicity {
                    end.insert("multiplicity".into(), json!(text));
                }
                if let Some(cardinality) = endpoint.cardinality {
                    end.insert("cardinality".into(), json!(cardinality.as_str()));
                }
                if !end.is_empty() {
                    fact[key] = Value::Object(end);
                }
            }
        }
    }
    let mut payload = json!({
        "kind": "class", "elements": classifiers, "relations": links, "members": members,
    });
    if version == InspectionVersion::V2 && !model.packages().is_empty() {
        payload["packages"] = json!(model
            .packages()
            .iter()
            .map(|package| {
                let mut fact = json!({
                    "id": package.id.0, "name": package.name, "alias": package.alias,
                    "parent": package.parent.map(|id| id.0), "origin": origin(&package.origin),
                });
                if !package.reopened.is_empty() {
                    fact["reopened"] =
                        json!(package.reopened.iter().map(origin).collect::<Vec<_>>());
                }
                fact
            })
            .collect::<Vec<_>>());
        payload["membership"] = json!(model
            .graph()
            .elements()
            .iter()
            .filter_map(|element| {
                model.package_of(element.id).map(|package| {
                    json!({
                        "classifier": element.id.0, "package": package.0,
                    })
                })
            })
            .collect::<Vec<_>>());
    }
    payload
}

pub(super) fn object(model: &object::Model, _: InspectionVersion) -> Value {
    use object::{ElementKind::*, RelationKind::*};
    let fields: Vec<_> = model
        .fields()
        .iter()
        .map(|field| {
            json!({
                "owner": field.owner.0, "name": field.name, "value": field.value,
                "origin": origin(&field.origin),
            })
        })
        .collect();
    json!({
        "kind": "object",
        "elements": elements(model.graph(), |kind| match kind {
            Instance => "instance",
        }),
        "relations": relations(model.graph(), |kind| match kind {
            Link => "link",
            DirectedLink => "directed_link",
        }),
        "fields": fields,
    })
}

pub(super) fn use_case(model: &use_case::Model, _: InspectionVersion) -> Value {
    use use_case::{ElementKind::*, RelationKind::*};
    json!({
        "kind": "use_case",
        "elements": elements(model.graph(), |kind| match kind {
            Actor => "actor",
            UseCase => "use_case",
            Boundary => "boundary",
        }),
        "relations": relations(model.graph(), |kind| match kind {
            Association | DirectedAssociation => "association",
            Include => "include",
            Extend => "extend",
        }),
    })
}

pub(super) fn deployment(model: &deployment::Model, _: InspectionVersion) -> Value {
    use deployment::{ElementKind::*, RelationKind::*};
    json!({
        "kind": "deployment",
        "elements": elements(model.graph(), |kind| match kind {
            Node => "node",
            Artifact => "artifact",
        }),
        "relations": relations(model.graph(), |kind| match kind {
            Connection => "connection",
            DirectedConnection => "directed_connection",
        }),
    })
}
