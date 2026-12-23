//! The host's way to take packages: the core first, then any others.
//!
//! Pattern: Builder with a required first step - `Packages` cannot be made except by [`Packages::start`], so no country
//! package is ever registered before the core, and a refused core leaves nothing to go on with.
//!
//! ```compile_fail
//! // there is no way to make `Packages` without the core
//! let _ = fs_lib_actor_kinds::Packages::default();
//! ```

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_actor_kinds::{AbilityKey, ActorKindKey, HomeKey, KindDirectory, KindRulings};
use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CheckedName;

use crate::floor::Floor;
use crate::homes::Homes;
use crate::machine_floor::MachineFloor;
use crate::{
    Built, CorePackage, CoreRefused, KindRefused, KindRegistry, Package, PackageName,
    PackageRefused, Refusal,
};

/// Pattern: Value Object - the home a kind names itself, with the package it came from and the parents it extends.
struct OwnHome {
    package: PackageName,
    home: HomeKey,
    parents: Vec<ActorKindKey>,
}

/// Pattern: Builder - the registry with the packages taken so far. Every ability and kind key belongs to the package
/// that first brought it.
pub struct Packages {
    registry: KindRegistry,
    abilities: BTreeMap<AbilityKey, PackageName>,
    kinds: BTreeMap<ActorKindKey, PackageName>,
    homes: Homes,
    names: BTreeSet<PackageName>,
    own_homes: BTreeMap<ActorKindKey, OwnHome>,
    core_kinds: Vec<ActorKindKey>,
}

impl Packages {
    /// Takes the core package, the first of all.
    ///
    /// # Errors
    /// [`CoreRefused`]: the core could not be registered, or does not declare the fixed abilities. The host must stop.
    pub fn start(core: &CorePackage) -> Result<Self, CoreRefused> {
        let declared: Vec<AbilityKey> = core
            .abilities()
            .iter()
            .filter(|one| one.binding() == fs_kernel_actor_kinds::Binding::Fixed)
            .map(|one| one.ability_key().clone())
            .collect();
        if let Some(missing) = Floor::abilities().find(|fixed| !declared.contains(fixed)) {
            return Err(CoreRefused::FixedAbilityMissing(missing));
        }
        let mut packages = Self {
            registry: KindRegistry::new(),
            abilities: BTreeMap::new(),
            kinds: BTreeMap::new(),
            homes: Homes::default(),
            names: BTreeSet::new(),
            own_homes: BTreeMap::new(),
            core_kinds: core
                .kinds()
                .iter()
                .map(|one| one.kind_key().clone())
                .collect(),
        };
        packages.take(core).map_err(CoreRefused::Package)?;
        if let Some(missing) = Floor::homes().find(|fixed| !packages.homes.declares(fixed)) {
            return Err(CoreRefused::FloorHomeMissing(missing));
        }
        Ok(packages)
    }

    /// Takes one more package. All of it or none: a refusal registers nothing of it.
    ///
    /// # Errors
    /// [`PackageRefused`]: it is named `core` (the core comes only through [`Packages::start`]), a key is taken (the first package keeps it, so nothing can override a fixed ability), a
    /// kind is outside the package's namespace, a key does not match its object, it declares a home that is not its
    /// own module, or a home that is taken.
    pub fn add(&mut self, package: &dyn Package) -> Result<&mut Self, PackageRefused> {
        if package.name() == &PackageName::core() {
            return Err(PackageRefused::CoreTwice);
        }
        self.take(package)?;
        Ok(self)
    }

    /// Registers `package` whatever its name: the one path of the core and of `add`.
    fn take(&mut self, package: &dyn Package) -> Result<(), PackageRefused> {
        let (abilities, kinds) = (package.abilities(), package.kinds());
        let mut new_abilities = BTreeMap::new();
        for one in &abilities {
            let key = one.ability_key();
            if one.key() != key.as_str() {
                return Err(PackageRefused::AbilityKeyMismatch(key.clone()));
            }
            let held = self.abilities.get(key).or_else(|| new_abilities.get(key));
            if let Some(by) = held {
                return Err(PackageRefused::AbilityTaken {
                    ability: key.clone(),
                    by: by.clone(),
                });
            }
            new_abilities.insert(key.clone(), package.name().clone());
        }
        if self.names.contains(package.name()) {
            return Err(PackageRefused::PackageTaken(package.name().clone()));
        }
        let new_homes = self.homes.admit(package)?;
        let mut new_kinds = BTreeMap::new();
        let mut new_own = BTreeMap::new();
        for one in &kinds {
            let key = one.kind_key();
            if one.key() != key.as_str() {
                return Err(PackageRefused::KindKeyMismatch(key.clone()));
            }
            if !package.name().owns(key) {
                return Err(PackageRefused::OutsideNamespace(key.clone()));
            }
            let held = self.kinds.get(key).or_else(|| new_kinds.get(key));
            if let Some(by) = held {
                return Err(PackageRefused::KindTaken {
                    kind: key.clone(),
                    by: by.clone(),
                });
            }
            new_kinds.insert(key.clone(), package.name().clone());
            if let Some(home) = one.home() {
                new_own.insert(
                    key.clone(),
                    OwnHome {
                        package: package.name().clone(),
                        home,
                        parents: one.extends().to_vec(),
                    },
                );
            }
        }
        // Every key was checked above, so the registry takes all of them.
        for one in abilities {
            self.registry
                .register_ability(one)
                .map_err(|why| PackageRefused::Unreadable(why.to_string()))?;
        }
        for one in kinds {
            self.registry
                .register(one)
                .map_err(|why| PackageRefused::Unreadable(why.to_string()))?;
        }
        self.abilities.extend(new_abilities);
        self.kinds.extend(new_kinds);
        self.homes.extend(new_homes);
        self.own_homes.extend(new_own);
        self.names.insert(package.name().clone());
        Ok(())
    }

    /// Builds the kinds. A kind of a country package that cannot be built is only listed; a core kind that cannot be
    /// built, or a core kind that lost its fixed ability, is fatal.
    ///
    /// # Errors
    /// [`CoreRefused`]: the host must stop.
    pub fn build(self) -> Result<Built, CoreRefused> {
        let mut built = self.registry.build();
        // A refused kind is listed whatever the reason, so a core kind that is not built is among them.
        if let Some(one) = built
            .refused()
            .iter()
            .find(|one| self.core_kinds.contains(one.kind()))
        {
            return Err(CoreRefused::KindRefused(one.clone()));
        }
        for (kind, ability) in Floor::carried() {
            if built.kinds().has(&kind, &ability) != Answer::Yes {
                return Err(CoreRefused::FloorBroken { kind, ability });
            }
        }
        // A kind has a fixed ability only as, or below, its carrier, and never two of them; a machine or an AI never
        // acts in person, a machine never holds grants. A core kind that breaks it stops the host; a kind of a
        // country is refused and listed.
        let mut broken: BTreeMap<ActorKindKey, Vec<Refusal>> = BTreeMap::new();
        for key in built.kinds().graph().nodes {
            let Some(one) = built.kinds().resolve(&key) else {
                continue;
            };
            let mut reasons = Vec::new();
            // A kind lives only at a home that a loaded package declares (fail closed); the top kind has none.
            if one.home().is_some_and(|home| !self.homes.declares(&home)) {
                reasons.push(Refusal::NoHome);
            } else if let Some(own) = self.own_homes.get(&key) {
                // A kind with no homed parent may name only its own package's home.
                let homed = own.parents.iter().any(|parent| {
                    built
                        .kinds()
                        .resolve(parent)
                        .is_some_and(|p| p.home().is_some())
                });
                if !homed && !Homes::may_declare(&own.package, &own.home) {
                    reasons.push(Refusal::HomeNotOwn(own.home.clone()));
                }
            }
            if !Floor::kept_by(one) {
                reasons.push(Refusal::FixedNotCarried);
            }
            reasons.extend(MachineFloor::broken_by(one));
            if !reasons.is_empty() {
                broken.insert(key, reasons);
            }
        }
        if let Some((core, reasons)) = broken.iter().find(|(key, _)| self.core_kinds.contains(key))
        {
            return Err(if reasons.contains(&Refusal::FixedNotCarried) {
                CoreRefused::FixedMixed(core.clone())
            } else {
                CoreRefused::KindRefused(KindRefused::new(core.clone(), reasons.clone()))
            });
        }
        built.refuse(broken);
        Ok(built)
    }
}
