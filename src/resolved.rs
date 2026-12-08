//! The built kinds.
//!
//! Pattern: Result Object - read-only once built.

use std::collections::BTreeMap;

use fs_actor_kinds::{ActorKindKey, Extends, KindGraph, ResolvedKind};

/// Pattern: Result Object - every kind that could be built.
#[derive(Debug)]
pub struct ResolvedKinds {
    kinds: BTreeMap<ActorKindKey, ResolvedKind>,
    edges: Vec<Extends>,
}

impl ResolvedKinds {
    pub(crate) fn new(kinds: BTreeMap<ActorKindKey, ResolvedKind>, edges: Vec<Extends>) -> Self {
        Self { kinds, edges }
    }

    /// The kind `kind`; `None` when it is unknown or was refused.
    #[must_use]
    pub fn resolve(&self, kind: &ActorKindKey) -> Option<&ResolvedKind> {
        self.kinds.get(kind)
    }

    /// The built kinds in key order and who extends whom directly.
    #[must_use]
    pub fn graph(&self) -> KindGraph {
        KindGraph {
            nodes: self.kinds.keys().cloned().collect(),
            edges: self.edges.clone(),
        }
    }
}
