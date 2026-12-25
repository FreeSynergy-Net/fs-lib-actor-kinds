//! AK-4: the package `core`. Cut tests 7, 8 and 12 on the real core kinds, and the floor: a refused core stops the host,
//! the fixed abilities cannot be overridden or dropped. Test 9 (a bot asks for a change of kind) is the door's matter, not
//! this layer's: `KindRulings::change` rules only what the kinds allow.

mod common;
mod core_sample;

use common::Someone;
use fs_kernel_actor_kinds::{
    ActorFilter, ActorKindKey, As2Actor, Binding, HomeKey, KindDirectory, KindRulings, Missing,
};
use fs_kernel_decision::{Answer, Ruling};
use fs_kernel_types::contract_name::CheckedName;
use fs_lib_actor_kinds::{CorePackage, KindRegistry, Packages};

use core_sample::{SHIPPED, a, built, k};

#[test]
fn core_has_the_kinds_of_the_cut_with_home_and_as2_type() {
    let built = built();
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let directory = built.kinds();
    let table = [
        (
            "core.person",
            HomeKey::person(),
            As2Actor::Person,
            vec!["core.actor"],
        ),
        (
            "core.human",
            HomeKey::person(),
            As2Actor::Person,
            vec!["core.person", "core.actor"],
        ),
        (
            "core.ai",
            HomeKey::person(),
            As2Actor::Application,
            vec!["core.person", "core.actor"],
        ),
        (
            "core.machine",
            HomeKey::parse("workflow").expect("home"),
            As2Actor::Service,
            vec!["core.actor"],
        ),
        (
            "core.profile",
            HomeKey::person(),
            As2Actor::Person,
            vec!["core.person", "core.actor"],
        ),
        (
            "core.group",
            HomeKey::group(),
            As2Actor::Group,
            vec!["core.actor"],
        ),
        (
            "core.legal-person",
            HomeKey::group(),
            As2Actor::Organization,
            vec!["core.person", "core.actor", "core.group"],
        ),
    ];
    for (name, home, as2, ancestors) in table {
        let found = directory.resolve(&k(name)).expect(name);
        assert_eq!(found.home(), Some(home), "{name}");
        assert_eq!(found.as2_type(), Some(as2), "{name}");
        assert_eq!(
            found.ancestors(),
            ancestors.iter().map(|s| k(s)).collect::<Vec<_>>(),
            "{name}"
        );
    }
    assert!(directory.resolve(&ActorKindKey::top()).is_some());
    assert_eq!(directory.graph().nodes.len(), 13);
}

#[test]
fn abilities_of_each_core_kind() {
    let directory = built().into_kinds();
    let yes = [
        ("core.human", "is-human"),
        ("core.human", "can-log-in"),
        ("core.human", "can-be-admin"),
        ("core.human", "can-be-member"),
        ("core.ai", "is-ai"),
        ("core.machine", "is-machine"),
        ("core.profile", "written-down"),
        ("core.group", "has-members"),
        ("core.legal-person", "legal-capacity"),
        ("core.legal-person", "has-members"),
        ("core.legal-person", "can-be-member"),
    ];
    for (kind, ability) in yes {
        assert_eq!(
            directory.has(&k(kind), &a(ability)),
            Answer::Yes,
            "{kind} {ability}"
        );
    }
    let no = [
        ("core.ai", "can-be-admin"),
        ("core.ai", "can-sign"),
        ("core.ai", "can-own"),
        ("core.machine", "can-be-admin"),
        ("core.machine", "can-sign"),
        ("core.profile", "can-log-in"),
        ("core.human", "is-ai"),
        ("core.group", "can-sign"),
    ];
    for (kind, ability) in no {
        assert_eq!(
            directory.has(&k(kind), &a(ability)),
            Answer::No,
            "{kind} {ability}"
        );
    }
}

#[test]
fn test_7_a_signer_is_not_an_ai_or_a_machine() {
    let directory = built().into_kinds();
    let signer = ActorFilter::default().needing(a("can-sign"));
    for (kind, fits) in [
        ("core.human", Answer::Yes),
        ("core.legal-person", Answer::Yes),
        ("core.ai", Answer::No),
        ("core.machine", Answer::No),
        ("core.profile", Answer::No),
        ("core.group", Answer::No),
    ] {
        assert_eq!(directory.matches(&k(kind), &signer), fits, "{kind}");
    }
}

#[test]
fn the_fixed_abilities_are_fixed_even_if_the_file_does_not_say_so() {
    let plain = SHIPPED.replace("fixed = true\n", "");
    assert!(!plain.contains("fixed = true"));
    let packages =
        Packages::start(&CorePackage::from_toml(&plain).expect("core")).expect("started");
    let directory = packages.build().expect("built").into_kinds();
    for fixed in ["is-human", "is-ai", "is-machine"] {
        let found = directory.ability(&a(fixed)).expect(fixed);
        assert_eq!(found.binding(), Binding::Fixed, "{fixed}");
    }
    for changeable in ["can-sign", "can-be-admin", "has-members", "written-down"] {
        let found = directory.ability(&a(changeable)).expect(changeable);
        assert_eq!(found.binding(), Binding::Changeable, "{changeable}");
    }
}

#[test]
fn test_8_no_change_gives_or_takes_what_an_actor_is() {
    let directory = built().into_kinds();
    for (from, to) in [
        ("core.ai", "core.human"),
        ("core.human", "core.ai"),
        ("core.machine", "core.human"),
        ("core.ai", "core.person"),
        ("core.person", "core.human"),
        ("core.ai", "core.machine"),
    ] {
        let Ruling::No(lacking) = directory.change(&Someone(k(from)), &k(to)) else {
            panic!("{from} -> {to} was not refused");
        };
        assert!(
            lacking.iter().any(|m| m.code() == &Missing::FIXED_ABILITY),
            "{from} -> {to}"
        );
    }
    let profile_to_person = directory.change(&Someone(k("core.profile")), &k("core.person"));
    assert!(
        matches!(profile_to_person, Ruling::Yes(_)),
        "{profile_to_person:?}"
    );
}

#[test]
fn test_12_without_the_package_the_answer_is_open_never_no() {
    let nothing = KindRegistry::new().build().into_kinds();
    assert_eq!(nothing.has(&k("core.ai"), &a("is-ai")), Answer::Open);
    assert_eq!(
        nothing.has(&k("core.human"), &a("can-be-admin")),
        Answer::Open
    );
    assert_eq!(
        nothing.matches(&k("core.ai"), &ActorFilter::default()),
        Answer::Open
    );
    // A kind of a country that is not installed is just as unknown; the core kinds still answer.
    let directory = built().into_kinds();
    assert_eq!(directory.has(&k("de.verein"), &a("can-sign")), Answer::Open);
    assert_eq!(directory.has(&k("core.ai"), &a("is-ai")), Answer::Yes);
}
