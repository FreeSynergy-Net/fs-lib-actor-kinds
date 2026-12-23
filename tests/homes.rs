//! The home rule: a kind lives at a home that a loaded package declares; a package declares only its own module's
//! home (the core: the homes of the floor); a home is declared once.

mod core_sample;

use core_sample::{SHIPPED, core, core_without, k, later, stops};
use fs_kernel_actor_kinds::{HomeKey, KindDirectory};
use fs_lib_actor_kinds::{
    Built, CoreRefused, DataPackage, Package, PackageRefused, Packages, Refusal,
};
use fs_types::contract_name::CheckedName;

fn home(text: &str) -> HomeKey {
    HomeKey::parse(text).expect("sample home")
}

fn kind(key: &str, extends: &str, home: &str) -> String {
    let home = if home.is_empty() {
        String::new()
    } else {
        format!("home = \"{home}\"\n")
    };
    format!(
        "[[kind]]\nkey = \"{key}\"\nlabel = \"x\"\nextends = [\"{extends}\"]\n{home}as2 = \"Service\"\n"
    )
}

fn package(name: &str, module: &str, homes: &[&str], kinds: &str) -> DataPackage {
    let module = if module.is_empty() {
        String::new()
    } else {
        format!("module = \"{module}\"\n")
    };
    let homes = homes
        .iter()
        .map(|one| format!("[[home]]\nkey = \"{one}\"\n"))
        .collect::<Vec<_>>()
        .concat();
    later(&format!("package = \"{name}\"\n{module}{homes}{kinds}"))
}

fn host(packages: &[&DataPackage]) -> Result<Built, PackageRefused> {
    let mut host = Packages::start(&core()).expect("core");
    for one in packages {
        host.add(*one)?;
    }
    Ok(host.build().expect("a country kind never stops the host"))
}

#[test]
fn core_declares_person_group_and_workflow() {
    let built = core_sample::built();
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let declared = core().homes();
    for key in ["person", "group", "workflow"] {
        assert!(declared.contains(&home(key)), "{key}");
    }
}

#[test]
fn a_core_without_a_home_of_the_floor_stops_the_host() {
    let text = core_without("[[home]]\nkey = \"workflow\"\n");
    assert_eq!(
        stops(&text),
        CoreRefused::FloorHomeMissing(home("workflow"))
    );
}

#[test]
fn the_core_may_not_declare_a_home_beyond_the_floor() {
    let text = SHIPPED.replacen(
        "[[home]]\nkey = \"group\"",
        "[[home]]\nkey = \"extra\"\n\n[[home]]\nkey = \"group\"",
        1,
    );
    assert!(
        matches!(stops(&text), CoreRefused::Package(PackageRefused::HomeForeign(h)) if h == home("extra"))
    );
}

#[test]
fn a_package_declares_the_home_of_its_own_module_and_its_kinds_live_there() {
    let de = package("de", "de", &["de"], &kind("de.office", "core.actor", "de"));
    let built = host(&[&de]).expect("taken");
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let found = built.kinds().resolve(&k("de.office")).expect("built");
    assert_eq!(found.home(), Some(home("de")));
}

#[test]
fn a_package_declaring_the_home_person_is_refused_as_foreign() {
    let de = package(
        "de",
        "de",
        &["person"],
        &kind("de.thing", "core.actor", "person"),
    );
    let mut host = Packages::start(&core()).expect("core");
    assert_eq!(
        host.add(&de).err(),
        Some(PackageRefused::HomeForeign(home("person")))
    );
    let nameless = package("fr", "", &["fr"], "");
    assert_eq!(
        host.add(&nameless).err(),
        Some(PackageRefused::HomeForeign(home("fr")))
    );
}

#[test]
fn a_kind_extending_core_human_inherits_person_without_declaring_one() {
    let de = package("de", "de", &[], &kind("de.worker", "core.human", ""));
    let built = host(&[&de]).expect("taken");
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let found = built.kinds().resolve(&k("de.worker")).expect("built");
    assert_eq!(found.home(), Some(HomeKey::person()));
}

#[test]
fn a_kind_with_an_undeclared_home_is_refused_no_home() {
    let de = package("de", "de", &[], &kind("de.lost", "core.actor", "nowhere"));
    let built = host(&[&de]).expect("taken");
    assert!(built.kinds().resolve(&k("de.lost")).is_none());
    let one = built
        .refused()
        .iter()
        .find(|r| r.kind() == &k("de.lost"))
        .expect("listed");
    assert_eq!(one.reasons(), [Refusal::NoHome]);
}

#[test]
fn a_home_is_declared_by_one_package_only() {
    let first = package("de", "de", &["de"], "");
    let second = package("de-again", "de", &["de"], "");
    let mut host = Packages::start(&core()).expect("core");
    host.add(&first).expect("taken");
    assert_eq!(
        host.add(&second).err(),
        Some(PackageRefused::HomeTaken {
            home: home("de"),
            by: first.name().clone()
        })
    );
}

#[test]
fn an_unknown_home_word_is_refused_by_the_key_parse() {
    for bad in ["Person", "no way", "a--b", "-x"] {
        let text = format!("package = \"de\"\n{}", kind("de.bad", "core.actor", bad));
        assert!(
            matches!(
                DataPackage::from_toml(&text),
                Err(PackageRefused::Unreadable(_))
            ),
            "{bad:?}"
        );
    }
}
