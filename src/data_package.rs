//! A package that is a data file.
//!
//! Pattern: Abstract Factory over data - the file is read once, every key is checked once at this edge; from there on
//! only objects.

use fs_kernel_actor_kinds::{Ability, AbilitySays, ActorKind, ActorKindKey, HomeKey, TextKey};
use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::data::{AbilityData, KindData, PackageData};
use crate::data_ability::DataAbility;
use crate::data_kind::DataKind;
use crate::{Package, PackageName, PackageRefused};

/// Pattern: Abstract Factory - a package read from TOML: abilities, kinds, nothing else. A country package that also
/// needs rule objects wraps this one or implements [`Package`] itself.
#[derive(Clone)]
pub struct DataPackage {
    name: PackageName,
    homes: Vec<HomeKey>,
    abilities: Vec<DataAbility>,
    kinds: Vec<DataKind>,
}

impl DataPackage {
    /// Reads the package file of the package the installer recorded as `installed`. The identity comes from the
    /// installer or catalog (signed where a signed entry exists), never from a word the file says about itself; the
    /// package's name, and so the one home it may declare, is `installed`.
    ///
    /// # Errors
    /// [`PackageRefused::Unreadable`]: not the TOML of a package, or a key of it is not a well-formed key.
    /// [`PackageRefused::NameMismatch`]: the file says it is another package than the installed one.
    pub fn parse(installed: PackageName, text: &str) -> Result<Self, PackageRefused> {
        let package = Self::from_file(text)?;
        if package.name == installed {
            Ok(package)
        } else {
            Err(PackageRefused::NameMismatch {
                installed,
                file: package.name,
            })
        }
    }

    /// Reads a file whose identity is the file's own word: only for what ships inside this library (the core).
    pub(crate) fn from_file(text: &str) -> Result<Self, PackageRefused> {
        let data: PackageData =
            toml::from_str(text).map_err(|why| PackageRefused::Unreadable(why.to_string()))?;
        let name = key(&data.package, PackageName::parse)?;
        let homes = data
            .home
            .iter()
            .map(|one| key(&one.key, HomeKey::parse))
            .collect::<Result<_, _>>()?;
        let abilities = data.ability.iter().map(ability).collect::<Result<_, _>>()?;
        let kinds = data.kind.iter().map(kind).collect::<Result<_, _>>()?;
        Ok(Self {
            name,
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
