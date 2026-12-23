//! What no data file may weaken.
//!
//! Pattern: Specification - the security floor of the core package, held in code: stricter by data is allowed, weaker
//! never.

use fs_kernel_actor_kinds::{AbilityKey, ActorKindKey, HomeKey, ResolvedKind};
use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CheckedName;

/// Pattern: Specification - which abilities are what an actor IS, and which core kind carries each.
pub(crate) struct Floor;

impl Floor {
    /// The fixed ability and the core kind that has it: `(ability, kind)`.
    const CARRIED: [(&'static str, &'static str); 3] = [
        ("is-human", "core.human"),
        ("is-ai", "core.ai"),
        ("is-machine", "core.machine"),
    ];

    /// The homes the core declares and no other package can: the owning modules of the base kinds.
    const HOMES: [&'static str; 3] = ["person", "group", "workflow"];

    /// Every home of the floor.
    pub(crate) fn homes() -> impl Iterator<Item = HomeKey> {
        Self::HOMES
            .iter()
            .map(|key| HomeKey::parse(key).expect("floor key"))
    }

    /// Whether a change of kind may never alter `ability`.
    pub(crate) fn is_fixed(ability: &AbilityKey) -> bool {
        Self::CARRIED
            .iter()
            .any(|(key, _)| *key == ability.as_str())
    }

    /// Every fixed ability.
    pub(crate) fn abilities() -> impl Iterator<Item = AbilityKey> {
        Self::CARRIED
            .iter()
            .map(|(key, _)| AbilityKey::parse(key).expect("floor key"))
    }

    /// Every pair of a core kind and the fixed ability it must keep.
    pub(crate) fn carried() -> impl Iterator<Item = (ActorKindKey, AbilityKey)> {
        Self::CARRIED.iter().map(|(ability, kind)| {
            (
                ActorKindKey::parse(kind).expect("floor key"),
                AbilityKey::parse(ability).expect("floor key"),
            )
        })
    }

    /// Whether `kind` is what it has of the fixed abilities only by being, or descending from, the carrier of that
    /// ability, and has at most one of them: nothing is human and AI, nothing is human by a line of data alone.
    pub(crate) fn kept_by(kind: &ResolvedKind) -> bool {
        let carriers: Vec<ActorKindKey> = Self::carried()
            .filter(|(_, ability)| kind.has(ability) == Answer::Yes)
            .map(|(carrier, _)| carrier)
            .collect();
        match carriers.as_slice() {
            [] => true,
            [carrier] => kind.key() == carrier || kind.ancestors().contains(carrier),
            _ => false,
        }
    }
}
