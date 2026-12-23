//! The package `core`.
//!
//! Pattern: Abstract Factory over data - the shipped default is a data file; the floor of what it may not do is code.

use fs_kernel_actor_kinds::{Ability, ActorKind, HomeKey};

use crate::{CoreRefused, DataPackage, Package, PackageName, PackageRefused};

/// The shipped default of the core package: data, changeable. What it may not drop is held by the floor.
const SHIPPED: &str = include_str!("../data/core.toml");

/// Pattern: Abstract Factory - the base package, as a type of its own so that the host cannot start with any other.
#[derive(Clone)]
pub struct CorePackage(DataPackage);

impl CorePackage {
    /// The package shipped with this library.
    ///
    /// # Errors
    /// [`CoreRefused`]: the shipped file is not a core package (a bug of this library; the host must stop).
    pub fn shipped() -> Result<Self, CoreRefused> {
        Self::from_toml(SHIPPED)
    }

    /// A core package from `text`, for a deployment that changes the default.
    ///
    /// # Errors
    /// [`CoreRefused`]: not a package file, or not named `core`.
    pub fn from_toml(text: &str) -> Result<Self, CoreRefused> {
        let package = DataPackage::from_toml(text).map_err(CoreRefused::Package)?;
        if package.name() == &PackageName::core() {
            Ok(Self(package))
        } else {
            Err(CoreRefused::NotCore(package.name().clone()))
        }
    }
}

impl Package for CorePackage {
    fn name(&self) -> &PackageName {
        self.0.name()
    }

    fn homes(&self) -> Vec<HomeKey> {
        self.0.homes()
    }

    fn abilities(&self) -> Vec<Box<dyn Ability>> {
        self.0.abilities()
    }

    fn kinds(&self) -> Vec<Box<dyn ActorKind>> {
        self.0.kinds()
    }
}

impl From<PackageRefused> for CoreRefused {
    fn from(why: PackageRefused) -> Self {
        Self::Package(why)
    }
}
