//! What the lines of a kind and its ancestors say about abilities.
//!
//! Pattern: Template Method step - collecting grants or nevers over the line of kinds, the same for both.

use std::collections::BTreeMap;

use fs_kernel_actor_kinds::{AbilityKey, ActorKindKey, Says};

use crate::declared::Declared;

/// The abilities the kinds of `line` say `says` about, each with the first kind that says it.
pub(crate) fn said(line: &[&Declared], says: Says) -> BTreeMap<AbilityKey, ActorKindKey> {
    let mut found = BTreeMap::new();
    for declared in line {
        for one in declared.kind.abilities() {
            if one.says() == says {
                found
                    .entry(one.ability().clone())
                    .or_insert_with(|| declared.key.clone());
            }
        }
    }
    found
}
