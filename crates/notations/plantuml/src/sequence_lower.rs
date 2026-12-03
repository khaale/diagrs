use std::collections::{BTreeMap, HashMap, HashSet};

use diagrs_core::rich_text::{Inline, Located, RichBlock, RichDocument};
use diagrs_core::{
    AnnotationKind, Block, Diagnostic, DiagnosticKind, EngineRequest, Origin, Styled, VisualGroup,
};
use diagrs_sequence::{
    Activation, ActivationChange, ActivationId, ActivationKind, ArrowMark, Branch, BranchId, Delay,
    Endpoint, Event, EventId, EventKind, Fragment, FragmentKind, LineStyle, Message,
    MessageLabelDirection, Model, NotePosition, ParallelGroup, ParallelId, Participant,
    ParticipantBox, ParticipantBoxId, ParticipantId, ParticipantKind, Presentation, Sequence,
    SequenceDensity,
};

use crate::ast::{
    sequence as syntax, sequence_numbering::Numbering, shared::Command, Ast, NodeKind,
};

pub(crate) fn lower(ast: &Ast) -> Block {
    let teoz = ast.nodes().iter().rev().find_map(|node| match node.kind {
        NodeKind::Sequence(syntax::Command::Teoz(enabled)) => Some(enabled),
        _ => None,
    });
    let mut lowerer = Lowerer {
        teoz: teoz.unwrap_or(false),
        presentation: Presentation {
            show_footboxes: true,
            nested_boxes: teoz.unwrap_or(false),
            density: SequenceDensity::Compact,
            message_span_labels: true,
            foreground_fragments: true,
            participant_line_alignment: diagrs_core::rich_text::TextAlign::Center,
            delay_line_alignment: diagrs_core::rich_text::TextAlign::Center,
            ..Presentation::default()
        },
        diagnostics: ast.expanded.diagnostics.clone(),
        ..Lowerer::default()
    };
    let mut annotation_index = 0;
    for (order, node) in ast.nodes().iter().enumerate() {
        let origin = ast.expanded.origin(&node.span).unwrap();
        match &node.kind {
            NodeKind::Sequence(command) => {
                let event = EventId(lowerer.model.events.len());
                let participant = ParticipantId(lowerer.model.participants.len());
                let branch = BranchId(lowerer.model.branches.len());
                lowerer.command(command, origin);
                let label = |text, from_end, blocks| {
                    crate::creole::label(ast.expanded, &node.span, text, from_end, blocks)
                };
                match command {
                    syntax::Command::Participant(declaration)
                    | syntax::Command::CreateParticipant(declaration)
                        if lowerer.model.participants.len() > participant.0 =>
                    {
                        let rich = label(&declaration.name, false, true);
                        if crate::creole::styled(&rich, &declaration.name) {
                            lowerer
                                .presentation
                                .rich_participants
                                .insert(participant, rich);
                        }
                    }
                    syntax::Command::Message(_) | syntax::Command::Return { .. }
                        if lowerer.model.events.len() > event.0 =>
                    {
                        let EventKind::Message(message) = &lowerer.model.events[event.0].kind
                        else {
                            unreachable!("sequence messages lower to message events");
                        };
                        let text = message.label.as_deref().unwrap_or_default();
                        let mut rich = if text.is_empty() {
                            RichDocument::default()
                        } else {
                            label(text, true, false)
                        };
                        let number = lowerer.numbering.next();
                        let substitute = matches!(command, syntax::Command::Message(_))
                            && message.source.participant().is_some()
                            && message.target.participant().is_some()
                            && text.contains("%autonumber%");
                        if substitute {
                            let generated = crate::creole::generated_label(
                                ast.expanded,
                                lowerer.numbering.last().to_owned(),
                            );
                            let replacement =
                                match generated.blocks.first().map(|block| &block.value) {
                                    Some(RichBlock::Paragraph(inlines)) => inlines.as_slice(),
                                    _ => &[],
                                };
                            for block in &mut rich.blocks {
                                if let RichBlock::Paragraph(content) = &mut block.value {
                                    substitute_number(content, replacement);
                                }
                            }
                        }
                        if let Some(number) = number {
                            prepend_message_number(
                                &mut rich,
                                crate::creole::generated_label(ast.expanded, number),
                            );
                        }
                        if substitute
                            || !text.is_empty() && crate::creole::styled(&rich, text)
                            || !rich.blocks.is_empty() && text.is_empty()
                        {
                            lowerer.presentation.rich_events.insert(event, rich);
                        }
                    }
                    syntax::Command::Divider { label, label_span } if !label.is_empty() => {
                        let mut source = crate::creole::LabelSource::new(ast.expanded);
                        source.append(label, label_span, false);
                        lowerer
                            .presentation
                            .rich_events
                            .insert(event, source.parse(true));
                    }
                    syntax::Command::Delay { label, label_span } => {
                        let label = label.as_ref().zip(label_span.as_ref()).map(|(text, span)| {
                            crate::creole::label(ast.expanded, span, text, false, false)
                        });
                        let position = lowerer.presentation_position(order);
                        lowerer.presentation.delays.push(Delay {
                            position,
                            label,
                            origin: origin.clone(),
                        });
                    }
                    _ => {}
                }
                if let Some(text) = lowerer
                    .model
                    .branches
                    .get(branch.0)
                    .and_then(|branch| branch.label.as_ref())
                {
                    let rich = label(text, true, false);
                    if crate::creole::styled(&rich, text) {
                        lowerer.presentation.rich_branches.insert(branch, rich);
                    }
                }
                lowerer.participant_boxes.resize(
                    lowerer.model.participants.len(),
                    lowerer.box_stack.last().copied(),
                );
            }
            NodeKind::Shared(Command::Annotation {
                kind,
                targets,
                placement,
                ..
            }) => {
                // Participant references follow the same implicit declaration
                // rule as authored message endpoints.
                if *kind == AnnotationKind::Note
                    && (matches!(placement.as_str(), "left" | "right") && targets.len() == 1
                        || placement == "over" && (1..=2).contains(&targets.len()))
                {
                    for target in targets {
                        lowerer.participant(target, origin);
                    }
                    lowerer.participant_boxes.resize(
                        lowerer.model.participants.len(),
                        lowerer.box_stack.last().copied(),
                    );
                }
                let attached = (*kind == AnnotationKind::Note
                    && targets.is_empty()
                    && matches!(placement.as_str(), "left" | "right"))
                .then_some(lowerer.note_host)
                .flatten();
                match attached {
                    Some(NoteHost::Message(message)) => {
                        lowerer
                            .presentation
                            .message_notes
                            .insert(annotation_index, message);
                    }
                    Some(NoteHost::Fragment(fragment)) => {
                        lowerer
                            .presentation
                            .fragment_notes
                            .insert(annotation_index, fragment);
                    }
                    None => {}
                }
                if *kind == AnnotationKind::Note
                    && (attached.is_some()
                        || placement == "across"
                        || !targets.is_empty()
                            && matches!(placement.as_str(), "left" | "right" | "over"))
                {
                    let position = lowerer.presentation_position(order);
                    lowerer
                        .presentation
                        .note_positions
                        .insert(annotation_index, position);
                    lowerer.note_since_message = true;
                }
                annotation_index += 1;
            }
            NodeKind::Shared(Command::GroupStart {
                label,
                sequence: true,
                color,
            }) => {
                let id = ParticipantBoxId(lowerer.model.participant_boxes.len());
                if let Some(fill) = color
                    .as_deref()
                    .and_then(|color| lowerer.fill(color, origin))
                {
                    lowerer.presentation.box_fills.insert(id.0, fill);
                }
                lowerer.model.participant_boxes.push(ParticipantBox {
                    label: crate::shared::display_text(label),
                    parent: lowerer.box_stack.last().copied(),
                    members: Vec::new(),
                    origin: origin.clone(),
                    end: None,
                });
                lowerer.box_stack.push(id);
            }
            NodeKind::Shared(Command::GroupEnd) => {
                if let Some(id) = lowerer.box_stack.pop() {
                    lowerer.model.participant_boxes[id.0].end = Some(origin.clone());
                } else {
                    lowerer.problem(DiagnosticKind::Syntax, "Missing starting box", origin);
                }
            }
            NodeKind::Shared(Command::GroupStart { .. } | Command::Orientation { .. }) => {
                lowerer.problem(
                    DiagnosticKind::Unsupported,
                    "Unsupported sequence group or orientation",
                    origin,
                );
            }
            NodeKind::Recovery { diagnostic } => lowerer.diagnostics.push(diagnostic.clone()),
            NodeKind::LayoutRequest(name) => {
                lowerer.engine = Some(EngineRequest {
                    name: name.clone(),
                    origin: origin.clone(),
                });
            }
            _ => {}
        }
    }
    for (event, _) in &lowerer.fragments {
        lowerer.diagnostics.push(Diagnostic::located(
            DiagnosticKind::Syntax,
            "Missing end for sequence fragment",
            lowerer.model.events[event.0].origin.location().clone(),
        ));
    }
    lowerer.finish_participants();
    if lowerer.model.participants.is_empty() {
        let origin = lowerer
            .model
            .participant_boxes
            .first()
            .map(|group| &group.origin)
            .or_else(|| {
                lowerer.model.events.iter().find_map(|event| {
                    matches!(event.kind, EventKind::Divider { .. }).then_some(&event.origin)
                })
            });
        if let Some(origin) = origin {
            lowerer.diagnostics.push(Diagnostic::located(
                DiagnosticKind::Syntax,
                "Sequence boxes and dividers require a participant in the diagram",
                origin.location().clone(),
            ));
        }
    }
    if let Some(participant) = lowerer.pending_creation {
        let origin = lowerer
            .model
            .events
            .iter()
            .rev()
            .find_map(|event| match event.kind {
                EventKind::Activation(change)
                    if change.participant == participant
                        && change.kind == ActivationKind::Create =>
                {
                    Some(event.origin.clone())
                }
                _ => None,
            });
        if let Some(origin) = origin {
            lowerer.problem(
                DiagnosticKind::Resolution,
                "A pending creation requires a message to the created participant",
                &origin,
            );
        }
    }
    let presentation = &mut lowerer.presentation;
    presentation.styles = crate::styles::rules(ast);
    let style = |kind, roles: &[String]| {
        crate::styles::resolve(&presentation.styles, "sequencediagram", kind, roles)
    };
    let arrow_rules: Vec<_> = presentation
        .styles
        .iter()
        .filter(|rule| {
            if let [marker, scope] = rule.selectors.as_slice() {
                if marker == "skinparam" {
                    return matches!(
                        scope.to_ascii_lowercase().as_str(),
                        "arrow" | "sequencearrow"
                    ) || (scope.is_empty()
                        && matches!(
                            rule.name.to_ascii_lowercase().as_str(),
                            "arrowbackgroundcolor" | "sequencearrowbackgroundcolor"
                        ));
                }
            }
            rule.selectors
                .iter()
                .flat_map(|path| path.split_whitespace())
                .any(|selector| selector.eq_ignore_ascii_case("arrow"))
        })
        .cloned()
        .collect();
    presentation.message_background =
        crate::styles::resolve(&arrow_rules, "sequencediagram", "arrow", &[]).fill;
    presentation.message_style = style("arrow", &[]);
    presentation.message_alignment =
        crate::styles::sequence_message_alignment(&presentation.styles);
    presentation.message_pattern = Some(diagrs_core::DashPattern::SEQUENCE);
    (
        presentation.document.canvas,
        presentation.document.canvas_decoration,
    ) = crate::styles::canvas(&presentation.styles, "sequencediagram");
    presentation.box_style = style("box", &[]);
    presentation.lifeline_style = style("lifeline", &[]);
    presentation.lifeline_delay_style = style("lifeline delay", &[]);
    presentation.activation_style = style("activationbox", &[]);
    presentation.fragment_style = style("group", &[]);
    presentation.fragment_header_style = style("groupheader", &[]);
    for (id, participant) in lowerer.model.participants() {
        if let Some(label) = crate::shared::label_override(&participant.name) {
            presentation.participant_labels.insert(id, label);
        }
        let kind = match participant.kind {
            ParticipantKind::Participant => "participant",
            ParticipantKind::Actor => "actor",
            ParticipantKind::Boundary => "boundary",
            ParticipantKind::Control => "control",
            ParticipantKind::Entity => "entity",
            ParticipantKind::Database => "database",
            ParticipantKind::Collections => "collections",
            ParticipantKind::Queue => "queue",
        };
        let roles = presentation
            .stereotypes
            .get(&id)
            .map_or(&[][..], Vec::as_slice);
        let mut effective = style(kind, roles);
        if let Some((token, origin)) = lowerer.inline.remove(&id) {
            if let Err(diagnostic) = crate::styles::inline_colors(&mut effective, &token, &origin) {
                lowerer.diagnostics.push(diagnostic);
            }
        }
        if effective.fill.is_some()
            || effective.transparent_fill.is_some()
            || effective.hyperlink_paint().is_some()
            || effective.font_emphasis.is_some()
            || effective.wrap_width.is_some()
            || effective.minimum_width.is_some()
            || effective.stroke_width.is_some()
            || effective.dash.is_some()
            || effective.corner_radius.is_some()
            || effective.diagonal_corner.is_some()
            || effective.shadow.is_some()
            || effective.show_stereotype.is_some()
            || effective.line_alignment().is_some()
            || effective.stroke.is_some()
            || effective.has_transparent_stroke()
            || effective.text.is_some()
            || effective.font_size.is_some()
            || effective.font_name.is_some()
        {
            presentation.participants.insert(id, effective);
        }
    }
    for (index, event) in lowerer.model.events.iter().enumerate() {
        if let EventKind::Message(message) = &event.kind {
            if let Some(label) = message
                .label
                .as_deref()
                .and_then(crate::shared::label_override)
            {
                presentation.event_labels.insert(EventId(index), label);
            }
        }
    }
    for (index, branch) in lowerer.model.branches.iter().enumerate() {
        if let Some(label) = branch
            .label
            .as_deref()
            .and_then(crate::shared::label_override)
        {
            presentation.branch_labels.insert(BranchId(index), label);
        }
    }
    let mut hide_unlinked = false;
    for node in ast.nodes() {
        if let NodeKind::Shared(Command::Visibility {
            show,
            selector,
            entity_only,
        }) = &node.kind
        {
            use crate::visibility::{self, Selector};
            let origin = ast.expanded.origin(&node.span).unwrap();
            if *entity_only {
                lowerer.problem(
                    DiagnosticKind::Unsupported,
                    "Unsupported sequence visibility selector",
                    origin,
                );
                continue;
            }
            match Selector::parse(selector, false) {
                Selector::Name(name) if name.eq_ignore_ascii_case("footbox") => {
                    lowerer.presentation.show_footboxes = *show;
                }
                Selector::Unlinked => hide_unlinked = !show,
                Selector::Name(name) if name.eq_ignore_ascii_case("unlinked") => {
                    hide_unlinked = !show
                }
                Selector::Portion { target, portion }
                    if target.is_empty()
                        || visibility::role(target).is_some()
                        || visibility::portion_name(target).is_some() =>
                {
                    if visibility::stereotype_portion(portion) {
                        lowerer.presentation.hide_stereotypes = !show;
                    }
                }
                _ => lowerer.problem(
                    DiagnosticKind::Unsupported,
                    "Unsupported sequence visibility selector",
                    origin,
                ),
            }
        }
    }
    crate::shared::collect(
        ast,
        &mut lowerer.presentation.document,
        |_, name| lowerer.names.get(name).copied(),
        &mut lowerer.diagnostics,
        &lowerer.presentation.styles,
        "sequencediagram",
    );
    if hide_unlinked {
        let mut linked: HashSet<_> = lowerer
            .presentation
            .document
            .annotations
            .iter()
            .filter(|note| note.kind == AnnotationKind::Note)
            .flat_map(|note| note.targets.iter().copied())
            .collect();
        for event in &lowerer.model.events {
            match &event.kind {
                EventKind::Message(message) => {
                    linked.extend(
                        [message.source, message.target]
                            .into_iter()
                            .filter_map(Endpoint::participant),
                    );
                    linked.extend(message.changes.iter().map(|change| change.participant));
                }
                EventKind::Activation(change) => {
                    linked.insert(change.participant);
                }
                _ => {}
            }
        }
        lowerer.presentation.hidden.extend(
            (0..lowerer.model.participants.len())
                .map(ParticipantId)
                .filter(|id| !linked.contains(id)),
        );
    }
    for note in &mut lowerer.presentation.document.annotations {
        if note.kind != AnnotationKind::Note {
            continue;
        }
        // Ordinary Sequence notes are placed by their attachment without a leader.
        note.without_leader = note.note_alias.is_none();
        if note.placement == "across" {
            note.targets = if lowerer.model.participant_order.is_empty() {
                (0..lowerer.model.participants.len())
                    .map(ParticipantId)
                    .collect()
            } else {
                lowerer.model.participant_order.clone()
            };
        }
    }
    Block::new::<Sequence>(ast.expanded.source().clone(), lowerer.model)
        .with_presentation(lowerer.presentation)
        .with_diagnostics(lowerer.diagnostics)
        .with_engine_request(lowerer.engine)
}

fn substitute_number(content: &mut Vec<Located<Inline>>, number: &[Located<Inline>]) {
    const VARIABLE: &str = "%autonumber%";
    let mut expanded = Vec::new();
    for mut inline in std::mem::take(content) {
        match &mut inline.value {
            Inline::Text(text) if text.contains(VARIABLE) => {
                for (index, part) in text.split(VARIABLE).enumerate() {
                    if index > 0 {
                        expanded.extend_from_slice(number);
                    }
                    if !part.is_empty() {
                        expanded.push(Located {
                            value: Inline::Text(part.to_owned()),
                            origins: inline.origins.clone(),
                        });
                    }
                }
            }
            Inline::Styled { content, .. } | Inline::Link { content, .. } => {
                substitute_number(content, number);
                expanded.push(inline);
            }
            _ => expanded.push(inline),
        }
    }
    *content = expanded;
}

fn prepend_message_number(document: &mut RichDocument, mut number: RichDocument) {
    if let Some(Located {
        value: RichBlock::Paragraph(content),
        ..
    }) = document.blocks.first_mut()
    {
        if let Some(Located {
            value: RichBlock::Paragraph(prefix),
            ..
        }) = number.blocks.first_mut()
        {
            prefix.push(Located::generated(Inline::Text(" ".into())));
            content.splice(..0, std::mem::take(prefix));
            return;
        }
    }
    document.blocks.splice(..0, number.blocks);
}

type ActivationColors = [Option<Styled<diagrs_core::StrokeColor>>; 2];

#[derive(Clone, Copy)]
enum NoteHost {
    Message(EventId),
    Fragment(EventId),
}

#[derive(Default)]
struct Lowerer {
    model: Model,
    presentation: Presentation,
    inline: HashMap<ParticipantId, (String, Origin)>,
    names: HashMap<String, ParticipantId>,
    box_stack: Vec<ParticipantBoxId>,
    participant_boxes: Vec<Option<ParticipantBoxId>>,
    // The last occurrence of each repeated declaration determines its display order.
    redeclared_at: HashMap<ParticipantId, (usize, usize)>,
    redeclare_count: usize,
    // The fragment and its current branch, from outermost to innermost.
    fragments: Vec<(EventId, BranchId)>,
    active: HashMap<ParticipantId, Vec<ActivationId>>,
    last_message: Option<EventId>,
    note_host: Option<NoteHost>,
    note_since_message: bool,
    return_message: Option<EventId>,
    return_activations: BTreeMap<ActivationId, EventId>,
    activating_messages: Vec<EventId>,
    numbering: Numbering,
    autoactivate: bool,
    pending_creation: Option<ParticipantId>,
    delayed: bool,
    lifetime_anchor: Option<LifetimeAnchor>,
    deactivated_on_anchor: HashSet<ParticipantId>,
    diagnostics: Vec<Diagnostic>,
    engine: Option<EngineRequest>,
    teoz: bool,
}

enum LifetimeAnchor {
    Message {
        event: EventId,
        endpoints: [Endpoint; 2],
    },
    Boundary,
}

impl Lowerer {
    fn command(&mut self, command: &syntax::Command, origin: &Origin) {
        use syntax::Command;
        match command {
            Command::Participant(declaration) => self.declare(declaration, origin),
            Command::CreateParticipant(declaration) => {
                let key = declaration.alias.as_ref().unwrap_or(&declaration.name);
                let already_declared = self.names.contains_key(key);
                self.declare(declaration, origin);
                if !already_declared {
                    let participant = self.names[key];
                    self.standalone_activation(
                        participant,
                        ActivationKind::Create,
                        [None; 2],
                        origin,
                    );
                }
            }
            Command::Message(message) => self.message(message, origin),
            Command::Return {
                label,
                color,
                parallel,
            } => {
                self.return_message(label.as_deref(), color.as_deref(), *parallel, origin);
            }
            Command::Divider { label, .. } => {
                self.event(
                    EventKind::Divider {
                        label: label.clone(),
                    },
                    origin,
                );
                self.lifetime_anchor = Some(LifetimeAnchor::Boundary);
                self.deactivated_on_anchor.clear();
            }
            Command::Delay { .. } => {
                self.last_message = None;
                self.delayed = true;
            }
            Command::Activation {
                participant,
                kind,
                colors,
            } => {
                let participant = self.participant(participant, origin);
                let colors = colors.each_ref().map(|color| color.as_deref());
                self.standalone_activation(participant, *kind, colors, origin);
            }
            Command::DeactivateCurrent => {
                let participant = self.activating_messages.last().copied().and_then(|event| {
                    let message = self.message_event(event);
                    message
                        .target
                        .participant()
                        .or(message.source.participant())
                });
                if let Some(participant) = participant {
                    self.standalone_activation(participant, ActivationKind::End, [None; 2], origin);
                } else {
                    self.problem(DiagnosticKind::Resolution, "Nothing to deactivate", origin);
                }
            }
            Command::Autoactivate(enabled) => self.autoactivate = *enabled,
            Command::Alt(label) => {
                self.start_fragment(
                    FragmentKind::Alternative,
                    label.as_deref(),
                    None,
                    false,
                    origin,
                );
            }
            Command::Opt(label) => {
                self.start_fragment(
                    FragmentKind::Optional,
                    label.as_deref(),
                    None,
                    false,
                    origin,
                );
            }
            Command::Fragment {
                kind,
                title,
                branch,
                tab_color,
                parallel,
            } => {
                let id = self.start_fragment(
                    *kind,
                    branch.label.as_deref(),
                    branch.color.as_deref(),
                    *parallel && self.teoz,
                    origin,
                );
                if let Some(title) = title {
                    self.presentation.fragment_titles.insert(id, title.clone());
                }
                if let Some(fill) = tab_color
                    .as_deref()
                    .and_then(|color| self.fill(color, origin))
                {
                    self.presentation.fragment_tab_fills.insert(id, fill);
                }
            }
            Command::Else(label) => self.next_branch(label.as_deref(), None, origin),
            Command::Branch { header, .. } => {
                self.next_branch(header.label.as_deref(), header.color.as_deref(), origin)
            }
            Command::End => {
                if let Some((event, _)) = self.fragments.pop() {
                    self.fragment(event).end = Some(origin.clone());
                    self.note_host = Some(NoteHost::Fragment(event));
                    self.lifetime_anchor = Some(LifetimeAnchor::Boundary);
                    self.deactivated_on_anchor.clear();
                    self.last_message = None;
                    self.return_message = None;
                } else {
                    self.problem(DiagnosticKind::Syntax, "Unexpected end in sequence", origin);
                }
            }
            Command::Autonumber(command) => {
                if !self.numbering.apply(command) {
                    self.problem(
                        DiagnosticKind::Syntax,
                        "Autonumber requires an initialized counter and a valid component",
                        origin,
                    );
                }
            }
            Command::Teoz(_) => {}
        }
    }

    fn standalone_activation(
        &mut self,
        participant: ParticipantId,
        kind: ActivationKind,
        colors: [Option<&str>; 2],
        origin: &Origin,
    ) {
        if self.delayed {
            self.problem(
                DiagnosticKind::Syntax,
                "Cannot change activations just after a delay",
                origin,
            );
            return;
        }
        let on_message = matches!(
            self.lifetime_anchor,
            Some(LifetimeAnchor::Message { endpoints, .. }) if endpoints.contains(&Endpoint::Participant(participant))
        );
        match kind {
            ActivationKind::Create => self.pending_creation = Some(participant),
            ActivationKind::End | ActivationKind::Destroy
                if self.lifetime_anchor.is_none()
                    && self.active.get(&participant).is_none_or(Vec::is_empty) =>
            {
                self.problem(
                    DiagnosticKind::Syntax,
                    "Cannot deactivate before an activation or message",
                    origin,
                );
                return;
            }
            ActivationKind::End if on_message => {
                self.deactivated_on_anchor.insert(participant);
            }
            ActivationKind::Start
                if on_message && self.deactivated_on_anchor.contains(&participant) =>
            {
                self.problem(
                    DiagnosticKind::Syntax,
                    "Cannot reactivate a participant deactivated on the same message",
                    origin,
                );
                return;
            }
            _ => {}
        }
        let change = ActivationChange { participant, kind };
        let event = self.event(EventKind::Activation(change), origin);
        let colors = self.activation_colors(colors, origin);
        self.apply_activation(change, event, colors);
    }

    fn activation_colors(
        &mut self,
        colors: [Option<&str>; 2],
        origin: &Origin,
    ) -> ActivationColors {
        colors.map(|color| {
            let color = color?;
            if let Some(value) = crate::styles::stroke_color(color) {
                Some(Styled {
                    value,
                    origin: origin.clone(),
                })
            } else {
                self.problem(
                    DiagnosticKind::Unsupported,
                    &format!("Unsupported inline fill color '{color}'"),
                    origin,
                );
                None
            }
        })
    }

    fn problem(&mut self, kind: DiagnosticKind, message: &str, origin: &Origin) {
        self.diagnostics.push(Diagnostic::located(
            kind,
            message,
            origin.location().clone(),
        ));
    }

    fn declare(&mut self, declaration: &syntax::Declaration, origin: &Origin) {
        let key = declaration.alias.as_ref().unwrap_or(&declaration.name);
        if let Some(&id) = self.names.get(key) {
            self.redeclared_at.insert(
                id,
                (self.model.participants.len() - 1, self.redeclare_count),
            );
            self.redeclare_count += 1;
            self.participant_boxes[id.0] = self.box_stack.last().copied();
            return;
        }
        let id = ParticipantId(self.model.participants.len());
        self.names.insert(key.clone(), id);
        if !declaration.stereotypes.is_empty() {
            self.presentation
                .stereotypes
                .insert(id, declaration.stereotypes.clone());
        }
        if let Some(color) = &declaration.color {
            self.inline.insert(id, (color.clone(), origin.clone()));
        }
        self.model.participants.push(Participant {
            name: declaration.name.clone(),
            alias: declaration.alias.clone(),
            kind: declaration.kind,
            implicit: false,
            origin: origin.clone(),
        });
    }

    fn finish_participants(&mut self) {
        for &id in &self.box_stack {
            self.diagnostics.push(Diagnostic::located(
                DiagnosticKind::Syntax,
                "Missing end box",
                self.model.participant_boxes[id.0].origin.location().clone(),
            ));
        }
        let mut order: Vec<_> = (0..self.model.participants.len())
            .map(ParticipantId)
            .collect();
        if !self.redeclared_at.is_empty() {
            order.sort_by_key(|id| {
                self.redeclared_at
                    .get(id)
                    .map_or((id.0, false, 0), |&position| (position.0, true, position.1))
            });
            if order.iter().enumerate().any(|(index, id)| index != id.0) {
                self.model.participant_order = order.clone();
            }
        }
        for id in order {
            if let Some(group) = self.participant_boxes[id.0] {
                self.model.participant_boxes[group.0].members.push(id);
            }
        }
        self.presentation
            .document
            .groups
            .extend(
                self.model
                    .participant_boxes
                    .iter()
                    .map(|group| VisualGroup {
                        label: group.label.clone(),
                        members: group.members.clone(),
                        origin: group.origin.clone(),
                    }),
            );
    }

    fn participant(&mut self, name: &str, origin: &Origin) -> ParticipantId {
        *self.names.entry(name.to_owned()).or_insert_with(|| {
            let id = ParticipantId(self.model.participants.len());
            self.model.participants.push(Participant {
                name: name.to_owned(),
                alias: None,
                kind: ParticipantKind::Participant,
                implicit: true,
                origin: origin.clone(),
            });
            id
        })
    }

    fn endpoint(&mut self, endpoint: &syntax::Endpoint, origin: &Origin) -> Endpoint {
        match endpoint {
            syntax::Endpoint::Named(name) => Endpoint::Participant(self.participant(name, origin)),
            syntax::Endpoint::Aliased { name, alias } => {
                let id = *self.names.entry(alias.clone()).or_insert_with(|| {
                    let id = ParticipantId(self.model.participants.len());
                    self.model.participants.push(Participant {
                        name: name.clone(),
                        alias: Some(alias.clone()),
                        kind: ParticipantKind::Participant,
                        implicit: true,
                        origin: origin.clone(),
                    });
                    id
                });
                Endpoint::Participant(id)
            }
            syntax::Endpoint::External(side) => Endpoint::External(*side),
        }
    }

    fn message(&mut self, message: &syntax::Message, origin: &Origin) {
        let id = EventId(self.model.events.len());
        let mut style = diagrs_core::ElementStyle::default();
        message.style.apply(&mut style, origin);
        if style.dash.is_some() || style.hidden.is_some() {
            self.presentation.message_overrides.insert(id, style);
        }
        if let Some(color) = &message.color {
            let Some(stroke) = self.message_stroke(color, origin) else {
                return;
            };
            self.store_message_stroke(EventId(self.model.events.len()), stroke);
        }
        let left = self.endpoint(&message.left, origin);
        let right = self.endpoint(&message.right, origin);
        let (source, target) = if message.points_left {
            (right, left)
        } else {
            (left, right)
        };
        let external = source.participant().is_none() || target.participant().is_none();
        let details = message.arrow_details;
        let label_direction = MessageLabelDirection {
            reversed_definition: message.points_left && !external,
            heads_at_both_ends: details.bidirectional
                || details.source == ArrowMark::Cross && details.target != Some(ArrowMark::None),
        };
        if label_direction.reversed_definition || label_direction.heads_at_both_ends {
            self.presentation
                .message_label_directions
                .insert(EventId(self.model.events.len()), label_direction);
        }
        let kind_for_autoactivation = || {
            (self.autoactivate && message.arrow_details.target.is_none()).then_some(
                if message.line == LineStyle::Dashed {
                    ActivationKind::End
                } else {
                    ActivationKind::Start
                },
            )
        };
        let automatic = kind_for_autoactivation();
        let changes = if message.changes.is_empty() {
            automatic.as_slice()
        } else {
            &message.changes
        };
        let mut changes: Vec<_> = changes
            .iter()
            .filter_map(|&kind| {
                let participant = if external {
                    source.participant().or(target.participant())
                } else {
                    match kind {
                        ActivationKind::End => source.participant(),
                        _ => target.participant(),
                    }
                };
                participant.map(|participant| ActivationChange { participant, kind })
            })
            .collect();

        if let Some(participant) = self.pending_creation.take() {
            if target == Endpoint::Participant(participant)
                || external && source == Endpoint::Participant(participant)
            {
                if !changes
                    .iter()
                    .any(|change| change.kind == ActivationKind::Create)
                {
                    changes.insert(
                        0,
                        ActivationChange {
                            participant,
                            kind: ActivationKind::Create,
                        },
                    );
                }
            } else {
                self.problem(
                    DiagnosticKind::Resolution,
                    "A pending creation requires a message to the created participant",
                    origin,
                );
            }
        }
        let colors = self.activation_colors([message.life_color.as_deref(), None], origin);
        self.add_message(
            Message {
                source,
                target,
                label: message.label.clone(),
                head: message.head,
                arrow_details: message.arrow_details,
                line: message.line,
                changes,
                parallel: None,
            },
            message.parallel_marker.is_some(),
            colors,
            origin,
        );
    }

    fn return_message(
        &mut self,
        label: Option<&str>,
        color: Option<&str>,
        parallel: bool,
        origin: &Origin,
    ) {
        let activated = self
            .return_activations
            .last_key_value()
            .map(|(_, &call)| call);
        let Some(call) = activated.or(self.return_message) else {
            self.problem(DiagnosticKind::Resolution, "Nowhere to return to", origin);
            return;
        };
        let message = self.message_event(call);
        let (source, target, head) = (message.target, message.source, message.head);
        if activated.is_none() && (source.participant().is_none() || target.participant().is_none())
        {
            self.problem(DiagnosticKind::Resolution, "Nowhere to return to", origin);
            return;
        }
        let color = match color {
            Some(color) => {
                let Some(stroke) = self.message_stroke(color, origin) else {
                    return;
                };
                Some(stroke)
            }
            None => self
                .presentation
                .message_strokes
                .get(&call)
                .map(|color| Styled {
                    value: diagrs_core::StrokeColor {
                        rgb: color.value,
                        opacity: self
                            .presentation
                            .message_stroke_opacity
                            .get(&call)
                            .map(|v| v.value),
                    },
                    origin: color.origin.clone(),
                }),
        };
        let event = EventId(self.model.events.len());
        if let Some(&direction) = self.presentation.message_label_directions.get(&call) {
            self.presentation
                .message_label_directions
                .insert(event, direction);
        }
        if let Some(color) = color {
            self.store_message_stroke(event, color);
        }
        let changes = activated
            .and_then(|_| source.participant())
            .map(|participant| ActivationChange {
                participant,
                kind: ActivationKind::End,
            })
            .into_iter()
            .collect();
        self.add_message(
            Message {
                source,
                target,
                label: label.map(|text| text.replace(r"\n", "\n")),
                head,
                arrow_details: Default::default(),
                line: LineStyle::Dashed,
                changes,
                parallel: None,
            },
            parallel
                && self.teoz
                && self.last_message.is_some()
                && !self.note_since_message
                && source.participant().is_some()
                && target.participant().is_some(),
            [None, None],
            origin,
        );
    }

    fn store_message_stroke(&mut self, event: EventId, color: Styled<diagrs_core::StrokeColor>) {
        self.presentation.message_strokes.insert(
            event,
            Styled {
                value: color.value.rgb,
                origin: color.origin.clone(),
            },
        );
        if let Some(value) = color.value.opacity {
            self.presentation.message_stroke_opacity.insert(
                event,
                Styled {
                    value,
                    origin: color.origin,
                },
            );
        }
    }

    fn message_stroke(
        &mut self,
        color: &str,
        origin: &Origin,
    ) -> Option<Styled<diagrs_core::StrokeColor>> {
        if let Some(value) = crate::styles::stroke_color(color) {
            return Some(Styled {
                value,
                origin: origin.clone(),
            });
        }
        self.problem(
            DiagnosticKind::Unsupported,
            &format!("Unsupported sequence arrow color '{color}'"),
            origin,
        );
        None
    }

    fn add_message(
        &mut self,
        message: Message,
        parallel: bool,
        colors: ActivationColors,
        origin: &Origin,
    ) {
        let endpoints = [message.source, message.target];
        let changes = message.changes.clone();
        let previous_message = self.last_message;
        let id = self.event(EventKind::Message(message), origin);
        if parallel {
            if let (true, Some(previous)) = (self.teoz, previous_message) {
                self.join_parallel(previous, id);
            } else {
                self.problem(
                    DiagnosticKind::Unsupported,
                    "The parallel marker requires Teoz and a previous message in the same branch",
                    origin,
                );
            }
        }
        self.last_message = Some(id);
        self.note_host = Some(NoteHost::Message(id));
        self.note_since_message = false;
        self.return_message = Some(id);
        self.delayed = false;
        self.lifetime_anchor = Some(LifetimeAnchor::Message {
            event: id,
            endpoints,
        });
        self.deactivated_on_anchor.clear();
        for change in changes {
            if change.kind == ActivationKind::End {
                self.deactivated_on_anchor.insert(change.participant);
            }
            self.apply_activation(change, id, colors.clone());
        }
    }

    fn presentation_position(&self, order: usize) -> NotePosition {
        let branch = self.branch();
        NotePosition {
            branch,
            before_event: self.model.branches[branch.0].events.len(),
            order,
        }
    }

    fn branch(&self) -> BranchId {
        self.fragments
            .last()
            .map_or(Model::ROOT, |(_, branch)| *branch)
    }

    fn event(&mut self, kind: EventKind, origin: &Origin) -> EventId {
        let id = EventId(self.model.events.len());
        let branch = self.branch();
        self.model.events.push(Event {
            branch,
            kind,
            origin: origin.clone(),
        });
        self.model.branches[branch.0].events.push(id);
        id
    }

    fn fill(&mut self, color: &str, origin: &Origin) -> Option<Styled<[u8; 3]>> {
        match crate::styles::inline_fill(color, origin) {
            Ok(fill) => Some(fill),
            Err(diagnostic) => {
                self.diagnostics.push(diagnostic);
                None
            }
        }
    }

    fn start_fragment(
        &mut self,
        kind: FragmentKind,
        label: Option<&str>,
        color: Option<&str>,
        parallel: bool,
        origin: &Origin,
    ) -> BranchId {
        let branch = self.new_branch(label, color, origin);
        self.inherit_branch_fill(branch, self.branch());
        let fragment = Fragment {
            branches: vec![branch],
            end: None,
            parallel,
        };
        let kind = match kind {
            FragmentKind::Alternative => EventKind::Alternative(fragment),
            FragmentKind::Optional => EventKind::Optional(fragment),
            FragmentKind::Loop => EventKind::Loop(fragment),
            FragmentKind::Group => EventKind::Group(fragment),
            FragmentKind::Parallel => EventKind::Parallel(fragment),
            FragmentKind::Parallel2 => EventKind::Parallel2(fragment),
            FragmentKind::Break => EventKind::Break(fragment),
            FragmentKind::Critical => EventKind::Critical(fragment),
            FragmentKind::Partition => EventKind::Partition(fragment),
        };
        let event = self.event(kind, origin);
        self.fragments.push((event, branch));
        self.last_message = None;
        branch
    }

    fn next_branch(&mut self, label: Option<&str>, color: Option<&str>, origin: &Origin) {
        if let Some((event, _)) = self.fragments.last().copied() {
            let branch = self.new_branch(label, color, origin);
            let fragment = self.fragment(event);
            let first = fragment.branches[0];
            fragment.branches.push(branch);
            self.inherit_branch_fill(branch, first);
            self.fragments.last_mut().unwrap().1 = branch;
            self.last_message = None;
            self.note_host = None;
            self.return_message = None;
        } else {
            self.problem(
                DiagnosticKind::Syntax,
                "Unexpected branch separator in sequence",
                origin,
            );
        }
    }

    fn inherit_branch_fill(&mut self, branch: BranchId, from: BranchId) {
        let fills = &mut self.presentation.branch_fills;
        if let Some(fill) = fills.get(&from).cloned() {
            fills.entry(branch).or_insert(fill);
        }
    }

    fn new_branch(
        &mut self,
        label: Option<&str>,
        color: Option<&str>,
        origin: &Origin,
    ) -> BranchId {
        let id = BranchId(self.model.branches.len());
        if let Some(fill) = color.and_then(|color| self.fill(color, origin)) {
            self.presentation.branch_fills.insert(id, fill);
        }
        self.model.branches.push(Branch {
            label: label.map(str::to_owned),
            origin: Some(origin.clone()),
            events: Vec::new(),
        });
        id
    }

    fn fragment(&mut self, id: EventId) -> &mut Fragment {
        match &mut self.model.events[id.0].kind {
            EventKind::Alternative(fragment)
            | EventKind::Optional(fragment)
            | EventKind::Loop(fragment)
            | EventKind::Group(fragment)
            | EventKind::Parallel(fragment)
            | EventKind::Parallel2(fragment)
            | EventKind::Break(fragment)
            | EventKind::Critical(fragment)
            | EventKind::Partition(fragment) => fragment,
            _ => unreachable!("fragment stack contains only fragments"),
        }
    }

    fn message_event(&mut self, id: EventId) -> &mut Message {
        let EventKind::Message(message) = &mut self.model.events[id.0].kind else {
            unreachable!("parallel groups contain only messages")
        };
        message
    }

    fn join_parallel(&mut self, previous: EventId, current: EventId) {
        let group = if let Some(group) = self.message_event(previous).parallel {
            group
        } else {
            let group = ParallelId(self.model.parallel_groups.len());
            self.model.parallel_groups.push(ParallelGroup {
                branch: self.branch(),
                events: vec![previous],
            });
            self.message_event(previous).parallel = Some(group);
            group
        };
        self.model.parallel_groups[group.0].events.push(current);
        self.message_event(current).parallel = Some(group);
    }

    fn apply_activation(
        &mut self,
        change: ActivationChange,
        event: EventId,
        colors: ActivationColors,
    ) {
        if let Some(LifetimeAnchor::Message { event, endpoints }) = self.lifetime_anchor {
            if endpoints.contains(&Endpoint::Participant(change.participant)) {
                match change.kind {
                    ActivationKind::Start => self.activating_messages.push(event),
                    ActivationKind::End => {
                        self.activating_messages.pop();
                    }
                    _ => {}
                }
            }
        }
        let stack = self.active.entry(change.participant).or_default();
        match change.kind {
            ActivationKind::Start => {
                let id = ActivationId(self.model.activations.len());
                self.model.activations.push(Activation {
                    participant: change.participant,
                    start: event,
                    end: None,
                    depth: stack.len(),
                });
                stack.push(id);
                if colors.iter().any(Option::is_some) {
                    let opacities = colors.each_ref().map(|color| {
                        let color = color.as_ref()?;
                        color.value.opacity.map(|value| Styled {
                            value,
                            origin: color.origin.clone(),
                        })
                    });
                    if opacities.iter().any(Option::is_some) {
                        self.presentation
                            .activation_color_opacities
                            .insert(id, opacities);
                    }
                    self.presentation.activation_colors.insert(
                        id,
                        colors.map(|color| {
                            color.map(|color| Styled {
                                value: color.value.rgb,
                                origin: color.origin,
                            })
                        }),
                    );
                }
                if let Some(call) = self.return_message {
                    if matches!(&self.model.events[call.0].kind, EventKind::Message(message)
                        if message.target == Endpoint::Participant(change.participant))
                    {
                        self.return_activations.insert(id, call);
                    }
                }
            }
            ActivationKind::End => {
                if let Some(id) = stack.pop() {
                    self.model.activations[id.0].end = Some(event);
                    self.return_activations.remove(&id);
                }
            }
            ActivationKind::Create => {}
            ActivationKind::Destroy => {
                for id in stack.drain(..) {
                    self.model.activations[id.0].end = Some(event);
                    self.return_activations.remove(&id);
                }
            }
        }
    }
}
