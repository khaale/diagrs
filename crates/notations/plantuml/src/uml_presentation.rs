use diagrs_core::{
    rich_text::RichDocument, Block, EngineRequest, ExpansionSpan, StyleProperty, UmlPresentation,
};

use crate::{
    ast::{shared::Command, Ast, NodeKind},
    creole, styles,
};

pub(super) struct Source<'a, 'text> {
    ast: &'a Ast<'text>,
    diagram: &'static str,
    rules: Vec<StyleProperty>,
    legacy_arrow_stroke: diagrs_core::ElementStyle,
    data: UmlPresentation,
    engine: Option<EngineRequest>,
}

impl<'a, 'text> Source<'a, 'text> {
    pub fn new(ast: &'a Ast<'text>, diagram: &'static str) -> Self {
        let rules = styles::rules(ast);
        let legacy_arrow_stroke = styles::legacy_arrow_stroke(&rules);
        let mut data = UmlPresentation::default();
        (data.canvas, data.canvas_decoration) = styles::canvas(&rules, diagram);
        if diagram == "classdiagram" {
            data.class_member_icon_size = Some(
                rules
                    .iter()
                    .rev()
                    .filter(|rule| {
                        matches!(rule.selectors.as_slice(), [marker, scope]
                            if marker == "skinparam" && (
                                scope.is_empty() && rule.name.eq_ignore_ascii_case("classAttributeIconSize")
                                || scope.eq_ignore_ascii_case("classAttribute") && rule.name.eq_ignore_ascii_case("iconSize")
                            ))
                    })
                    .find_map(|rule| rule.value.parse::<u16>().ok())
                    .map_or(10.0, f64::from),
            );
        }
        let mut engine = None;
        for node in ast.nodes() {
            match &node.kind {
                NodeKind::Shared(Command::Orientation { sideways }) => {
                    data.sideways = Some(*sideways);
                    data.orientation_origin = ast.expanded.origin(&node.span).cloned();
                }
                NodeKind::LayoutRequest(name) => {
                    engine = Some(EngineRequest {
                        name: name.clone(),
                        origin: ast.expanded.origin(&node.span).unwrap().clone(),
                    });
                }
                _ => {}
            }
        }
        Self {
            ast,
            diagram,
            rules,
            legacy_arrow_stroke,
            data,
            engine,
        }
    }

    pub fn data_mut(&mut self) -> &mut UmlPresentation {
        &mut self.data
    }

    pub fn annotations(
        &mut self,
        resolve: impl Fn(&crate::ast::Node, &str) -> Option<diagrs_core::UmlNodeKey>,
        diagnostics: &mut Vec<diagrs_core::Diagnostic>,
    ) {
        self.annotations_with_labels(|_, node, name| resolve(node, name), diagnostics);
    }

    pub fn annotations_with_labels(
        &mut self,
        resolve: impl Fn(&UmlPresentation, &crate::ast::Node, &str) -> Option<diagrs_core::UmlNodeKey>,
        diagnostics: &mut Vec<diagrs_core::Diagnostic>,
    ) {
        let mut document = std::mem::take(&mut self.data.document);
        crate::shared::collect(
            self.ast,
            &mut document,
            |node, name| resolve(&self.data, node, name),
            diagnostics,
            &self.rules,
            self.diagram,
        );
        self.data.document = document;
    }

    pub fn sideways(&self) -> bool {
        self.data.sideways.unwrap_or(false)
    }

    pub fn label(&mut self, span: &ExpansionSpan, raw: &str, key: &str, from_end: bool) {
        let rich = creole::label(self.ast.expanded, span, raw, from_end, false);
        self.store_label(span, raw, key, rich);
    }

    pub fn relation_label(&mut self, span: &ExpansionSpan, raw: &str) {
        let rich = creole::relation_label(self.ast.expanded, span, raw);
        self.store_label(span, raw, raw, rich);
    }

    pub fn class_member_label(
        &mut self,
        span: &ExpansionSpan,
        member: usize,
        raw: &str,
        body: &str,
        marker: Option<&str>,
        stereotypes: bool,
    ) {
        let marker = marker.filter(|_| self.data.class_member_icon_size == Some(0.0));
        if let Some(document) =
            creole::class_member_label(self.ast.expanded, span, raw, body, marker, stereotypes)
        {
            self.data.insert_member_label(member, document);
        }
    }

    pub fn class_member_stars(&mut self, span: &ExpansionSpan, member: usize, raw: &str) {
        let rich = creole::class_member_stars(self.ast.expanded, span, raw);
        self.data.insert_member_label(member, rich);
    }

    fn store_label(&mut self, span: &ExpansionSpan, raw: &str, key: &str, rich: RichDocument) {
        if creole::styled(&rich, raw) {
            self.data.insert(
                self.ast.expanded.origin(span).unwrap().clone(),
                key.to_owned(),
                rich,
            );
        }
    }

    pub fn effective_style(&self, role: &str) -> diagrs_core::ElementStyle {
        styles::resolve(&self.rules, self.diagram, role, &[])
    }

    pub fn style(&mut self, span: &ExpansionSpan, role: &str) {
        if self.rules.is_empty() {
            return;
        }
        let style = self.effective_style(role);
        self.data
            .styles
            .insert(self.ast.expanded.origin(span).unwrap().clone(), style);
    }

    pub fn declaration(
        &mut self,
        span: &ExpansionSpan,
        role: &str,
        stereotypes: &[String],
        color: Option<&str>,
        aliased: bool,
        compound: bool,
    ) -> Result<(), diagrs_core::Diagnostic> {
        let origin = self.ast.expanded.origin(span).unwrap();
        self.declaration_at(origin, role, stereotypes, color, aliased, compound)
    }

    pub fn declaration_at(
        &mut self,
        origin: &diagrs_core::Origin,
        role: &str,
        stereotypes: &[String],
        color: Option<&str>,
        aliased: bool,
        compound: bool,
    ) -> Result<(), diagrs_core::Diagnostic> {
        let mut style = if self.diagram == "componentdiagram" {
            styles::description_style(&self.rules, role, stereotypes, aliased, compound).0
        } else {
            let title = if self.diagram == "statediagram" {
                Some("state title")
            } else if role == "package" {
                Some("package title")
            } else {
                None
            };
            let mut style = styles::resolve(&self.rules, self.diagram, role, stereotypes);
            if let Some(title) = title {
                let title = styles::resolve(&self.rules, self.diagram, title, stereotypes);
                styles::copy_label_style(&mut style, &title);
                if role == "package" {
                    style.horizontal_alignment = title.horizontal_alignment;
                }
            }
            style
        };
        if let Some(color) = color {
            styles::inline_colors(&mut style, color, origin)?;
        }
        if !stereotypes.is_empty() {
            self.data
                .stereotypes
                .insert(origin.clone(), stereotypes.to_vec());
        }
        if role == "class" && !self.rules.is_empty() {
            let mut header =
                styles::resolve(&self.rules, self.diagram, "class header", stereotypes);
            if let Some(color) = color {
                styles::inline_colors(&mut header, color, origin)?;
            }
            self.data.class_headers.insert(origin.clone(), header);
        }
        if !self.rules.is_empty() || color.is_some() {
            self.data.styles.insert(origin.clone(), style);
        }
        Ok(())
    }

    pub fn timing_connector(
        &mut self,
        span: &ExpansionSpan,
        color: Option<diagrs_core::StrokeColor>,
    ) {
        self.style(span, "arrow");
        if let Some(color) = color {
            let origin = self.ast.expanded.origin(span).unwrap();
            let style = self.data.styles.entry(origin.clone()).or_default();
            style.stroke = Some(diagrs_core::Styled {
                value: color.rgb,
                origin: origin.clone(),
            });
            style.transparent_stroke = None;
            style.stroke_opacity = color.opacity.map(|value| diagrs_core::Styled {
                value,
                origin: origin.clone(),
            });
        }
    }

    pub fn connector(
        &mut self,
        span: &ExpansionSpan,
        connector: &styles::connector::ConnectorStyle,
    ) {
        let origin = self.ast.expanded.origin(span).unwrap();
        self.connector_at(origin, connector);
    }

    pub fn connector_at(
        &mut self,
        origin: &diagrs_core::Origin,
        connector: &styles::connector::ConnectorStyle,
    ) {
        let mut style = styles::resolve(&self.rules, self.diagram, "arrow", &[]);
        // An inherited background is the canvas, not an opaque edge label.
        style.fill = styles::edge_background(&self.rules, self.diagram);
        connector.apply_structural(&mut style, &self.legacy_arrow_stroke, origin);
        self.data.connector_styles.insert(origin.clone(), style);
    }

    pub fn has_inline_fill(&self, origin: &diagrs_core::Origin) -> bool {
        self.data.styles.get(origin).is_some_and(|style| {
            style
                .fill
                .as_ref()
                .is_some_and(|fill| &fill.origin == origin)
                || style
                    .transparent_fill
                    .as_ref()
                    .is_some_and(|fill| &fill.origin == origin)
        })
    }

    pub fn attach(self, block: Block) -> Block {
        self.attach_as(block, |data| data)
    }

    pub fn attach_as<P: std::any::Any + Send + Sync>(
        self,
        block: Block,
        convert: impl FnOnce(UmlPresentation) -> P,
    ) -> Block {
        block
            .with_presentation(convert(self.data))
            .with_engine_request(self.engine)
    }
}

pub(super) fn handles(kind: &NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::LayoutRequest(_)
            | NodeKind::StyleStart
            | NodeKind::StyleEnd
            | NodeKind::StyleSelectorStart(_)
            | NodeKind::StyleSelectorEnd
            | NodeKind::StyleProperty { .. }
            | NodeKind::Shared(
                Command::SkinParam { .. }
                    | Command::SkinStart(_)
                    | Command::SkinEnd
                    | Command::Orientation { .. }
            )
    )
}
