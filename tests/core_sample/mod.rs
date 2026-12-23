//! The sample helpers of the core tests: the shipped core, short keys, and what a broken core does to the host.

#![allow(dead_code)] // each test file uses its own part

use fs_kernel_actor_kinds::{AbilityKey, ActorKindKey};
use fs_kernel_types::contract_name::CheckedName;
use fs_lib_actor_kinds::{Built, CorePackage, CoreRefused, DataPackage, PackageName, Packages};

pub const SHIPPED: &str = include_str!("../../data/core.toml");

pub fn k(text: &str) -> ActorKindKey {
    ActorKindKey::parse(text).expect("sample key")
}

pub fn a(text: &str) -> AbilityKey {
    AbilityKey::parse(text).expect("sample key")
}

pub fn core() -> CorePackage {
    CorePackage::shipped().expect("shipped core")
}

pub fn built() -> Built {
    Packages::start(&core())
        .expect("core")
        .build()
        .expect("built")
}

/// A package whose installed identity is the name its own file gives (the loader's job in a real host).
pub fn later(text: &str) -> DataPackage {
    let name = text
        .lines()
        .find_map(|line| line.strip_prefix("package = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("a package line");
    DataPackage::parse(PackageName::parse(name).expect("name"), text).expect("sample package")
}

pub fn core_without(text: &str) -> String {
    assert!(SHIPPED.contains(text), "{text}");
    SHIPPED.replacen(text, "", 1)
}

pub fn stops(text: &str) -> CoreRefused {
    match CorePackage::from_toml(text) {
        Err(refused) => refused,
        Ok(core) => match Packages::start(&core) {
            Err(refused) => refused,
            Ok(packages) => packages.build().expect_err("the host must stop"),
        },
    }
}
