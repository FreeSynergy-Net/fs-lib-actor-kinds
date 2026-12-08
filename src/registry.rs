//! Taking the kinds and building them.
//!
//! Pattern: Registry + Builder - kinds are registered, then built once.

use std::collections::{BTreeMap, BTreeSet};

use fs_actor_kinds::{ActorKind, ActorKindKey, Extends};
use fs_kernel_registry::{Refused, Registry};
use fs_types::contract_name::CheckedName;

use crate::declared::{All, Declared, Done};
use crate::{KindPath, KindRefused, Refusal, ResolvedKinds};

/// Pattern: Registry - the kinds to build; a new kind is one object and one [`KindRegistry::register`].
#[derive(Debug, Default)]
pub struct KindRegistry {
    kinds: Registry<dyn ActorKind>,
}

impl KindRegistry {
    /// No kind yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a kind.
    ///
    /// # Errors
    /// [`Refused`]: its key is empty or taken; nothing changed.
    pub fn register(&mut self, kind: Box<dyn ActorKind>) -> Result<&mut Self, Refused> {
        self.kinds.register(kind)?;
        Ok(self)
    }

    /// Merges every kind with its parents. A kind that cannot be built is left out and listed; the others are built.
    pub fn build(&self) -> Built {
        let mut all = All::new();
        let mut mismatched = BTreeSet::new();
        for kind in self.kinds.iter() {
            let key = kind.kind_key().clone();
            if kind.key() == key.as_str() {
                all.insert(key, Declared::of(kind));
            } else {
                mismatched.insert(key);
            }
        }
        // Cycles first: what is left waits for nothing that waits for it.
        let mut refused: BTreeMap<ActorKindKey, Vec<Refusal>> = all
            .keys()
            .filter_map(|key| cycle(key, &all).map(|way| (key.clone(), vec![Refusal::Cycle(way)])))
            .collect();
        let mut done = Done::new();
        let mut open: Vec<&ActorKindKey> = all
            .keys()
            .filter(|key| !refused.contains_key(key))
            .collect();
        while !open.is_empty() {
            open.retain(|key| {
                let declared = &all[*key];
                let waits = declared.parents().iter().any(|parent| {
                    all.contains_key(parent)
                        && !done.contains_key(parent)
                        && !refused.contains_key(parent)
                });
                if waits {
                    return true;
                }
                let lacking: Vec<Refusal> = declared
                    .parents()
                    .iter()
                    .filter(|parent| !done.contains_key(parent))
                    .map(|parent| {
                        if all.contains_key(parent) || mismatched.contains(parent) {
                            Refusal::ParentRefused(parent.clone())
                        } else {
                            Refusal::UnknownParent(parent.clone())
                        }
                    })
                    .collect();
                let merged = if lacking.is_empty() {
                    declared.merge(&all, &done)
                } else {
                    Err(lacking)
                };
                match merged {
                    Ok(kind) => {
                        done.insert((*key).clone(), kind);
                    }
                    Err(reasons) => {
                        refused.insert((*key).clone(), reasons);
                    }
                }
                false
            });
        }
        let edges = done
            .keys()
            .flat_map(|child| {
                all[child].parents().iter().map(|parent| Extends {
                    child: child.clone(),
                    parent: parent.clone(),
                })
            })
            .collect();
        let mut refused: Vec<KindRefused> = refused
            .into_iter()
            .chain(
                mismatched
                    .into_iter()
                    .map(|key| (key, vec![Refusal::KeyMismatch])),
            )
            .map(|(kind, reasons)| KindRefused::new(kind, reasons))
            .collect();
        refused.sort_by(|a, b| a.kind().cmp(b.kind()));
        Built {
            kinds: ResolvedKinds::new(done, edges),
            refused,
        }
    }
}

/// The shortest way from `start` through its parents back to itself, if there is one.
fn cycle(start: &ActorKindKey, all: &All) -> Option<KindPath> {
    let mut from: BTreeMap<&ActorKindKey, &ActorKindKey> = BTreeMap::new();
    let mut queue = vec![start];
    let mut next = 0;
    while let Some(&child) = queue.get(next) {
        next += 1;
        for parent in all.get(child).map_or(&[][..], Declared::parents) {
            if parent == start {
                let mut way = vec![start.clone()];
                let mut here = child;
                while here != start {
                    way.push(here.clone());
                    here = from[here];
                }
                way.push(start.clone());
                way.reverse();
                return Some(KindPath::new(way));
            }
            if !from.contains_key(parent) {
                from.insert(parent, child);
                queue.push(parent);
            }
        }
    }
    None
}

/// Pattern: Result Object - what a build gave: the kinds, and those that were refused.
#[must_use]
#[derive(Debug)]
pub struct Built {
    kinds: ResolvedKinds,
    refused: Vec<KindRefused>,
}

impl Built {
    /// The kinds that were built.
    #[must_use]
    pub fn kinds(&self) -> &ResolvedKinds {
        &self.kinds
    }

    /// The kinds that were not, in key order.
    #[must_use]
    pub fn refused(&self) -> &[KindRefused] {
        &self.refused
    }

    /// The kinds, to keep.
    #[must_use]
    pub fn into_kinds(self) -> ResolvedKinds {
        self.kinds
    }
}
