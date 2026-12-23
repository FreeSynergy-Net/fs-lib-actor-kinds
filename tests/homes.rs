//! The home rule: a kind lives at a home that a loaded package declares; a package declares only its own module's
//! home (the core: the homes of the floor); a home is declared once.

mod core_sample;

use core_sample::{SHIPPED, core, core_without, k, later, stops};
use fs_kernel_actor_kinds::{HomeKey, KindDirectory};
use fs_kernel_types::contract_name::CheckedName;
use fs_lib_actor_kinds::{
    Built, CoreRefused, DataPackage, Package, PackageName, PackageRefused, Packages, Refusal,
};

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

fn package(name: &str, homes: &[&str], kinds: &str) -> DataPackage {
    let homes = homes
        .iter()
        .map(|one| format!("[[home]]\nkey = \"{one}\"\n"))
        .collect::<Vec<_>>()
        .concat();
    later(&format!("package = \"{name}\"\n{homes}{kinds}"))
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
    let de = package("de", &["de"], &kind("de.office", "core.actor", "de"));
    let built = host(&[&de]).expect("taken");
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let found = built.kinds().resolve(&k("de.office")).expect("built");
    assert_eq!(found.home(), Some(home("de")));
}

#[test]
fn a_package_declaring_the_home_person_is_refused_as_foreign() {
    let de = package("de", &["person"], &kind("de.thing", "core.actor", "person"));
    let mut host = Packages::start(&core()).expect("core");
    assert_eq!(
        host.add(&de).err(),
        Some(PackageRefused::HomeForeign(home("person")))
    );
    // Squatting: the package `evil` cannot take the home `message` of another module.
    let evil = package("evil", &["message"], "");
    assert_eq!(
        host.add(&evil).err(),
        Some(PackageRefused::HomeForeign(home("message")))
    );
}

#[test]
fn a_kind_extending_core_human_inherits_person_without_declaring_one() {
    let de = package("de", &[], &kind("de.worker", "core.human", ""));
    let built = host(&[&de]).expect("taken");
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let found = built.kinds().resolve(&k("de.worker")).expect("built");
    assert_eq!(found.home(), Some(HomeKey::person()));
}

#[test]
fn a_kind_with_an_undeclared_home_is_refused_no_home() {
    let de = package("de", &[], &kind("de.lost", "core.actor", "nowhere"));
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
fn a_home_is_declared_once_and_a_package_name_is_taken_once() {
    let twice = package("de", &["de", "de"], "");
    let mut host = Packages::start(&core()).expect("core");
    assert_eq!(
        host.add(&twice).err(),
        Some(PackageRefused::HomeTaken {
            home: home("de"),
            by: twice.name().clone()
        })
    );
    let first = package("de", &["de"], "");
    host.add(&first).expect("taken");
    let again = package("de", &[], "");
    assert_eq!(
        host.add(&again).err(),
        Some(PackageRefused::PackageTaken(first.name().clone()))
    );
}

#[test]
fn a_file_that_names_another_package_than_the_installed_one_is_refused() {
    let installed = PackageName::parse("evil").expect("name");
    let text = "package = \"message\"\n[[home]]\nkey = \"message\"\n";
    assert_eq!(
        DataPackage::parse(installed, text).err(),
        Some(PackageRefused::NameMismatch {
            installed: PackageName::parse("evil").expect("name"),
            file: PackageName::parse("message").expect("name")
        })
    );
}

#[test]
fn a_kind_below_homed_parents_lives_where_they_live() {
    // A child of the machine naming `person`, a child of the person naming its own module: both refused.
    let de = package(
        "de",
        &["de"],
        &format!(
            "{}{}{}",
            kind("de.run", "core.machine", "person"),
            kind("de.clerk", "core.person", "de"),
            kind("de.same", "core.person", "person"),
        ),
    );
    let built = host(&[&de]).expect("taken");
    for key in ["de.run", "de.clerk"] {
        assert!(built.kinds().resolve(&k(key)).is_none(), "{key}");
    }
    let reasons = |key: &str| {
        built
            .refused()
            .iter()
            .find(|r| r.kind() == &k(key))
            .expect(key)
            .reasons()
            .to_vec()
    };
    assert_eq!(
        reasons("de.run"),
        [Refusal::HomeOverridesParent(home("person"))]
    );
    assert_eq!(
        reasons("de.clerk"),
        [Refusal::HomeOverridesParent(home("de"))]
    );
    // Naming the home it inherits anyway stays accepted.
    assert_eq!(
        built.kinds().resolve(&k("de.same")).expect("built").home(),
        Some(HomeKey::person())
    );
}

#[test]
fn a_kind_without_a_homed_parent_names_only_its_own_packages_home() {
    let de = package(
        "de",
        &["de"],
        &format!(
            "{}{}",
            kind("de.office", "core.actor", "de"),
            kind("de.stolen", "core.actor", "person"),
        ),
    );
    let built = host(&[&de]).expect("taken");
    assert!(built.kinds().resolve(&k("de.office")).is_some());
    assert!(built.kinds().resolve(&k("de.stolen")).is_none());
    let one = built
        .refused()
        .iter()
        .find(|r| r.kind() == &k("de.stolen"))
        .expect("listed");
    assert_eq!(one.reasons(), [Refusal::HomeNotOwn(home("person"))]);
}

#[test]
fn an_unknown_home_word_is_refused_by_the_key_parse() {
    for bad in ["Person", "no way", "a--b", "-x"] {
        let text = format!("package = \"de\"\n{}", kind("de.bad", "core.actor", bad));
        assert!(
            matches!(
                DataPackage::parse(PackageName::parse("de").expect("name"), &text),
                Err(PackageRefused::Unreadable(_))
            ),
            "{bad:?}"
        );
    }
}
