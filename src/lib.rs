//! Builds the graph of actor kinds from [`fs_actor_kinds::ActorKind`] and [`fs_actor_kinds::Ability`] objects.
//!
//! * [`KindRegistry`] - takes the abilities and kinds; [`KindRegistry::build`] merges each with its parents, once.
//! * [`ResolvedKinds`] - the kinds that could be built: the contract's [`fs_actor_kinds::KindDirectory`].
//! * [`KindRefused`] - a kind that could not, with every [`Refusal`]; no silent winner.
//!
//! Deliberately not here: no merge of rulings, no filter and no ruling of a change of kind (the contract has all
//! three, and no directory can override them), no kind, no ability, no storage, no law.
//!
//! Pattern: Registry + Template Method over an `extends` graph - every kind declares its difference, one fixed list of
//! steps merges it with its parents.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod abilities;
mod declared;
mod refusal;
mod registry;
mod resolved;

pub use refusal::{KindPath, KindRefused, Refusal};
pub use registry::{Built, KindRegistry};
pub use resolved::ResolvedKinds;
