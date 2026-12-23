//! The homes that loaded packages declare.
//!
//! Pattern: Registry - a home (the owning module's name) is declared once, by the package that is that module; a kind
//! may only live at a declared home.

use std::collections::BTreeMap;

use fs_kernel_actor_kinds::HomeKey;
use fs_kernel_types::contract_name::CheckedName;

use crate::floor::Floor;
use crate::{Package, PackageName, PackageRefused};

/// Pattern: Registry - every declared home with the package that declared it.
#[derive(Default)]
pub(crate) struct Homes(BTreeMap<HomeKey, PackageName>);

impl Homes {
    /// The homes `package` may declare, checked against what is taken: all or none. A package declares only the home
    /// equal to its own name (its installed identity); the core declares exactly the homes of the floor (not its choice).
    pub(crate) fn admit(
        &self,
        package: &dyn Package,
    ) -> Result<BTreeMap<HomeKey, PackageName>, PackageRefused> {
        let mut new = BTreeMap::new();
        for home in package.homes() {
            if !Self::may_declare(package.name(), &home) {
                return Err(PackageRefused::HomeForeign(home));
            }
            if let Some(by) = self.0.get(&home).or_else(|| new.get(&home)) {
                return Err(PackageRefused::HomeTaken {
                    home,
                    by: by.clone(),
                });
            }
            new.insert(home, package.name().clone());
        }
        Ok(new)
    }

    /// Whether the package of this name is the owner of `home`: the module of its own name, or for the core the homes
    /// of the floor.
    pub(crate) fn may_declare(package: &PackageName, home: &HomeKey) -> bool {
        if package == &PackageName::core() {
            Floor::homes().any(|fixed| &fixed == home)
        } else {
            home.as_str() == package.as_str()
        }
    }

    /// Records homes `admit` allowed.
    pub(crate) fn extend(&mut self, homes: BTreeMap<HomeKey, PackageName>) {
        self.0.extend(homes);
    }

    /// Whether a loaded package declares `home`.
    pub(crate) fn declares(&self, home: &HomeKey) -> bool {
        self.0.contains_key(home)
    }
}
