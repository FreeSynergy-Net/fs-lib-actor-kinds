//! The built kinds as the contract's directory: its whole kit, and the cut's tests 6, 7, 8 and 12. The kinds are
//! fixtures shaped like the cut's table, not the kinds of any package.

mod common;

use common::{ABILITIES, Can, Sample, Says, Someone, ability, command, kind, registry, top, warn};
use fs_kernel_actor_kinds::conformance::{
    check_ability, check_change, check_directory, check_facts, check_kind, check_rule,
    check_try_step,
};
use fs_kernel_actor_kinds::{
    ActorFacts, ActorFilter, ActorKindKey, As2Actor, HomeKey, KindChange, KindDirectory,
    KindRulings, MemberCount, Missing, StateHeld, StateKey, Step, TrackKey,
};
use fs_kernel_decision::{Answer, Reasons, Ruling};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicValue, Date};
use fs_lib_actor_kinds::ResolvedKinds;

fn samples() -> Vec<Sample> {
    let person = || vec![kind("person")];
    vec![
        Sample::new(kind("person"), &[top()])
            .home(HomeKey::person())
            .as2(As2Actor::Person)
            .grant("can-be-member"),
        Sample::new(kind("human"), &person())
            .grant("is-human")
            .grant("can-sign")
            .grant("can-be-admin"),
        Sample::new(kind("ai"), &person())
            .as2(As2Actor::Application)
            .grant("is-ai")
            .never("can-be-admin")
            .never("can-sign"),
        Sample::new(kind("machine"), &person())
            .grant("is-machine")
            .never("can-sign"),
        Sample::new(kind("group"), &[top()])
            .home(HomeKey::group())
            .as2(As2Actor::Group)
            .grant("has-members")
            .grant("can-be-member")
            .track("registration")
            .ruling(warn("warn.group")),
        Sample::new(kind("legal"), &[kind("person"), kind("group")])
            .home(HomeKey::group())
            .as2(As2Actor::Organization)
            .grant("can-sign"),
        Sample::new(kind("gmbh"), &[kind("legal")]),
        Sample::new(kind("closed"), &[kind("group")]).rule("lack.closed"),
    ]
}

fn directory() -> ResolvedKinds {
    let mut registry = registry();
    for one in samples() {
        registry.register(Box::new(one)).expect("free key");
    }
    let built = registry.build();
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    built.into_kinds()
}

fn codes(ruling: Ruling<KindChange, Reasons<Missing>>) -> Vec<(String, String)> {
    let Ruling::No(lacking) = ruling else {
        panic!("not a no: {ruling:?}");
    };
    lacking
        .iter()
        .map(|m| {
            let about = m.ability().map(ToString::to_string);
            let about = about.or_else(|| m.kind().map(ToString::to_string));
            (m.code().to_string(), about.unwrap_or_default())
        })
        .collect()
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

#[test]
fn the_whole_contract_kit_passes() {
    for one in &samples() {
        assert_eq!(check_kind(one), []);
    }
    let directory = directory();
    for (name, binding) in ABILITIES {
        assert_eq!(check_ability(&Can(ability(name), binding)), []);
        let found = directory.ability(&ability(name)).expect("registered");
        assert_eq!(check_ability(found), []);
    }
    let known = directory.graph().nodes;
    assert_eq!(known.len(), samples().len() + 1);
    let unknown = kind("nobody");
    assert_eq!(
        check_directory(&directory, &known, &unknown, &ability("can-sign")),
        []
    );

    let held = StateHeld::new(
        TrackKey::parse("registration").expect("sample key"),
        StateKey::parse("registered").expect("sample key"),
        Date::parse("2026-12-08").expect("sample date"),
        semver::Version::new(1, 0, 0),
    );
    let asked: Vec<ActorKindKey> = known.iter().cloned().chain([unknown]).collect();
    let steps = [Step::of(command()), Step::leaving(kind("group"))];
    for from in &asked {
        let actor = Holding(from.clone(), vec![held.clone()]);
        assert_eq!(check_facts(&actor), []);
        for to in &asked {
            assert_eq!(check_change(&directory, &actor, to), [], "{from} -> {to}");
        }
        if let Some(built) = directory.resolve(from) {
            for step in &steps {
                assert_eq!(check_try_step(built, &actor, step), []);
            }
        }
    }
    let rule = Says(command(), warn("warn.group"));
    let actor = Someone(kind("group"));
    assert_eq!(check_rule(&rule, &[(&actor, Step::of(command()))]), []);
}

struct Holding(ActorKindKey, Vec<StateHeld>);

impl ActorFacts for Holding {
    fn kind(&self) -> &ActorKindKey {
        &self.0
    }

    fn states(&self) -> &[StateHeld] {
        &self.1
    }

    fn member_count(&self) -> Option<MemberCount> {
        None
    }
}

/// Cut test 6.
#[test]
fn a_no_and_a_warning_are_a_no() {
    let directory = directory();
    let closed = directory.resolve(&kind("closed")).expect("built");
    let Ruling::No(lacking) = closed.try_step(&Someone(kind("closed")), &Step::of(command()))
    else {
        panic!("the parent's warning does not outweigh the no");
    };
    let lacking: Vec<&str> = lacking.iter().map(|m| m.code().as_str()).collect();
    assert_eq!(lacking, ["lack.closed"]);
    // The same through a change of kind: entering asks the same rules.
    assert_eq!(command(), *Step::entering(kind("closed")).command());
    assert_eq!(
        codes(directory.change(&Someone(kind("group")), &kind("closed"))),
        pairs(&[("lack.closed", "")])
    );
}

/// Cut test 7.
#[test]
fn who_may_sign() {
    let directory = directory();
    let signer = ActorFilter::default().needing(ability("can-sign"));
    assert_eq!(directory.matches(&kind("ai"), &signer), Answer::No);
    assert_eq!(directory.matches(&kind("gmbh"), &signer), Answer::Yes);
    assert_eq!(directory.matches(&kind("human"), &signer), Answer::Yes);
    let not_ai = ActorFilter::default().without(ability("is-ai"));
    assert_eq!(directory.matches(&kind("ai"), &not_ai), Answer::No);
    assert_eq!(directory.has(&kind("ai"), &ability("is-ai")), Answer::Yes);
}

/// Cut test 8.
#[test]
fn what_an_actor_is_never_changes() {
    let directory = directory();
    let change = |from: &str, to: &str| codes(directory.change(&Someone(kind(from)), &kind(to)));
    for (from, to, fixed) in [
        ("ai", "human", ["is-ai", "is-human"]),
        ("human", "ai", ["is-ai", "is-human"]),
        ("machine", "human", ["is-human", "is-machine"]),
    ] {
        assert_eq!(
            change(from, to),
            pairs(&fixed.map(|ability| ("fixed-ability", ability))),
            "{from} -> {to}"
        );
    }
    // Not even over a kind that says nothing about it.
    assert_eq!(change("ai", "person"), pairs(&[("fixed-ability", "is-ai")]));
    assert_eq!(
        change("person", "human"),
        pairs(&[("fixed-ability", "is-human")])
    );
}

/// Cut test 12: without its package a kind is unknown; nothing is said about it (the door reads `Open` as "AI status
/// unknown") and nothing may be changed from or into it.
#[test]
fn a_missing_package_leaves_the_kind_unknown() {
    let mut registry = registry();
    for one in samples() {
        registry.register(Box::new(one)).expect("free key");
    }
    let gone = ActorKindKey::parse("de.verein").expect("sample key");
    let child = kind("below");
    registry
        .register(Box::new(Sample::new(
            child.clone(),
            std::slice::from_ref(&gone),
        )))
        .expect("free key");
    let directory = registry.build().into_kinds();
    for unknown in [&gone, &child] {
        assert!(directory.resolve(unknown).is_none());
        assert_eq!(directory.has(unknown, &ability("is-ai")), Answer::Open);
        assert_eq!(
            directory.matches(unknown, &ActorFilter::default()),
            Answer::Open
        );
        assert_eq!(
            codes(directory.change(&Someone(unknown.clone()), &kind("human"))),
            vec![("kind-unknown".to_owned(), unknown.to_string())]
        );
    }
}
