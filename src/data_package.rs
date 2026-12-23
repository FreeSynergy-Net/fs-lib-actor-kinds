//! A package that is a data file.
//!
//! Pattern: Abstract Factory over data - the file is read once, every key is checked once at this edge; from there on
//! only objects.

use fs_kernel_actor_kinds::{Ability, AbilitySays, ActorKind, ActorKindKey, HomeKey, TextKey};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use crate::data::{AbilityData, KindData, PackageData};
use crate::data_ability::DataAbility;
use crate::data_kind::DataKind;
use crate::{Package, PackageName, PackageRefused};

/// Pattern: Abstract Factory - a package read from TOML: abilities, kinds, nothing else. A country package that also
/// needs rule objects wraps this one or implements [`Package`] itself.
#[derive(Clone)]
pub struct DataPackage {
    name: PackageName,
    module: Option<HomeKey>,
    homes: Vec<HomeKey>,
    abilities: Vec<DataAbility>,
    kinds: Vec<DataKind>,
}

impl DataPackage {
    /// Reads a package file.
    ///
    /// # Errors
    /// [`PackageRefused::Unreadable`]: not the TOML of a package, or a key of it is not a well-formed key.
    pub fn from_toml(text: &str) -> Result<Self, PackageRefused> {
        let data: PackageData =
            toml::from_str(text).map_err(|why| PackageRefused::Unreadable(why.to_string()))?;
        let name = key(&data.package, PackageName::parse)?;
        let module = data
            .module
            .as_deref()
            .map(|text| key(text, HomeKey::parse))
            .transpose()?;
        let homes = data
            .home
            .iter()
            .map(|one| key(&one.key, HomeKey::parse))
            .collect::<Result<_, _>>()?;
        let abilities = data.ability.iter().map(ability).collect::<Result<_, _>>()?;
        let kinds = data.kind.iter().map(kind).collect::<Result<_, _>>()?;
        Ok(Self {
            name,
            module,
            homes,
            abilities,
            kinds,
        })
    }
}

/// A text of the file as a checked key; a bad one names itself.
fn key<T>(text: &str, parse: fn(&str) -> Result<T, TypeProblem>) -> Result<T, PackageRefused> {
    parse(text).map_err(|why| PackageRefused::Unreadable(format!("{text}: {why:?}")))
}

fn keys<T>(
    texts: &[String],
    parse: fn(&str) -> Result<T, TypeProblem>,
) -> Result<Vec<T>, PackageRefused> {
    texts.iter().map(|text| key(text, parse)).collect()
}

fn ability(data: &AbilityData) -> Result<DataAbility, PackageRefused> {
    Ok(DataAbility {
        key: key(&data.key, fs_kernel_actor_kinds::AbilityKey::parse)?,
        label: key(&data.label, TextKey::parse)?,
        asks_fixed: data.fixed,
    })
}

fn kind(data: &KindData) -> Result<DataKind, PackageRefused> {
    let grants = keys(&data.grant, fs_kernel_actor_kinds::AbilityKey::parse)?;
    let nevers = keys(&data.never, fs_kernel_actor_kinds::AbilityKey::parse)?;
    Ok(DataKind {
        key: key(&data.key, ActorKindKey::parse)?,
        label: key(&data.label, TextKey::parse)?,
        extends: keys(&data.extends, ActorKindKey::parse)?,
        home: data
            .home
            .as_deref()
            .map(|text| key(text, HomeKey::parse))
            .transpose()?,
        as2: data.as2.map(Into::into),
        says: grants
            .into_iter()
            .map(AbilitySays::grant)
            .chain(nevers.into_iter().map(AbilitySays::never))
            .collect(),
        tracks: keys(&data.tracks, fs_kernel_actor_kinds::TrackKey::parse)?,
    })
}

impl Package for DataPackage {
    fn name(&self) -> &PackageName {
        &self.name
    }

    fn module(&self) -> Option<HomeKey> {
        self.module.clone()
    }

    fn homes(&self) -> Vec<HomeKey> {
        self.homes.clone()
    }

    fn abilities(&self) -> Vec<Box<dyn Ability>> {
        self.abilities
            .iter()
            .map(|one| Box::new(one.clone()) as Box<dyn Ability>)
            .collect()
    }

    fn kinds(&self) -> Vec<Box<dyn ActorKind>> {
        self.kinds
            .iter()
            .map(|one| Box::new(one.clone()) as Box<dyn ActorKind>)
            .collect()
    }
}
