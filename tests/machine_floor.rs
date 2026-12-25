//! AK-4 security floor: a machine or an AI never acts in person, a machine never holds grants; a package may say
//! Never to more, never Grant these.

mod core_sample;

use core_sample::{SHIPPED, a, core, k, later};
use fs_kernel_actor_kinds::{Binding, KindDirectory, KindRulings};
use fs_kernel_decision::Answer;
use fs_lib_actor_kinds::{Built, CorePackage, CoreRefused, Packages, Refusal};

fn host_with(kinds: &str) -> Built {
    let mut packages = Packages::start(&core()).expect("core");
    packages
        .add(&later(&format!("package = \"de\"\n{kinds}")))
        .expect("taken");
    packages
        .build()
        .expect("a country kind never stops the host")
}

const MACHINE_NEVER: &str = "never = [\"can-log-in\", \"can-sign\", \"can-be-admin\", \"can-own\", \"can-be-member\", \"holds-grants\", \"acts-in-person\"]";

/// A deployment core that dropped the machine's Never lines: the shipped core says Never already (a grant is then a
/// conflict, see `machine_kinds.rs`); the floor in code holds even so.
fn loose_core() -> String {
    let text = SHIPPED.replacen(MACHINE_NEVER, "never = [\"can-log-in\"]", 1);
    assert_ne!(text, SHIPPED);
    text
}

fn host_loose(kinds: &str) -> Built {
    let core = CorePackage::from_toml(&loose_core()).expect("core");
    let mut packages = Packages::start(&core).expect("core");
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
    let built = host_loose(&kind(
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
    let built = host_loose(&kinds);
    assert!(built.kinds().resolve(&k("de.bot")).is_some());
    refused_for(&built, "de.deep", &Refusal::MachineActsInPerson);
}

#[test]
fn an_ai_kind_cannot_act_in_person() {
    // The shipped core says Never already (the grant is then a conflict, see below); the floor holds even for a
    // deployment core that dropped that line.
    let text = SHIPPED.replacen(
        "never = [\"can-be-admin\", \"can-sign\", \"can-own\", \"acts-in-person\"]",
        "never = [\"can-be-admin\", \"can-sign\", \"can-own\"]",
        1,
    );
    assert_ne!(text, SHIPPED);
    let mut packages =
        Packages::start(&CorePackage::from_toml(&text).expect("core")).expect("core");
    packages
        .add(&later(&format!(
            "package = \"de\"\n{}",
            kind("de.assistant", "core.ai", "grant = [\"acts-in-person\"]")
        )))
        .expect("taken");
    let built = packages
        .build()
        .expect("a country kind never stops the host");
    refused_for(&built, "de.assistant", &Refusal::AiActsInPerson);
}

#[test]
fn the_shipped_core_refuses_an_ai_kind_that_acts_in_person_as_a_conflict() {
    let built = host_with(&kind(
        "de.assistant",
        "core.ai",
        "grant = [\"acts-in-person\"]",
    ));
    let one = built.refused().first().expect("refused");
    assert!(matches!(
        one.reasons().first(),
        Some(Refusal::Conflict { .. })
    ));
    assert!(built.kinds().resolve(&k("de.assistant")).is_none());
}

#[test]
fn a_kind_extending_a_machine_cannot_hold_grants() {
    let built = host_loose(&kind(
        "de.runner",
        "core.machine",
        "grant = [\"holds-grants\"]",
    ));
    refused_for(&built, "de.runner", &Refusal::MachineHoldsGrants);
}

#[test]
fn a_kind_that_breaks_both_lines_lists_both_reasons() {
    let built = host_loose(&kind(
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
    let text = loose_core().replacen(
        "grant = [\"is-machine\"]",
        "grant = [\"is-machine\", \"acts-in-person\"]",
        1,
    );
    match core_sample::stops(&text) {
        CoreRefused::KindRefused(refused) => {
            // The machine itself and every run kind below it break the line; the host names one of them.
            assert!(
                [
                    "core.machine",
                    "core.workflow-run",
                    "core.event-run",
                    "core.build-run",
                    "core.module-seat",
                    "core.bot-seat"
                ]
                .iter()
                .any(|one| &k(one) == refused.kind())
            );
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

#[test]
fn only_a_human_acts_in_person_and_only_human_and_ai_hold_grants() {
    let built = core_sample::built();
    let kinds = built.kinds();
    let says = |kind: &str, ability: &str| kinds.has(&k(kind), &a(ability));
    assert_eq!(says("core.human", "acts-in-person"), Answer::Yes);
    assert_eq!(says("core.human", "holds-grants"), Answer::Yes);
    assert_eq!(says("core.ai", "acts-in-person"), Answer::No);
    assert_eq!(says("core.ai", "holds-grants"), Answer::Yes);
    for kind in ["core.machine", "core.profile", "core.group", "core.person"] {
        assert_ne!(says(kind, "acts-in-person"), Answer::Yes, "{kind}");
    }
    assert_ne!(says("core.machine", "holds-grants"), Answer::Yes);
}

#[test]
fn a_machine_kind_added_as_data_gets_the_machine_abilities_and_no_more() {
    let built = host_with(&kind("de.cron-run", "core.machine", "grant = []"));
    assert_eq!(built.refused(), []);
    let says = |ability: &str| built.kinds().has(&k("de.cron-run"), &a(ability));
    assert_eq!(says("is-machine"), Answer::Yes);
    for never in [
        "can-log-in",
        "can-sign",
        "can-be-admin",
        "can-own",
        "acts-in-person",
        "holds-grants",
    ] {
        assert_ne!(says(never), Answer::Yes, "{never}");
    }
    assert_eq!(says("is-human"), Answer::No);
}

#[test]
fn an_unknown_kind_fails_closed_for_every_ability() {
    let built = core_sample::built();
    for ability in [
        "is-machine",
        "acts-in-person",
        "holds-grants",
        "can-log-in",
        "can-be-admin",
    ] {
        assert_ne!(
            built.kinds().has(&k("de.nobody"), &a(ability)),
            Answer::Yes,
            "{ability}"
        );
    }
}

#[test]
fn the_code_floor_fires_when_the_homes_agree() {
    // M4: the machine and its child live at the same home, so no home refusal can hide the floor line.
    let built = host_loose(&format!(
        "{}{}",
        kind("de.fine", "core.machine", "grant = []"),
        kind("de.runner", "core.machine", "grant = [\"holds-grants\"]")
    ));
    let home = |key: &str| {
        built
            .kinds()
            .resolve(&k(key))
            .and_then(fs_kernel_actor_kinds::ResolvedKind::home)
    };
    assert_eq!(home("core.machine"), home("de.fine"));
    assert!(home("de.fine").is_some());
    refused_for(&built, "de.runner", &Refusal::MachineHoldsGrants);
}
