//! AK-4 review M1, M2, C6: what is human, AI or a machine comes only from the kind that carries it, one of them per
//! kind, whatever the data says; the core comes only through `Packages::start`; the gaps the mutants found.

mod core_sample;

use core_sample::{SHIPPED, a, core, k, later};
use fs_kernel_actor_kinds::{Binding, KindDirectory, KindRulings};
use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CheckedName;
use fs_lib_actor_kinds::{
    CorePackage, CoreRefused, PackageName, PackageRefused, Packages, Refusal,
};

/// A package `de` with the kinds `kinds` (TOML text of `[[kind]]` blocks), taken after the shipped core.
fn host_with(kinds: &str) -> fs_lib_actor_kinds::Built {
    let mut packages = Packages::start(&core()).expect("core");
    packages
        .add(&later(&format!("package = \"de\"\n{kinds}")))
        .expect("taken");
    packages
        .build()
        .expect("a country kind never stops the host")
}

fn kind(key: &str, extends: &str, grant: &str) -> String {
    format!(
        "[[kind]]\nkey = \"{key}\"\nlabel = \"x\"\nextends = [\"{extends}\"]\ngrant = [{grant}]\nas2 = \"Person\"\n"
    )
}

fn refused_as_not_carried(built: &fs_lib_actor_kinds::Built, key: &str) {
    refused_for(built, key, &[Refusal::FixedNotCarried]);
}

fn refused_for(built: &fs_lib_actor_kinds::Built, key: &str, reasons: &[Refusal]) {
    assert!(built.kinds().resolve(&k(key)).is_none(), "{key} was built");
    let one = built
        .refused()
        .iter()
        .find(|r| r.kind() == &k(key))
        .expect(key);
    assert_eq!(one.reasons(), reasons, "{key}");
    assert_eq!(
        built.kinds().has(&k(key), &a("is-human")),
        Answer::Open,
        "{key}"
    );
}

#[test]
fn a_country_kind_below_ai_cannot_be_human() {
    let built = host_with(&kind("de.assistant", "core.ai", "\"is-human\""));
    refused_as_not_carried(&built, "de.assistant");
    assert!(
        built
            .kinds()
            .graph()
            .edges
            .iter()
            .all(|e| e.child != k("de.assistant"))
    );
}

#[test]
fn a_country_kind_not_below_its_carrier_has_no_fixed_ability() {
    let built = host_with(&kind(
        "de.fake",
        "core.person",
        "\"is-human\", \"is-ai\", \"can-be-admin\"",
    ));
    refused_as_not_carried(&built, "de.fake");
    let only_human = host_with(&kind("de.fake", "core.person", "\"is-human\""));
    refused_as_not_carried(&only_human, "de.fake");
}

#[test]
fn a_kind_below_two_carriers_is_refused() {
    let built = host_with(
        "[[kind]]\nkey = \"de.aim\"\nlabel = \"x\"\nextends = [\"core.ai\", \"core.machine\"]\nas2 = \"Service\"\n",
    );
    // The machine says Never to what the AI grants (holds-grants, can-be-member) and the two disagree on the home: the
    // kind cannot be built at all, so it has no fixed ability of any carrier.
    assert!(built.kinds().resolve(&k("de.aim")).is_none());
    let one = built
        .refused()
        .iter()
        .find(|r| r.kind() == &k("de.aim"))
        .expect("listed");
    assert!(
        one.reasons().iter().any(
            |r| matches!(r, Refusal::Conflict { ability, .. } if ability == &a("holds-grants"))
        )
    );
    assert!(
        one.reasons()
            .iter()
            .any(|r| matches!(r, Refusal::HomeUndecided(..)))
    );
    for fixed in ["is-ai", "is-machine"] {
        assert_ne!(built.kinds().has(&k("de.aim"), &a(fixed)), Answer::Yes);
    }
}

#[test]
fn a_kind_below_its_carrier_keeps_it_and_the_refused_kind_does_not_stop_the_host() {
    let text = format!(
        "{}{}",
        kind("de.nurse", "core.human", "\"can-sign\""),
        kind("de.assistant", "core.ai", "\"is-human\"")
    );
    let built = host_with(&text);
    assert_eq!(
        built.kinds().has(&k("de.nurse"), &a("is-human")),
        Answer::Yes
    );
    assert_eq!(built.kinds().has(&k("de.nurse"), &a("is-ai")), Answer::No);
    refused_as_not_carried(&built, "de.assistant");
}

#[test]
fn a_deployment_core_cannot_make_a_core_kind_mixed() {
    let human_ai = SHIPPED.replacen(
        "grant = [\"is-ai\", \"holds-grants\"]",
        "grant = [\"is-ai\", \"holds-grants\", \"is-human\"]",
        1,
    );
    assert_ne!(human_ai, SHIPPED);
    let host = |text: &str| {
        let core = CorePackage::from_toml(text).expect("core");
        Packages::start(&core).expect("started").build()
    };
    assert!(matches!(
        host(&human_ai),
        Err(CoreRefused::FixedMixed(kind)) if kind == k("core.ai")
    ));
    // is-ai on core.person: its descendants would all be AI, and core.person is not the carrier.
    let on_person = SHIPPED.replacen(
        "grant = [\"can-be-member\"]",
        "grant = [\"can-be-member\", \"is-ai\"]",
        1,
    );
    assert_ne!(on_person, SHIPPED);
    assert!(matches!(host(&on_person), Err(CoreRefused::FixedMixed(_))));
}

#[test]
fn a_second_package_named_core_is_refused() {
    let mut packages = Packages::start(&core()).expect("core");
    let squat = later(
        "package = \"core\"\n[[kind]]\nkey = \"core.superuser\"\nlabel = \"x\"\nextends = [\"core.human\"]\ngrant = [\"can-be-admin\"]\n",
    );
    assert!(matches!(
        packages.add(&squat),
        Err(PackageRefused::CoreTwice)
    ));
    let built = packages.build().expect("built");
    assert!(built.kinds().resolve(&k("core.superuser")).is_none());
    assert_eq!(built.refused(), []);
}

#[test]
fn a_core_without_the_ai_kind_stops_the_host() {
    let start = "[[kind]]\nkey = \"core.ai\"";
    let at = SHIPPED.find(start).expect("block");
    let end = SHIPPED[at + 1..].find("[[kind]]").expect("next") + at + 1;
    let without = format!("{}{}", &SHIPPED[..at], &SHIPPED[end..]);
    let core = CorePackage::from_toml(&without).expect("core");
    assert!(matches!(
        Packages::start(&core).expect("started").build(),
        Err(CoreRefused::FloorBroken { kind, .. }) if kind == k("core.ai")
    ));
}

#[test]
fn a_package_may_ask_for_more_fixed_than_the_floor_does() {
    let mut packages = Packages::start(&core()).expect("core");
    packages
        .add(&later(
            "package = \"de\"\n[[ability]]\nkey = \"de-sealed\"\nlabel = \"x\"\nfixed = true\n[[ability]]\nkey = \"de-open\"\nlabel = \"x\"\n",
        ))
        .expect("taken");
    let directory = packages.build().expect("built").into_kinds();
    let binding = |key: &str| directory.ability(&a(key)).expect(key).binding();
    assert_eq!(binding("de-sealed"), Binding::Fixed);
    assert_eq!(binding("de-open"), Binding::Changeable);
}

#[test]
fn a_package_owns_exactly_the_kinds_of_its_name() {
    let (d, de) = (
        PackageName::parse("d").expect("name"),
        PackageName::parse("de").expect("name"),
    );
    assert!(d.owns(&k("d.x")));
    assert!(de.owns(&k("de.x")));
    assert!(!d.owns(&k("de.x")));
    assert!(!de.owns(&k("d.x")));
    assert!(!de.owns(&k("core.de")));
}
