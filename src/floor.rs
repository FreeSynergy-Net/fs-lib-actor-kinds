//! What no data file may weaken.
//!
//! Pattern: Specification - the security floor of the core package, held in code: stricter by data is allowed, weaker
//! never.

use fs_actor_kinds::{AbilityKey, ActorKindKey};
use fs_types::contract_name::CheckedName;

/// Pattern: Specification - which abilities are what an actor IS, and which core kind carries each.
pub(crate) struct Floor;

impl Floor {
    /// The fixed ability and the core kind that has it: `(ability, kind)`.
    const CARRIED: [(&'static str, &'static str); 3] = [
        ("is-human", "core.human"),
        ("is-ai", "core.ai"),
        ("is-machine", "core.machine"),
    ];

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
}
