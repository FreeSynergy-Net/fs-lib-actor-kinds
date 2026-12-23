//! One kind as it declared itself, and how it is merged with its parents.
//!
//! Pattern: Template Method - ancestors, abilities, home, AS2 type: the same steps for every kind.

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_actor_kinds::{AbilityKey, AbilitySays, ActorKind, ActorKindKey, ResolvedKind, Says};

use crate::abilities::Abilities;
use crate::said::said;
use crate::{KindPath, Refusal};

/// What is built so far.
pub(crate) type Done = BTreeMap<ActorKindKey, ResolvedKind>;

/// Every registered kind by its key.
pub(crate) type All<'a> = BTreeMap<ActorKindKey, Declared<'a>>;

/// A kind and its parents, read once: each parent once, in the order of declaration.
pub(crate) struct Declared<'a> {
    /// Read once: the kind is built and found under this key and no other.
    pub(crate) key: ActorKindKey,
    pub(crate) kind: &'a dyn ActorKind,
    parents: Vec<ActorKindKey>,
}

impl<'a> Declared<'a> {
    pub(crate) fn of(key: ActorKindKey, kind: &'a dyn ActorKind) -> Self {
        let mut seen = BTreeSet::new();
        let parents = kind
            .extends()
            .iter()
            .filter(|parent| seen.insert(*parent))
            .cloned()
            .collect();
        Self { key, kind, parents }
    }

    pub(crate) fn parents(&self) -> &[ActorKindKey] {
        &self.parents
    }

    /// The kind merged with its parents, all of which are in `done`; or everything that is wrong with it.
    pub(crate) fn merge(
        &self,
        all: &All,
        done: &Done,
        abilities: &Abilities,
    ) -> Result<ResolvedKind, Vec<Refusal>> {
        let key = &self.key;
        // Its own lines only: a parent that names an unknown ability is refused itself. Granted or never: a mistyped
        // never would otherwise forbid nothing.
        let unknown: BTreeSet<&AbilityKey> = self
            .kind
            .abilities()
            .iter()
            .map(AbilitySays::ability)
            .filter(|ability| abilities.known(ability).is_none())
            .collect();
        let mut reasons: Vec<Refusal> = unknown
            .into_iter()
            .map(|ability| Refusal::UnknownAbility(ability.clone()))
            .collect();
        if key == &ActorKindKey::top() {
            if !self.parents.is_empty() {
                reasons.push(Refusal::TopExtends);
            }
        } else if self.parents.is_empty() {
            reasons.push(Refusal::NoParent);
        }

        let ancestors = self.ancestors(done);
        let line: Vec<&Declared> = std::iter::once(self)
            .chain(ancestors.iter().filter_map(|a| all.get(a)))
            .collect();
        let (granted, never) = (said(&line, Says::Grant), said(&line, Says::Never));
        for (ability, granter) in &granted {
            if let Some(refuser) = never.get(ability) {
                reasons.push(Refusal::Conflict {
                    ability: ability.clone(),
                    grant_path: self.path_to(granter, all, done),
                    never_path: self.path_to(refuser, all, done),
                });
            }
        }

        // A kind with homed parents lives where they live: its own home may only choose between theirs.
        if let Some(own) = self.kind.home() {
            let parent_homes: Vec<_> = self
                .parents
                .iter()
                .filter_map(|parent| done.get(parent).and_then(ResolvedKind::home))
                .collect();
            if !parent_homes.is_empty() && !parent_homes.contains(&own) {
                reasons.push(Refusal::HomeOverridesParent(own));
            }
        }
        let home = self.inherited(self.kind.home(), done, ResolvedKind::home);
        let home = home.unwrap_or_else(|(a, b)| {
            reasons.push(Refusal::HomeUndecided(a, b));
            None
        });
        let as2 = self.inherited(self.kind.as2_type(), done, ResolvedKind::as2_type);
        let as2 = as2.unwrap_or_else(|(a, b)| {
            reasons.push(Refusal::As2Undecided(a, b));
            None
        });
        let undecided = |is: fn(&Refusal) -> bool| reasons.iter().any(is);
        let (home_undecided, as2_undecided) = (
            undecided(|r| matches!(r, Refusal::HomeUndecided(..))),
            undecided(|r| matches!(r, Refusal::As2Undecided(..))),
        );
        let is_top = key == &ActorKindKey::top();
        if home.is_none() && !home_undecided && !is_top {
            reasons.push(Refusal::NoHome);
        }
        // Inside it is always ActivityStreams 2: a kind without a type would make the home module invent one.
        if as2.is_none() && !as2_undecided && !is_top {
            reasons.push(Refusal::NoAs2);
        }
        if !reasons.is_empty() {
            return Err(reasons);
        }

        let mut built = ResolvedKind::of(key.clone())
            .descending_from(ancestors.iter().cloned())
            .granting(granted.into_keys())
            .never_having(never.into_keys())
            .on_tracks(line.iter().flat_map(|d| d.kind.tracks().iter().cloned()))
            .ruled_by(line.iter().flat_map(|d| d.kind.rules()));
        if let Some(home) = home {
            built = built.at_home(home);
        }
        if let Some(as2) = as2 {
            built = built.shown_as(as2);
        }
        Ok(built)
    }

    /// Every kind it is a kind of, each once, in the order of declaration, depth first.
    fn ancestors(&self, done: &Done) -> Vec<ActorKindKey> {
        let mut seen = BTreeSet::new();
        let mut found = Vec::new();
        for parent in &self.parents {
            let above = done.get(parent).map_or(&[][..], ResolvedKind::ancestors);
            for one in std::iter::once(parent).chain(above) {
                if seen.insert(one) {
                    found.push(one.clone());
                }
            }
        }
        found
    }

    /// The own value, else the one the parents agree on; `Err` names two parents that disagree.
    fn inherited<T: Clone + PartialEq>(
        &self,
        own: Option<T>,
        done: &Done,
        of: fn(&ResolvedKind) -> Option<T>,
    ) -> Result<Option<T>, (ActorKindKey, ActorKindKey)> {
        if own.is_some() {
            return Ok(own);
        }
        let mut agreed: Option<(&ActorKindKey, T)> = None;
        for parent in &self.parents {
            let Some(value) = done.get(parent).and_then(of) else {
                continue;
            };
            match &agreed {
                None => agreed = Some((parent, value)),
                Some((first, other)) if *other != value => {
                    return Err(((*first).clone(), parent.clone()));
                }
                Some(_) => {}
            }
        }
        Ok(agreed.map(|(_, value)| value))
    }

    /// The way from this kind to `target`, which is the kind itself or one of its ancestors.
    fn path_to(&self, target: &ActorKindKey, all: &All, done: &Done) -> KindPath {
        let mut way = vec![self.key.clone()];
        let mut here = self;
        while way.last() != Some(target) {
            let next = here.parents.iter().find(|parent| {
                *parent == target
                    || done
                        .get(*parent)
                        .is_some_and(|p| p.ancestors().contains(target))
            });
            let Some((key, declared)) = next.and_then(|n| all.get(n).map(|d| (n, d))) else {
                break;
            };
            way.push(key.clone());
            here = declared;
        }
        KindPath::new(way)
    }
}
