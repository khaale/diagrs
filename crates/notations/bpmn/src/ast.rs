//! Namespace-expanded XML elements and attributes with authored byte ranges.

use std::{collections::HashMap, ops::Range};

use diagrs_core::{
    inspection::{InspectionVersion, PayloadSchema, Projection, SourceRange, SyntaxProjector},
    Block, Diagnostic, DiagnosticKind, SourceFile, SourceSpan,
};
use serde_json::{json, Value};

pub(crate) const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
pub(crate) const BPMNDI: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
pub(crate) const DI: &str = "http://www.omg.org/spec/DD/20100524/DI";
pub(crate) const DC: &str = "http://www.omg.org/spec/DD/20100524/DC";

pub const SCHEMA: &str = include_str!("bpmn-xml-v1.schema.json");

#[derive(Clone, Debug)]
pub struct Ast {
    elements: Vec<Element>,
}

#[derive(Clone, Debug)]
pub struct Element {
    pub name: String,
    pub namespace: Option<String>,
    /// Index into `Ast::elements()` in document order.
    pub parent: Option<usize>,
    pub source: SourceSpan,
    pub attributes: Vec<Attribute>,
    /// Character data from a BPMN incoming or outgoing reference.
    pub flow_reference: Option<FlowReference>,
    children: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct FlowReference {
    pub value: String,
    /// The reference text, or the declaration for an empty or mixed lexical value.
    pub source: SourceSpan,
    pub(crate) reference_namespace: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String,
    pub namespace: Option<String>,
    /// XML-normalized value with character references decoded.
    pub value: String,
    /// The authored value between quotes, including any escape sequences.
    pub source: SourceSpan,
    pub(crate) reference_namespace: Option<String>,
}

impl Ast {
    pub fn parse(source: &SourceFile) -> Result<Self, Diagnostic> {
        // The default parser configuration disables DTDs. The frontend performs
        // no external resolution of any kind.
        let doc = roxmltree::Document::parse(source.text()).map_err(|error| {
            let (kind, span) = match error {
                roxmltree::Error::DtdDetected => {
                    (DiagnosticKind::Unsupported, doctype_span(source))
                }
                _ => (DiagnosticKind::Syntax, error_span(source, error.pos())),
            };
            Diagnostic::located(kind, error.to_string(), span)
        })?;
        let root = doc.root_element();
        if root.tag_name() != (MODEL, "definitions").into() {
            return Err(Diagnostic::located(
                DiagnosticKind::Unrecognized,
                "Expected a BPMN 2.0 definitions element",
                source.span(root.range()).expect("XML element byte range"),
            ));
        }

        let mut elements: Vec<Element> = Vec::new();
        let mut indices = HashMap::new();
        for element in root.descendants().filter(roxmltree::Node::is_element) {
            let index = elements.len();
            let parent = element
                .parent()
                .and_then(|node| indices.get(&node.id()).copied());
            indices.insert(element.id(), index);
            if let Some(parent) = parent {
                elements[parent].children.push(index);
            }
            let attributes = element
                .attributes()
                .map(|attribute| {
                    let value = attribute.value();
                    let reference_namespace = match (attribute.namespace(), attribute.name()) {
                        (None, "sourceRef" | "targetRef" | "bpmnElement") => {
                            reference_namespace(element, value)
                        }
                        _ => None,
                    };
                    Attribute {
                        name: attribute.name().to_owned(),
                        namespace: attribute.namespace().map(str::to_owned),
                        value: value.to_owned(),
                        source: source
                            .span(attribute_value_range(source.text(), attribute.range()))
                            .expect("XML value byte range"),
                        reference_namespace,
                    }
                })
                .collect();
            elements.push(Element {
                name: element.tag_name().name().to_owned(),
                namespace: element.tag_name().namespace().map(str::to_owned),
                parent,
                source: source
                    .span(element.range())
                    .expect("XML element byte range"),
                attributes,
                flow_reference: flow_reference(source, element),
                children: Vec::new(),
            });
        }
        Ok(Self { elements })
    }

    /// Elements in document order. Entry zero is the definitions element.
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    pub fn root(&self) -> &Element {
        &self.elements[0]
    }

    pub(crate) fn children<'a>(
        &'a self,
        element: &'a Element,
    ) -> impl Iterator<Item = &'a Element> {
        element.children.iter().map(|index| &self.elements[*index])
    }

    pub fn analyze(&self) -> Block {
        crate::lower::analyze(self)
    }
}

fn attribute_value_range(text: &str, range: Range<usize>) -> Range<usize> {
    // roxmltree compresses the offset returned by range_value(). Use the
    // complete attribute range to locate the delimiter even after long names
    // or whitespace.
    let quote = text[range.clone()]
        .find(['\'', '"'])
        .expect("parsed XML attribute has a quote");
    range.start + quote + 1..range.end - 1
}

fn reference_namespace(element: roxmltree::Node<'_, '_>, value: &str) -> Option<String> {
    let (prefix, _) = value.trim().split_once(':')?;
    element
        .lookup_namespace_uri(Some(prefix))
        .map(str::to_owned)
}

fn flow_reference(source: &SourceFile, element: roxmltree::Node<'_, '_>) -> Option<FlowReference> {
    let name = element.tag_name();
    if name.namespace() != Some(MODEL) || !matches!(name.name(), "incoming" | "outgoing") {
        return None;
    }

    let mut value = String::new();
    let mut text_range: Option<Range<usize>> = None;
    for text in element.children().filter(roxmltree::Node::is_text) {
        value.push_str(text.text().expect("XML text node"));
        let range = text.range();
        text_range = Some(text_range.map_or(range.clone(), |first| first.start..range.end));
    }
    let value = value.trim();
    let source_range = text_range
        .and_then(|range| {
            let authored = &source.text()[range.clone()];
            // If character references, CDATA or comments split the value,
            // retain the full declaration rather than a misleading slice.
            if value.is_empty() || authored.trim() != value {
                return None;
            }
            let start = range.start + authored.len() - authored.trim_start().len();
            source.span(start..start + value.len())
        })
        .unwrap_or_else(|| {
            source
                .span(element.range())
                .expect("XML element byte range")
        });
    Some(FlowReference {
        value: value.to_owned(),
        source: source_range,
        reference_namespace: reference_namespace(element, value),
    })
}

impl Element {
    pub(crate) fn is(&self, namespace: &str, name: &str) -> bool {
        self.namespace.as_deref() == Some(namespace) && self.name == name
    }

    /// An unqualified attribute. Default namespaces in XML qualify element names only.
    pub fn attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes
            .iter()
            .find(|attribute| attribute.namespace.is_none() && attribute.name == name)
    }

    pub(crate) fn value(&self, name: &str) -> Option<&str> {
        self.attribute(name)
            .map(|attribute| attribute.value.as_str())
    }
}

fn error_span(source: &SourceFile, position: roxmltree::TextPos) -> SourceSpan {
    // roxmltree's positions count LF-delimited lines and Unicode scalar columns.
    let text = source.text();
    let line = text
        .split_inclusive('\n')
        .nth(position.row.saturating_sub(1) as usize);
    let Some(line) = line else {
        return source.span(text.len()..text.len()).expect("EOF byte range");
    };
    let line_start = line.as_ptr() as usize - text.as_ptr() as usize;
    let (column, width) = line
        .char_indices()
        .nth(position.col.saturating_sub(1) as usize)
        .map_or((line.len(), 0), |(offset, ch)| (offset, ch.len_utf8()));
    let start = line_start + column;
    source
        .span(start..start + width)
        .expect("XML error byte range")
}

fn doctype_span(source: &SourceFile) -> SourceSpan {
    // roxmltree reports DTDs without an offset. Only the XML prolog can
    // contain this token. Skip comments and processing instructions there.
    let text = source.text();
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text).trim_start();
    while let Some(end) = if rest.starts_with("<!--") {
        Some("-->")
    } else if rest.starts_with("<?") {
        Some("?>")
    } else {
        None
    } {
        let Some((_, following)) = rest.split_once(end) else {
            return source.full_span();
        };
        rest = following.trim_start();
    }
    if rest.starts_with("<!DOCTYPE") {
        let start = text.len() - rest.len();
        return source
            .span(start..start + "<!DOCTYPE".len())
            .expect("DOCTYPE byte range");
    }
    source.full_span()
}

pub(crate) fn projector() -> SyntaxProjector {
    let schema = serde_json::from_str(SCHEMA).expect("BPMN AST schema JSON");
    SyntaxProjector::new(Projection::new(
        PayloadSchema::extension(&schema).expect("BPMN AST payload schema"),
        project,
    ))
}

fn project(ast: &Ast, _: InspectionVersion) -> Value {
    let elements: Vec<_> = ast
        .elements()
        .iter()
        .map(|element| {
            let attributes: Vec<_> = element.attributes.iter().map(|attribute| json!({
            "name": attribute.name, "namespace": attribute.namespace, "value": attribute.value,
            "source": SourceRange::from(&attribute.source),
        })).collect();
            json!({
                "name": element.name, "namespace": element.namespace, "parent": element.parent,
                "source": SourceRange::from(&element.source), "attributes": attributes,
                "flow_reference": element.flow_reference.as_ref().map(|reference| json!({
                    "value": reference.value, "source": SourceRange::from(&reference.source),
                })),
            })
        })
        .collect();
    json!({ "elements": elements })
}
