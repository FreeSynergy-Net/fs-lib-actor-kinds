//! Builds the graph of actor kinds from [`fs_kernel_actor_kinds::ActorKind`] and [`fs_kernel_actor_kinds::Ability`] objects.
//!
//! * [`KindRegistry`] - takes the abilities and kinds; [`KindRegistry::build`] merges each with its parents, once.
//! * [`ResolvedKinds`] - the kinds that could be built: the contract's [`fs_kernel_actor_kinds::KindDirectory`].
//! * [`KindRefused`] - a kind that could not, with every [`Refusal`]; no silent winner.
//!
//! * [`Packages`] - the host's way in: [`CorePackage`] first (data, with a floor in code that no data weakens), then any
//!   other [`Package`]; a refused core is a [`CoreRefused`], and the host stops.
//!
//! Deliberately not here: no merge of rulings, no filter and no ruling of a change of kind (the contract has all
//! three, and no directory can override them), no kind, no ability, no storage, no law.
//!
//! Pattern: Registry + Template Method over an `extends` graph - every kind declares its difference, one fixed list of
//! steps merges it with its parents.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod abilities;
mod core_package;
mod data;
mod data_ability;
mod data_kind;
mod data_package;
mod declared;
mod floor;
mod homes;
mod machine_floor;
mod package;
mod package_refused;
mod packages;
mod refusal;
mod registry;
mod resolved;
mod said;
mod words;

pub use core_package::CorePackage;
pub use data_package::DataPackage;
pub use package::{Package, PackageName};
pub use package_refused::{CoreRefused, PackageRefused};
pub use packages::Packages;
pub use refusal::{KindPath, KindRefused, Refusal};
pub use registry::{Built, KindRegistry};
pub use resolved::ResolvedKinds;
