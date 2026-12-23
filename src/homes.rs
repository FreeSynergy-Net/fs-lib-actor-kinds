//! The homes that loaded packages declare.
//!
//! Pattern: Registry - a home (the owning module's name) is declared once, by the package that is that module; a kind
//! may only live at a declared home.

use std::collections::BTreeMap;

use fs_kernel_actor_kinds::HomeKey;

use crate::floor::Floor;
use crate::{Package, PackageName, PackageRefused};

/// Pattern: Registry - every declared home with the package that declared it.
#[derive(Default)]
pub(crate) struct Homes(BTreeMap<HomeKey, PackageName>);

impl Homes {
    /// The homes `package` may declare, checked against what is taken: all or none. A package declares only the home
    /// equal to its own module; the core declares exactly the homes of the floor (not its choice).
    pub(crate) fn admit(
        &self,
        package: &dyn Package,
    ) -> Result<BTreeMap<HomeKey, PackageName>, PackageRefused> {
        let core = package.name() == &PackageName::core();
        let module = package.module();
        let mut new = BTreeMap::new();
        for home in package.homes() {
            let allowed = if core {
                Floor::homes().any(|fixed| fixed == home)
            } else {
                module.as_ref() == Some(&home)
            };
            if !allowed {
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

    /// Records homes `admit` allowed.
    pub(crate) fn extend(&mut self, homes: BTreeMap<HomeKey, PackageName>) {
        self.0.extend(homes);
    }

    /// Whether a loaded package declares `home`.
    pub(crate) fn declares(&self, home: &HomeKey) -> bool {
        self.0.contains_key(home)
    }
}
