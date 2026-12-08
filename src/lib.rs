//! Builds the graph of actor kinds from [`fs_actor_kinds::ActorKind`] objects.
//!
//! * [`KindRegistry`] - takes the kinds; [`KindRegistry::build`] merges each with its parents, once.
//! * [`ResolvedKinds`] - the kinds that could be built, and their graph.
//! * [`KindRefused`] - a kind that could not, with every [`Refusal`]; no silent winner.
//!
//! Deliberately not here: no merge of rulings (the contract has it), no filter, directory or change of kind, no kind,
//! no storage, no law.
//!
//! Pattern: Registry + Template Method over an `extends` graph - every kind declares its difference, one fixed list of
//! steps merges it with its parents.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod declared;
mod refusal;
mod registry;
mod resolved;

pub use refusal::{KindPath, KindRefused, Refusal};
pub use registry::{Built, KindRegistry};
pub use resolved::ResolvedKinds;
