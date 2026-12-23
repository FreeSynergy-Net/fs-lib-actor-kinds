//! A kind that a data file declares.
//!
//! Pattern: Registry entry - one object per `[[kind]]`; the difference to its parents is the data.

use fs_kernel_actor_kinds::{
    AbilitySays, ActorKind, ActorKindKey, As2Actor, HomeKey, TextKey, TrackKey,
};
use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::CheckedName;

/// Pattern: Registry entry - a kind read from data.
#[derive(Clone)]
pub(crate) struct DataKind {
    pub(crate) key: ActorKindKey,
    pub(crate) label: TextKey,
    pub(crate) extends: Vec<ActorKindKey>,
    pub(crate) home: Option<HomeKey>,
    pub(crate) as2: Option<As2Actor>,
    pub(crate) says: Vec<AbilitySays>,
    pub(crate) tracks: Vec<TrackKey>,
}

impl Keyed for DataKind {
    fn key(&self) -> &str {
        self.key.as_str()
    }
}

impl ActorKind for DataKind {
    fn kind_key(&self) -> &ActorKindKey {
        &self.key
    }

    fn extends(&self) -> &[ActorKindKey] {
        &self.extends
    }

    fn label(&self) -> TextKey {
        self.label.clone()
    }

    fn home(&self) -> Option<HomeKey> {
        self.home.clone()
    }

    fn as2_type(&self) -> Option<As2Actor> {
        self.as2
    }

    fn abilities(&self) -> &[AbilitySays] {
        &self.says
    }

    fn tracks(&self) -> &[TrackKey] {
        &self.tracks
    }
}
