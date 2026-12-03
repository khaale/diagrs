use std::collections::{HashMap, HashSet};

use diagrs_core::{Block, ElementStyle, Styled, UmlNodeKey, UmlPresentation};
use diagrs_graphics::OccurrenceId;
use diagrs_structural::presentation::uml::{CompoundFamily, Diagram, Edge, Ending, Glyph, Label};
use diagrs_structural::Direction;

use super::{Endpoint, Model, Presentation, StateId, StateMachine};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateObject {
    Endpoint(Endpoint),
    Transition(usize),
}

impl CompoundFamily for StateMachine {
    type Object = StateObject;
    const CLEAR_EDGE_LABELS: bool = true;

    fn authored_presentation(block: &Block) -> Option<&UmlPresentation> {
        block
            .presentation::<Presentation>()
            .map(|data| &data.uml)
            .or_else(|| block.presentation())
    }

    fn node_hidden(block: &Block, object: &Self::Object) -> bool {
        let StateObject::Endpoint(Endpoint::State(id)) = object else {
            return false;
        };
        block
            .presentation::<Presentation>()
            .is_some_and(|view| view.hidden_states.contains(id))
    }

    fn node_fill<'a>(block: &'a Block, object: &Self::Object) -> Option<&'a Styled<[u8; 3]>> {
        let StateObject::Endpoint(endpoint) = object else {
            return None;
        };
        block
            .presentation::<Presentation>()?
            .endpoint_fills
            .get(endpoint)
    }

    fn node_style<'a>(block: &'a Block, object: &Self::Object) -> Option<&'a ElementStyle> {
        let data = block.presentation::<Presentation>()?;
        match object {
            StateObject::Endpoint(Endpoint::Initial(_)) => data.initial_style.as_ref(),
            StateObject::Endpoint(Endpoint::Final(_)) => data.final_style.as_ref(),
            _ => None,
        }
    }

    fn compound(model: &Model) -> Diagram<Self::Object> {
        Self::compound_diagram(model, None, None)
    }

    fn compound_with_source(model: &Model, block: &Block) -> Diagram<Self::Object> {
        let hide_empty_description = block
            .presentation::<Presentation>()
            .and_then(|view| view.hide_empty_description.as_ref());
        Self::compound_diagram(
            model,
            Self::authored_presentation(block),
            hide_empty_description,
        )
    }
}

impl StateMachine {
    fn compound_diagram(
        model: &Model,
        source: Option<&UmlPresentation>,
        hide_empty_description: Option<&Styled<bool>>,
    ) -> Diagram<StateObject> {
        let mut diagram = Diagram::default();
        diagram.direction = Some(Direction::Down);
        // A single directed transition can set the axis without changing the rank
        // of any other transition. The frontend may have rotated its authored hint.
        if let [transition] = model.transitions.as_slice() {
            if transition.from != transition.to {
                let direction = source
                    .and_then(|source| source.relation_directions.get(&0).copied())
                    .or(transition.direction);
                if let Some(direction) = direction {
                    diagram.set_orientation_preference(direction, &transition.origin);
                }
            }
        }
        let mut states = Vec::new();
        let composite: HashSet<_> = model
            .states
            .iter()
            .filter_map(|state| state.parent)
            .chain(
                model
                    .transitions
                    .iter()
                    .flat_map(|edge| [edge.from, edge.to])
                    .filter_map(|endpoint| match endpoint {
                        Endpoint::Initial(scope) | Endpoint::Final(scope) => scope,
                        Endpoint::State(_) => None,
                    }),
            )
            .collect();
        for (index, state) in model.states.iter().enumerate() {
            let parent = state.parent.and_then(|id| states.get(id.0).copied());
            let glyph = if composite.contains(&StateId(index)) {
                Glyph::CompositeState
            } else {
                Glyph::State
            };
            let association = StateObject::Endpoint(Endpoint::State(StateId(index)));
            let mut bands = vec![(Label::new(&state.name, &state.origin), association)];
            for (index, description) in state.descriptions.iter().enumerate() {
                let mut label = Label::new(&description.text, &description.origin);
                label.divider = index == 0 && glyph == Glyph::State;
                bands.push((label, association));
            }
            if glyph == Glyph::State
                && state.descriptions.is_empty()
                && !hide_empty_description.is_some_and(|rule| rule.value)
            {
                let origin = hide_empty_description.map_or(&state.origin, |rule| &rule.origin);
                let mut label = Label::new("", origin);
                label.divider = true;
                bands.push((label, association));
            }
            let occurrence = diagram.node(parent, glyph, &state.origin, association, bands);
            diagram.set_node_key(occurrence, UmlNodeKey::Element(index));
            states.push(occurrence);
        }
        let mut terminals = HashMap::new();
        for (index, transition) in model.transitions.iter().enumerate() {
            let mut endpoint = |endpoint| match endpoint {
                Endpoint::State(id) => states.get(id.0).copied(),
                Endpoint::Initial(scope) | Endpoint::Final(scope) => {
                    Some(*terminals.entry(endpoint).or_insert_with(|| {
                        let parent: Option<OccurrenceId> =
                            scope.and_then(|id| states.get(id.0).copied());
                        let glyph = if matches!(endpoint, Endpoint::Initial(_)) {
                            Glyph::Initial
                        } else {
                            Glyph::Final
                        };
                        diagram.node(
                            parent,
                            glyph,
                            &transition.origin,
                            StateObject::Endpoint(endpoint),
                            Vec::new(),
                        )
                    }))
                }
            };
            let (Some(from), Some(to)) = (endpoint(transition.from), endpoint(transition.to))
            else {
                continue;
            };
            let occurrence = diagram.edge(
                Edge {
                    from,
                    to,
                    label: transition.label(),
                    ending: Ending::Arrow,
                    dashed: false,
                    stereotype: None,
                },
                &transition.origin,
                StateObject::Transition(index),
            );
            diagram.set_relation_key(occurrence, index);
            if let Some(direction) = transition.direction {
                diagram.set_edge_direction(occurrence, direction);
            }
        }
        diagram
    }
}
