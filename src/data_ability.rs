//! An ability that a data file declares.
//!
//! Pattern: Registry entry - one object per `[[ability]]`.

use fs_kernel_actor_kinds::{Ability, AbilityKey, Binding, TextKey};
use fs_kernel_registry::Keyed;

use crate::floor::Floor;

/// Pattern: Registry entry - an ability read from data. Fixed when the floor says so or the file asks for it.
#[derive(Clone)]
pub(crate) struct DataAbility {
    pub(crate) key: AbilityKey,
    pub(crate) label: TextKey,
    pub(crate) asks_fixed: bool,
}

impl Keyed for DataAbility {
    fn key(&self) -> &str {
        fs_kernel_types::contract_name::CheckedName::as_str(&self.key)
    }
}

impl Ability for DataAbility {
    fn ability_key(&self) -> &AbilityKey {
        &self.key
    }

    fn label(&self) -> TextKey {
        self.label.clone()
    }

    fn binding(&self) -> Binding {
        if self.asks_fixed || Floor::is_fixed(&self.key) {
            Binding::Fixed
        } else {
            Binding::Changeable
        }
    }
}
