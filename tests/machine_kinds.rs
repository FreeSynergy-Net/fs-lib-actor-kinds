//! CUT-actor-kinds section 10.4, rows 1, 6 and 7 (registry side): a machine is a run, a kind of its own below the top
//! kind; it has exactly the machine abilities, and a new machine kind is data.

mod core_sample;

use core_sample::{a, built, core, k, later};
use fs_kernel_actor_kinds::{HomeKey, KindDirectory, KindRulings};
use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CheckedName;
use fs_lib_actor_kinds::Packages;

const MACHINE_KINDS: [&str; 6] = [
    "core.machine",
    "core.workflow-run",
    "core.event-run",
    "core.build-run",
    "core.module-seat",
    "core.bot-seat",
];

/// What a machine may never have.
const NEVER: [&str; 7] = [
    "can-log-in",
    "can-sign",
    "can-be-admin",
    "can-own",
    "can-be-member",
    "holds-grants",
    "acts-in-person",
];

/// Every ability the core registers, besides the three of what an actor is.
const OTHERS: [&str; 5] = [
    "written-down",
    "has-members",
    "legal-capacity",
    "is-human",
    "is-ai",
];

fn workflow() -> HomeKey {
    HomeKey::parse("workflow").expect("home")
}

#[test]
fn every_machine_kind_is_a_machine_and_has_none_of_the_never_abilities() {
    let built = built();
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let directory = built.kinds();
    for kind in MACHINE_KINDS {
        assert_eq!(
            directory.has(&k(kind), &a("is-machine")),
            Answer::Yes,
            "{kind}"
        );
        for never in NEVER {
            assert_eq!(
                directory.has(&k(kind), &a(never)),
                Answer::No,
                "{kind} {never}"
            );
        }
    }
}

#[test]
fn the_machine_kinds_extend_the_top_kind_and_live_at_the_workflow_home() {
    let built = built();
    let directory = built.kinds();
    let machine = directory.resolve(&k("core.machine")).expect("machine");
    assert_eq!(machine.ancestors(), [k("core.actor")]);
    assert_eq!(machine.home(), Some(workflow()));
    for kind in &MACHINE_KINDS[1..] {
        let run = directory.resolve(&k(kind)).expect(kind);
        assert_eq!(run.home(), Some(workflow()), "{kind}");
        assert!(run.ancestors().contains(&k("core.machine")), "{kind}");
        assert!(!run.ancestors().contains(&k("core.person")), "{kind}");
    }
}

#[test]
fn a_new_machine_kind_added_as_data_gets_exactly_the_machine_abilities_and_its_home() {
    let sample = later(
        "package = \"de\"\n[[kind]]\nkey = \"de.import-run\"\nlabel = \"x\"\nextends = [\"core.machine\"]\n",
    );
    let mut host = Packages::start(&core()).expect("core");
    host.add(&sample).expect("taken");
    let built = host.build().expect("built");
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let directory = built.kinds();
    let kind = k("de.import-run");
    assert_eq!(directory.has(&kind, &a("is-machine")), Answer::Yes);
    for never in NEVER {
        assert_eq!(directory.has(&kind, &a(never)), Answer::No, "{never}");
    }
    for other in OTHERS {
        assert_ne!(directory.has(&kind, &a(other)), Answer::Yes, "{other}");
    }
    assert_eq!(
        directory.resolve(&kind).expect("built").home(),
        Some(workflow())
    );
}

#[test]
fn an_unknown_kind_has_no_ability() {
    let built = built();
    for ability in ["is-machine", "can-log-in", "holds-grants"] {
        assert_ne!(
            built.kinds().has(&k("core.no-such-kind"), &a(ability)),
            Answer::Yes,
            "{ability}"
        );
    }
    assert!(built.kinds().resolve(&k("core.no-such-kind")).is_none());
}

#[test]
fn the_seat_kinds_are_machines_and_not_ai_and_keep_the_machine_never_list() {
    let built = built();
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let directory = built.kinds();
    for seat in ["core.module-seat", "core.bot-seat"] {
        let kind = directory.resolve(&k(seat)).expect(seat);
        assert!(kind.ancestors().contains(&k("core.machine")), "{seat}");
        assert!(!kind.ancestors().contains(&k("core.ai")), "{seat}");
        assert!(!kind.ancestors().contains(&k("core.person")), "{seat}");
        assert_eq!(kind.home(), Some(workflow()), "{seat}");
        assert_eq!(directory.has(&k(seat), &a("is-ai")), Answer::No, "{seat}");
        for never in ["acts-in-person", "can-sign", "can-own", "can-be-admin"] {
            assert_eq!(
                directory.has(&k(seat), &a(never)),
                Answer::No,
                "{seat} {never}"
            );
        }
    }
}

#[test]
fn the_shipped_core_data_passes_the_crates_own_checks() {
    let host = Packages::start(&core()).expect("the shipped core stands");
    let built = host.build().expect("built");
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    for seat in ["core.module-seat", "core.bot-seat"] {
        assert!(built.kinds().resolve(&k(seat)).is_some(), "{seat}");
    }
}
