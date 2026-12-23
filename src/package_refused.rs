//! Why a package was not taken.
//!
//! Pattern: Result Object - a refusal carries what it is about.

use std::{error::Error, fmt};

use fs_kernel_actor_kinds::{AbilityKey, ActorKindKey, HomeKey};

use crate::{KindRefused, PackageName};

/// Pattern: Result Object - why one package could not be registered; nothing of it was.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackageRefused {
    /// Not a package file (the text says why).
    Unreadable(String),
    /// A package named `core` after the core: the core comes only through `CorePackage` and `Packages::start`.
    CoreTwice,
    /// The ability key is taken: the first to register one keeps it, so no later package can change what it means.
    AbilityTaken {
        /// The ability.
        ability: AbilityKey,
        /// The package that has it.
        by: PackageName,
    },
    /// The kind key is taken.
    KindTaken {
        /// The kind.
        kind: ActorKindKey,
        /// The package that has it.
        by: PackageName,
    },
    /// A kind that is not in the package's own namespace (`<name>.`): no package may bring a kind of another.
    OutsideNamespace(ActorKindKey),
    /// The installer recorded one package but the file says it is another.
    NameMismatch {
        /// The installed identity.
        installed: PackageName,
        /// The name the file gave itself.
        file: PackageName,
    },
    /// A package of this name is already taken: a name is never first come, first served by a second file.
    PackageTaken(PackageName),
    /// The package declares a home that is not its own name (and it is not the core): a home belongs to the module
    /// of that name.
    HomeForeign(HomeKey),
    /// The home is already declared by another package.
    HomeTaken {
        /// The home.
        home: HomeKey,
        /// The package that declared it first.
        by: PackageName,
    },
    /// An ability whose registry key is not its ability key.
    AbilityKeyMismatch(AbilityKey),
    /// A kind whose registry key is not its kind key.
    KindKeyMismatch(ActorKindKey),
}

impl fmt::Display for PackageRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(why) => write!(f, "package-unreadable: {why}"),
            Self::CoreTwice => f.write_str("package-core-twice"),
            Self::AbilityTaken { ability, by } => {
                write!(f, "package-ability-taken: {ability} by {by}")
            }
            Self::KindTaken { kind, by } => write!(f, "package-kind-taken: {kind} by {by}"),
            Self::OutsideNamespace(kind) => write!(f, "package-outside-namespace: {kind}"),
            Self::NameMismatch { installed, file } => {
                write!(
                    f,
                    "package-name-mismatch: installed {installed}, file {file}"
                )
            }
            Self::PackageTaken(name) => write!(f, "package-taken: {name}"),
            Self::HomeForeign(home) => write!(f, "package-home-foreign: {home}"),
            Self::HomeTaken { home, by } => write!(f, "package-home-taken: {home} by {by}"),
            Self::AbilityKeyMismatch(ability) => {
                write!(f, "package-ability-key-mismatch: {ability}")
            }
            Self::KindKeyMismatch(kind) => write!(f, "package-kind-key-mismatch: {kind}"),
        }
    }
}

impl Error for PackageRefused {}

/// Pattern: Result Object - why the base package failed. The host must not run on: a refused core is never ignored.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "a refused core stops the host"]
#[non_exhaustive]
pub enum CoreRefused {
    /// The package is not named `core`.
    NotCore(PackageName),
    /// The package could not be registered.
    Package(PackageRefused),
    /// A fixed ability (what an actor IS) is not declared, so a country could declare it as it likes.
    FixedAbilityMissing(AbilityKey),
    /// The core does not declare a home of the floor, so a country could declare it as it likes.
    FloorHomeMissing(HomeKey),
    /// A core kind could not be built.
    KindRefused(KindRefused),
    /// A core kind has a fixed ability it does not get from its carrier, or more than one.
    FixedMixed(ActorKindKey),
    /// A core kind lost the fixed ability it must carry.
    FloorBroken {
        /// The kind.
        kind: ActorKindKey,
        /// The ability it must grant.
        ability: AbilityKey,
    },
}

impl fmt::Display for CoreRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotCore(name) => write!(f, "core-not-core: {name}"),
            Self::Package(why) => write!(f, "core-package: {why}"),
            Self::FixedAbilityMissing(ability) => {
                write!(f, "core-fixed-ability-missing: {ability}")
            }
            Self::FloorHomeMissing(home) => write!(f, "core-floor-home-missing: {home}"),
            Self::KindRefused(refused) => {
                write!(
                    f,
                    "core-kind-refused: {} ({} reasons)",
                    refused.kind(),
                    refused.reasons().len()
                )
            }
            Self::FixedMixed(kind) => write!(f, "core-fixed-mixed: {kind}"),
            Self::FloorBroken { kind, ability } => {
                write!(f, "core-floor-broken: {kind} lacks {ability}")
            }
        }
    }
}

impl Error for CoreRefused {}
