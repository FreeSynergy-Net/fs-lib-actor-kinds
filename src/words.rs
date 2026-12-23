//! The words of the data files for the closed sets of the contract.
//!
//! Pattern: Adapter - the one place where a word of a data file becomes an `As2Actor` (a home is a checked key, parsed in `DataPackage`).

use fs_kernel_actor_kinds::As2Actor;
use serde::Deserialize;

/// Pattern: Adapter - the word for an AS2 actor type, as the vocabulary writes it.
#[derive(Clone, Copy, Deserialize)]
pub(crate) enum As2Word {
    Application,
    Group,
    Organization,
    Person,
    Service,
}

impl From<As2Word> for As2Actor {
    fn from(word: As2Word) -> Self {
        match word {
            As2Word::Application => Self::Application,
            As2Word::Group => Self::Group,
            As2Word::Organization => Self::Organization,
            As2Word::Person => Self::Person,
            As2Word::Service => Self::Service,
        }
    }
}
