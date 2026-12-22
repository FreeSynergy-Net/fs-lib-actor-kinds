//! AK-4 security floor: a machine or an AI never acts in person, a machine never holds grants; a package may say
//! Never to more, never Grant these.

mod core_sample;

use core_sample::{SHIPPED, a, core, k, later};
use fs_kernel_actor_kinds::{Binding, KindDirectory, KindRulings};
use fs_kernel_decision::Answer;
use fs_lib_actor_kinds::{Built, CoreRefused, Packages, Refusal};

fn host_with(kinds: &str) -> Built {
    let mut packages = Packages::start(&core()).expect("core");
    packages
        .add(&later(&format!("package = \"de\"\n{kinds}")))
        .expect("taken");
    packages
        .build()
        .expect("a country kind never stops the host")
}

fn kind(key: &str, extends: &str, says: &str) -> String {
    format!(
        "[[kind]]\nkey = \"{key}\"\nlabel = \"x\"\nextends = [\"{extends}\"]\n{says}\nas2 = \"Service\"\n"
    )
}

fn refused_for(built: &Built, key: &str, why: &Refusal) {
    assert!(built.kinds().resolve(&k(key)).is_none(), "{key} was built");
    let one = built
        .refused()
        .iter()
        .find(|r| r.kind() == &k(key))
        .expect(key);
    assert_eq!(one.reasons(), std::slice::from_ref(why), "{key}");
}

#[test]
fn the_two_abilities_are_registered_and_not_fixed() {
    let built = core_sample::built();
    for key in ["holds-grants", "acts-in-person"] {
        let one = built.kinds().ability(&a(key)).expect(key);
        assert_eq!(one.binding(), Binding::Changeable, "{key}");
    }
}

#[test]
fn a_machine_kind_cannot_act_in_person() {
    let built = host_with(&kind(
        "de.bot",
        "core.machine",
        "grant = [\"acts-in-person\"]",
    ));
    refused_for(&built, "de.bot", &Refusal::MachineActsInPerson);
}

#[test]
fn a_kind_below_a_machine_kind_cannot_act_in_person_either() {
    let kinds = format!(
        "{}{}",
        kind("de.bot", "core.machine", "grant = []"),
        kind("de.deep", "de.bot", "grant = [\"acts-in-person\"]")
    );
    let built = host_with(&kinds);
    assert!(built.kinds().resolve(&k("de.bot")).is_some());
    refused_for(&built, "de.deep", &Refusal::MachineActsInPerson);
}

#[test]
fn an_ai_kind_cannot_act_in_person() {
    let built = host_with(&kind(
        "de.assistant",
        "core.ai",
        "grant = [\"acts-in-person\"]",
    ));
    let one = built
        .refused()
        .iter()
        .find(|r| r.kind() == &k("de.assistant"))
        .expect("refused");
    assert!(one.reasons().contains(&Refusal::AiActsInPerson));
    assert!(built.kinds().resolve(&k("de.assistant")).is_none());
}

#[test]
fn a_kind_extending_a_machine_cannot_hold_grants() {
    let built = host_with(&kind(
        "de.runner",
        "core.machine",
        "grant = [\"holds-grants\"]",
    ));
    refused_for(&built, "de.runner", &Refusal::MachineHoldsGrants);
}

#[test]
fn a_kind_that_breaks_both_lines_lists_both_reasons() {
    let built = host_with(&kind(
        "de.both",
        "core.machine",
        "grant = [\"holds-grants\", \"acts-in-person\"]",
    ));
    let one = built.refused().first().expect("refused");
    assert_eq!(
        one.reasons(),
        [Refusal::MachineActsInPerson, Refusal::MachineHoldsGrants]
    );
}

#[test]
fn a_package_may_make_it_stricter() {
    let kinds = format!(
        "{}{}",
        kind(
            "de.calm",
            "core.machine",
            "never = [\"acts-in-person\", \"holds-grants\"]"
        ),
        kind("de.helper", "core.ai", "never = [\"acts-in-person\"]")
    );
    let built = host_with(&kinds);
    assert_eq!(built.refused(), []);
    for key in ["de.calm", "de.helper"] {
        assert_eq!(
            built.kinds().has(&k(key), &a("acts-in-person")),
            Answer::No,
            "{key}"
        );
    }
    assert_eq!(
        built.kinds().has(&k("de.calm"), &a("holds-grants")),
        Answer::No
    );
}

#[test]
fn a_human_kind_may_act_in_person_and_hold_grants() {
    let built = host_with(&kind(
        "de.member",
        "core.human",
        "grant = [\"acts-in-person\", \"holds-grants\"]",
    ));
    assert_eq!(built.refused(), []);
    assert_eq!(
        built.kinds().has(&k("de.member"), &a("acts-in-person")),
        Answer::Yes
    );
}

#[test]
fn a_core_that_lets_a_machine_act_in_person_stops_the_host() {
    let text = SHIPPED.replacen(
        "grant = [\"is-machine\"]",
        "grant = [\"is-machine\", \"acts-in-person\"]",
        1,
    );
    assert_ne!(text, SHIPPED);
    match core_sample::stops(&text) {
        CoreRefused::KindRefused(refused) => {
            assert_eq!(refused.kind(), &k("core.machine"));
            assert_eq!(refused.reasons(), [Refusal::MachineActsInPerson]);
        }
        other => panic!("{other}"),
    }
}

#[test]
fn the_refusals_are_codes_only() {
    for (why, code) in [
        (Refusal::MachineActsInPerson, "kind-machine-acts-in-person"),
        (Refusal::AiActsInPerson, "kind-ai-acts-in-person"),
        (Refusal::MachineHoldsGrants, "kind-machine-holds-grants"),
    ] {
        assert_eq!(why.to_string(), code);
    }
}
