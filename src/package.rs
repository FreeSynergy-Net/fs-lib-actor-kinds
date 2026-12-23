//! What a package of actor kinds is.
//!
//! Pattern: Abstract Factory - a package makes its abilities and kinds; the host registers them, one package after the
//! other.

use std::fmt;

use fs_kernel_actor_kinds::{Ability, ActorKind, ActorKindKey, HomeKey};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

/// Pattern: Value Object - the name of a package (`core`, `de`): the first part of every kind key it may bring.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PackageName(String);

impl PackageName {
    /// The name of the base package.
    pub const CORE: &'static str = "core";

    /// The base package.
    #[must_use]
    pub fn core() -> Self {
        Self(Self::CORE.to_owned())
    }

    /// Whether `kind` is in this package's namespace (`<name>.<something>`).
    #[must_use]
    pub fn owns(&self, kind: &ActorKindKey) -> bool {
        kind.as_str()
            .split_once('.')
            .is_some_and(|(package, _)| package == self.0)
    }
}

impl CheckedName for PackageName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let mut chars = text.chars();
        if text.is_empty() {
            Err(TypeProblem::Empty)
        } else if text.len() > fs_kernel_actor_kinds::ACTOR_KEY_MAX {
            Err(TypeProblem::TooLong)
        } else if chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && !text.ends_with('-')
            && !text.contains("--")
            && text
                .bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
        {
            Ok(Self(text.to_owned()))
        } else {
            Err(TypeProblem::Character)
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PackageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Abstract Factory - abilities and kinds that belong together. A country brings its legal forms as one
/// package: data (see `DataPackage`) plus rule objects, behind this one trait.
pub trait Package: Send + Sync {
    /// The name; every kind of the package is `<name>.<something>`.
    fn name(&self) -> &PackageName;

    /// The module this package stands for, as the sheets write its name: the only home it may declare. `None`: it
    /// stands for no module and declares no home (the core is the exception, its homes are fixed by the floor).
    fn module(&self) -> Option<HomeKey> {
        None
    }

    /// The homes it declares: modules that own kinds. A kind's home must be declared by a loaded package.
    fn homes(&self) -> Vec<HomeKey> {
        Vec::new()
    }

    /// The abilities it brings, made fresh.
    fn abilities(&self) -> Vec<Box<dyn Ability>>;

    /// The kinds it brings, made fresh.
    fn kinds(&self) -> Vec<Box<dyn ActorKind>>;
}
