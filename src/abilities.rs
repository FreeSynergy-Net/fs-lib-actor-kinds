//! The registered abilities.
//!
//! Pattern: Registry - the abilities answer for themselves whether one is known.

use fs_kernel_actor_kinds::{Ability, AbilityKey};
use fs_kernel_registry::{Refused, Registry};
use fs_kernel_types::contract_name::CheckedName;

/// Pattern: Registry - key -> ability.
#[derive(Debug, Default)]
pub(crate) struct Abilities(Registry<dyn Ability>);

impl Abilities {
    pub(crate) fn register(&mut self, ability: Box<dyn Ability>) -> Result<(), Refused> {
        self.0.register(ability).map(|_| ())
    }

    /// The ability under `asked`; `None` also for an object whose registry key and ability key are not one, so that
    /// nothing ever answers under another ability's key.
    pub(crate) fn known(&self, asked: &AbilityKey) -> Option<&dyn Ability> {
        self.0
            .get(asked.as_str())
            .filter(|found| found.ability_key() == asked)
    }
}
