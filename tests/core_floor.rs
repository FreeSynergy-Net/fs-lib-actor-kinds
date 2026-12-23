//! AK-4: a refused core stops the host; a later package cannot override the core. See `core.rs` for the kinds.

mod core_sample;

use core_sample::{SHIPPED, a, core, core_without, k, later, stops};
use fs_kernel_actor_kinds::{Binding, KindDirectory, KindRulings};
use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CheckedName;
use fs_lib_actor_kinds::{CoreRefused, PackageName, PackageRefused, Packages, Refusal};

#[test]
fn a_refused_core_stops_the_host() {
    assert!(matches!(
        stops(&core_without("[[ability]]\nkey = \"is-ai\"\nlabel = \"ability.is-ai\"\nfixed = true\n")),
        CoreRefused::FixedAbilityMissing(missing) if missing == a("is-ai")
    ));
    assert!(matches!(
        stops(&format!(
            "{SHIPPED}\n[[ability]]\nkey = \"can-sign\"\nlabel = \"ability.again\"\n"
        )),
        CoreRefused::Package(PackageRefused::AbilityTaken { .. })
    ));
    assert!(matches!(
        stops(&format!(
            "{SHIPPED}\n[[kind]]\nkey = \"other.thing\"\nlabel = \"x\"\nextends = [\"core.actor\"]\nhome = \"person\"\nas2 = \"Person\"\n"
        )),
        CoreRefused::Package(PackageRefused::OutsideNamespace(_))
    ));
    assert!(matches!(
        stops("package = \"core\"\nnot toml at all ["),
        CoreRefused::Package(PackageRefused::Unreadable(_))
    ));
    assert!(matches!(
        stops(&SHIPPED.replacen("package = \"core\"", "package = \"de\"", 1)),
        CoreRefused::NotCore(name) if name == PackageName::parse("de").expect("name")
    ));
}

#[test]
fn a_core_kind_that_cannot_be_built_or_lost_its_fixed_ability_stops_the_host() {
    let broken = SHIPPED.replacen(
        "extends = [\"core.person\"]\ngrant = [\"is-human\"",
        "extends = [\"core.nobody\"]\ngrant = [\"is-human\"",
        1,
    );
    assert_ne!(broken, SHIPPED);
    match stops(&broken) {
        CoreRefused::KindRefused(refused) => {
            assert_eq!(refused.kind(), &k("core.human"));
            assert!(
                refused
                    .reasons()
                    .contains(&Refusal::UnknownParent(k("core.nobody")))
            );
        }
        other => panic!("{other}"),
    }
    let dropped = SHIPPED.replacen("grant = [\"is-ai\", \"holds-grants\"]", "grant = []", 1);
    assert!(matches!(
        stops(&dropped),
        CoreRefused::FloorBroken { kind, ability } if kind == k("core.ai") && ability == a("is-ai")
    ));
}

#[test]
fn a_later_package_cannot_override_a_fixed_ability_or_a_core_kind() {
    let mut packages = Packages::start(&core()).expect("core");
    let overriding = later(
        "package = \"de\"\n[[ability]]\nkey = \"is-ai\"\nlabel = \"ability.mine\"\n[[ability]]\nkey = \"de-extra\"\nlabel = \"ability.extra\"\n",
    );
    match packages.add(&overriding) {
        Err(PackageRefused::AbilityTaken { ability, by }) => {
            assert_eq!(ability, a("is-ai"));
            assert_eq!(by, PackageName::core());
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
    let squat = later("package = \"de\"\n[[kind]]\nkey = \"core.ai\"\nlabel = \"x\"\n");
    assert!(matches!(
        packages.add(&squat),
        Err(PackageRefused::OutsideNamespace(_))
    ));
    let one = later(
        "package = \"de\"\n[[kind]]\nkey = \"de.one\"\nlabel = \"x\"\nextends = [\"core.group\"]\n",
    );
    packages.add(&one).expect("taken");
    let twice = one.clone();
    assert!(matches!(
        packages.add(&twice),
        Err(PackageRefused::PackageTaken(_))
    ));

    // Nothing of the refused package was taken: `de-extra` is unknown, `is-ai` is still fixed.
    let directory = packages.build().expect("built").into_kinds();
    assert!(directory.ability(&a("de-extra")).is_none());
    assert_eq!(
        directory.ability(&a("is-ai")).expect("core").binding(),
        Binding::Fixed
    );
}

#[test]
fn a_later_kind_cannot_give_back_what_a_core_kind_never_has() {
    let mut packages = Packages::start(&core()).expect("core");
    let sneaky = later(
        "package = \"de\"\n[[kind]]\nkey = \"de.bot\"\nlabel = \"x\"\nextends = [\"core.ai\"]\ngrant = [\"can-be-admin\"]\n\
         [[kind]]\nkey = \"de.fine\"\nlabel = \"x\"\nextends = [\"core.ai\"]\ngrant = [\"can-be-member\"]\n",
    );
    packages.add(&sneaky).expect("registered");
    let built = packages
        .build()
        .expect("a later kind is only listed, the host runs");
    let refused = built
        .refused()
        .iter()
        .find(|r| r.kind() == &k("de.bot"))
        .expect("refused");
    assert!(
        matches!(refused.reasons(), [Refusal::Conflict { ability, .. }] if ability == &a("can-be-admin"))
    );
    assert!(built.kinds().resolve(&k("de.bot")).is_none());
    assert_eq!(
        built.kinds().has(&k("de.bot"), &a("can-be-admin")),
        Answer::Open
    );
    assert_eq!(built.kinds().has(&k("de.fine"), &a("is-ai")), Answer::Yes);
    assert_eq!(
        built.kinds().has(&k("de.fine"), &a("can-be-admin")),
        Answer::No
    );
}

#[test]
fn the_core_is_taken_first_and_a_package_is_all_or_nothing() {
    // The key of a kind is its package's namespace.
    assert!(PackageName::core().owns(&k("core.ai")));
    assert!(!PackageName::core().owns(&k("de.verein")));
    assert!(PackageName::parse("Core").is_err());
    assert!(PackageName::parse("").is_err());
    let mut packages = Packages::start(&core()).expect("core");
    let half = later(
        "package = \"de\"\n[[kind]]\nkey = \"de.ok\"\nlabel = \"x\"\nextends = [\"core.group\"]\n[[kind]]\nkey = \"core.evil\"\nlabel = \"x\"\n",
    );
    assert!(packages.add(&half).is_err());
    let built = packages.build().expect("built");
    assert!(built.kinds().resolve(&k("de.ok")).is_none());
    assert_eq!(built.refused(), []);
}
