//! The cut's tests 1 to 5, the graph, and the contract's kit against what is built here. The kinds are fixtures.

mod common;

use common::{Sample, Someone, ability, command, kind, top};
use fs_actor_kinds::conformance::{check_directory, check_kind, check_try_step};
use fs_actor_kinds::{
    ActorKindKey, As2Actor, Extends, Held, Home, KindDirectory, KindGraph, KindRuling,
    ResolvedKind, Step, TrackKey,
};
use fs_kernel_registry::Refused;
use fs_lib_actor_kinds::{Built, KindRegistry, Refusal, ResolvedKinds};
use fs_types::contract_name::CheckedName;

fn build(kinds: &[Sample]) -> Built {
    let mut registry = KindRegistry::new();
    registry
        .register(Box::new(Sample::new(top(), &[])))
        .expect("free key");
    for one in kinds {
        registry.register(Box::new(one.clone())).expect("free key");
    }
    registry.build()
}

fn reasons<'a>(built: &'a Built, of: &ActorKindKey) -> &'a [Refusal] {
    assert!(built.kinds().resolve(of).is_none(), "{of} was built");
    built
        .refused()
        .iter()
        .find(|refused| refused.kind() == of)
        .expect("listed as refused")
        .reasons()
}

/// `base` > `left` and `right` > `join`.
fn diamond() -> Vec<Sample> {
    vec![
        Sample::new(kind("base"), &[top()])
            .home(Home::Person)
            .as2(As2Actor::Person)
            .grant("can-be-member")
            .track("registration")
            .rule("lack.base"),
        Sample::new(kind("left"), &[kind("base")])
            .grant("can-sign")
            .rule("lack.left"),
        Sample::new(kind("right"), &[kind("base")]).never("can-be-admin"),
        Sample::new(kind("join"), &[kind("left"), kind("right")]).rule("lack.join"),
    ]
}

#[test]
fn diamond_has_each_ancestor_once_in_declaration_order_depth_first() {
    let built = build(&diamond());
    assert!(built.refused().is_empty(), "{:?}", built.refused());
    let join = built.kinds().resolve(&kind("join")).expect("built");
    assert_eq!(
        join.ancestors(),
        [kind("left"), kind("base"), top(), kind("right")]
    );
    assert_eq!(join.home(), Some(Home::Person));
    assert_eq!(join.as2_type(), Some(As2Actor::Person));
    assert_eq!(join.has(&ability("can-be-member")), Held::Yes);
    assert_eq!(join.has(&ability("can-sign")), Held::Yes);
    assert_eq!(join.has(&ability("can-be-admin")), Held::No);
    let track = TrackKey::parse("registration").expect("sample key");
    assert_eq!(join.holds_track(&track), Held::Yes);
    let KindRuling::No(lacking) = join.try_step(&Someone(kind("join")), &Step::of(command()))
    else {
        panic!("the rules of the parents are asked");
    };
    let lacking: Vec<&str> = lacking.iter().map(|m| m.text().as_str()).collect();
    assert_eq!(lacking, ["lack.join", "lack.left", "lack.base"]);
}

fn conflict(of: &Refusal) -> (String, String, String) {
    let Refusal::Conflict {
        ability,
        grant_path,
        never_path,
    } = of
    else {
        panic!("not a conflict: {of}");
    };
    (
        ability.to_string(),
        grant_path.to_string(),
        never_path.to_string(),
    )
}

#[test]
fn grant_and_never_across_parents_is_refused_with_both_paths() {
    let built = build(&[
        Sample::new(kind("base"), &[top()]).home(Home::Person),
        Sample::new(kind("signer"), &[kind("base")]).grant("can-sign"),
        Sample::new(kind("mid"), &[kind("signer")]),
        Sample::new(kind("mute"), &[kind("base")]).never("can-sign"),
        Sample::new(kind("both"), &[kind("mid"), kind("mute")]),
        Sample::new(kind("under"), &[kind("both")]),
    ]);
    let [one] = reasons(&built, &kind("both")) else {
        panic!("one reason");
    };
    assert_eq!(
        conflict(one),
        (
            "can-sign".into(),
            "t.both > t.mid > t.signer".into(),
            "t.both > t.mute".into()
        )
    );
    assert_eq!(
        reasons(&built, &kind("under")),
        [Refusal::ParentRefused(kind("both"))]
    );
    assert!(built.kinds().resolve(&kind("mid")).is_some());
}

#[test]
fn a_child_never_overrides_a_parent_either_way() {
    let built = build(&[
        Sample::new(kind("signer"), &[top()])
            .home(Home::Person)
            .grant("can-sign"),
        Sample::new(kind("mute"), &[top()])
            .home(Home::Person)
            .never("can-sign"),
        Sample::new(kind("takes"), &[kind("signer")]).never("can-sign"),
        Sample::new(kind("gives"), &[kind("mute")]).grant("can-sign"),
    ]);
    let [takes] = reasons(&built, &kind("takes")) else {
        panic!("one reason");
    };
    assert_eq!(conflict(takes).1, "t.takes > t.signer");
    assert_eq!(conflict(takes).2, "t.takes");
    let [gives] = reasons(&built, &kind("gives")) else {
        panic!("one reason");
    };
    assert_eq!(conflict(gives).1, "t.gives");
    assert_eq!(conflict(gives).2, "t.gives > t.mute");
}

#[test]
fn cycles_are_refused_and_so_is_what_extends_them() {
    let built = build(&[
        Sample::new(kind("a"), &[top(), kind("b")]).home(Home::Person),
        Sample::new(kind("b"), &[kind("c")]),
        Sample::new(kind("c"), &[kind("a"), kind("nobody")]),
        Sample::new(kind("me"), &[kind("me")]),
        Sample::new(kind("below"), &[kind("a")]),
        Sample::new(kind("fine"), &[top()]).home(Home::Group),
    ]);
    for (name, way) in [
        ("a", "t.a > t.b > t.c > t.a"),
        ("b", "t.b > t.c > t.a > t.b"),
        ("c", "t.c > t.a > t.b > t.c"),
        ("me", "t.me > t.me"),
    ] {
        let [Refusal::Cycle(found)] = reasons(&built, &kind(name)) else {
            panic!("{name} is on a cycle");
        };
        assert_eq!(found.to_string(), way);
    }
    assert_eq!(
        reasons(&built, &kind("below")),
        [Refusal::ParentRefused(kind("a"))]
    );
    assert!(built.kinds().resolve(&kind("fine")).is_some());
}

#[test]
fn parents_that_disagree_need_an_own_home_and_as2_type() {
    let parents = [kind("one"), kind("many")];
    let built = build(&[
        Sample::new(kind("one"), &[top()])
            .home(Home::Person)
            .as2(As2Actor::Person),
        Sample::new(kind("many"), &[top()])
            .home(Home::Group)
            .as2(As2Actor::Group),
        Sample::new(kind("silent"), &parents),
        Sample::new(kind("half"), &parents).home(Home::Group),
        Sample::new(kind("legal"), &parents)
            .home(Home::Group)
            .as2(As2Actor::Organization),
    ]);
    assert_eq!(
        reasons(&built, &kind("silent")),
        [
            Refusal::HomeUndecided(kind("one"), kind("many")),
            Refusal::As2Undecided(kind("one"), kind("many")),
        ]
    );
    assert_eq!(
        reasons(&built, &kind("half")),
        [Refusal::As2Undecided(kind("one"), kind("many"))]
    );
    let legal = built.kinds().resolve(&kind("legal")).expect("declared");
    assert_eq!(legal.home(), Some(Home::Group));
    assert_eq!(legal.as2_type(), Some(As2Actor::Organization));
}

#[test]
fn broken_declarations_are_refused() {
    let mut wrong = Sample::new(kind("wrong"), &[top()]).home(Home::Person);
    wrong.registry_key = "t.other".into();
    let built = build(&[
        wrong,
        Sample::new(kind("loose"), &[]).home(Home::Person),
        Sample::new(kind("homeless"), &[top()]),
        Sample::new(kind("orphan"), &[kind("nobody")]),
        Sample::new(kind("after"), &[kind("wrong")]),
    ]);
    assert_eq!(reasons(&built, &kind("wrong")), [Refusal::KeyMismatch]);
    assert_eq!(reasons(&built, &kind("loose")), [Refusal::NoParent]);
    assert_eq!(reasons(&built, &kind("homeless")), [Refusal::NoHome]);
    assert_eq!(
        reasons(&built, &kind("orphan")),
        [Refusal::UnknownParent(kind("nobody"))]
    );
    assert_eq!(
        reasons(&built, &kind("after")),
        [Refusal::ParentRefused(kind("wrong"))]
    );

    let mut registry = KindRegistry::new();
    registry
        .register(Box::new(Sample::new(top(), &[])))
        .expect("free key");
    assert!(matches!(
        registry.register(Box::new(Sample::new(top(), &[]))),
        Err(Refused::Taken(_))
    ));
}

#[test]
fn graph_has_the_built_kinds_and_their_direct_parents() {
    let mut kinds = diamond();
    kinds[3].parents.push(kind("left"));
    kinds.push(Sample::new(kind("orphan"), &[kind("nobody")]));
    let graph = build(&kinds).kinds().graph();
    assert_eq!(
        graph.nodes,
        [
            top(),
            kind("base"),
            kind("join"),
            kind("left"),
            kind("right")
        ]
    );
    let edge = |child: &str, parent| Extends {
        child: kind(child),
        parent,
    };
    assert_eq!(
        graph.edges,
        [
            edge("base", top()),
            edge("join", kind("left")),
            edge("join", kind("right")),
            edge("left", kind("base")),
            edge("right", kind("base")),
        ]
    );
}

/// The kit asks a directory; the library's own comes with the next package.
struct Asked(ResolvedKinds);

impl KindDirectory for Asked {
    fn resolve(&self, kind: &ActorKindKey) -> Option<&ResolvedKind> {
        self.0.resolve(kind)
    }

    fn graph(&self) -> KindGraph {
        self.0.graph()
    }
}

#[test]
fn the_contract_kit_passes() {
    for one in &diamond() {
        assert_eq!(check_kind(one), []);
    }
    let directory = Asked(build(&diamond()).into_kinds());
    let known = directory.graph().nodes;
    assert_eq!(
        check_directory(&directory, &known, &kind("nobody"), &ability("can-sign")),
        []
    );
    for key in &known {
        let built = directory.resolve(key).expect("in the graph");
        let faults = check_try_step(built, &Someone(key.clone()), &Step::of(command()));
        assert_eq!(faults, []);
    }
}
