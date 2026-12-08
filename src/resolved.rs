//! The built kinds, behind the contract's directory.
//!
//! Pattern: Facade - read-only once built; what is ruled from it stands in the contract (`KindRulings`).

use std::collections::BTreeMap;

use fs_actor_kinds::{
    Ability, AbilityKey, ActorKindKey, Extends, KindDirectory, KindGraph, ResolvedKind,
};

use crate::abilities::Abilities;

/// Pattern: Facade - every kind that could be built and every registered ability, as a [`KindDirectory`]. Questions
/// about a kind (`has`, `matches`, `change`) come from `fs_actor_kinds::KindRulings`.
#[derive(Debug)]
pub struct ResolvedKinds {
    kinds: BTreeMap<ActorKindKey, ResolvedKind>,
    edges: Vec<Extends>,
    abilities: Abilities,
}

impl ResolvedKinds {
    pub(crate) fn new(
        kinds: BTreeMap<ActorKindKey, ResolvedKind>,
        edges: Vec<Extends>,
        abilities: Abilities,
    ) -> Self {
        Self {
            kinds,
            edges,
            abilities,
        }
    }
}

impl KindDirectory for ResolvedKinds {
    /// `None` when the kind is unknown or was refused. A kind only ever answers under its own key.
    fn resolve(&self, kind: &ActorKindKey) -> Option<&ResolvedKind> {
        self.kinds.get(kind).filter(|found| found.key() == kind)
    }

    fn ability(&self, ability: &AbilityKey) -> Option<&dyn Ability> {
        self.abilities.known(ability)
    }

    /// The built kinds in key order and who extends whom directly.
    fn graph(&self) -> KindGraph {
        KindGraph {
            nodes: self.kinds.keys().cloned().collect(),
            edges: self.edges.clone(),
        }
    }
}
