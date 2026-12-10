//! The shape of a package data file (TOML, read once at the edge).
//!
//! Pattern: Data Transfer Object - what a file says, before it becomes objects.

use serde::Deserialize;

use crate::words::{As2Word, HomeWord};

/// Pattern: Data Transfer Object - one package file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PackageData {
    pub(crate) package: String,
    #[serde(default)]
    pub(crate) ability: Vec<AbilityData>,
    #[serde(default)]
    pub(crate) kind: Vec<KindData>,
}

/// Pattern: Data Transfer Object - one `[[ability]]`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AbilityData {
    pub(crate) key: String,
    pub(crate) label: String,
    /// A change of kind never alters it. The floor can make it so; the file can only ask for more.
    #[serde(default)]
    pub(crate) fixed: bool,
}

/// Pattern: Data Transfer Object - one `[[kind]]`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct KindData {
    pub(crate) key: String,
    pub(crate) label: String,
    #[serde(default)]
    pub(crate) extends: Vec<String>,
    pub(crate) home: Option<HomeWord>,
    pub(crate) as2: Option<As2Word>,
    #[serde(default)]
    pub(crate) grant: Vec<String>,
    #[serde(default)]
    pub(crate) never: Vec<String>,
    #[serde(default)]
    pub(crate) tracks: Vec<String>,
}
