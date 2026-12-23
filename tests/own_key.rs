//! Nothing answers under another key than its own, and a kind speaks only about registered abilities.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{Can, Sample, ability, kind, registry, top};
use fs_kernel_actor_kinds::{
    Ability, AbilityKey, ActorKind, ActorKindKey, As2Actor, Binding, HomeKey, KindDirectory,
    TextKey,
};
use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::CheckedName;
use fs_lib_actor_kinds::Refusal;

#[test]
fn a_kind_speaking_about_an_unregistered_ability_is_refused() {
    let mut registry = registry();
    // Registered under another key than the one it calls itself: it answers under neither.
    registry
        .register_ability(Box::new(Misfiled(Can(
            ability("can-sign-too"),
            Binding::Changeable,
        ))))
        .expect("free key");
    for one in [
        Sample::new(kind("grants"), &[top()])
            .home(HomeKey::person())
            .grant("nobody-knows"),
        Sample::new(kind("nevers"), &[top()])
            .home(HomeKey::person())
            .never("can-sgin"),
        Sample::new(kind("filed"), &[top()])
            .home(HomeKey::person())
            .grant("misfiled"),
        Sample::new(kind("under"), &[kind("grants")]),
    ] {
        registry.register(Box::new(one)).expect("free key");
    }
    let built = registry.build();
    let refused: Vec<String> = built
        .refused()
        .iter()
        .flat_map(|r| r.reasons().iter().map(ToString::to_string))
        .collect();
    assert_eq!(
        refused,
        [
            "kind-unknown-ability: misfiled",
            "kind-unknown-ability: nobody-knows",
            "kind-unknown-ability: can-sgin",
            "kind-parent-refused: t.grants",
        ]
    );
    assert!(matches!(
        built.refused()[0].reasons(),
        [Refusal::UnknownAbility(_)]
    ));
    assert!(built.kinds().ability(&ability("misfiled")).is_none());
    assert!(built.kinds().ability(&ability("can-sign-too")).is_none());
}

struct Misfiled(Can);

impl Keyed for Misfiled {
    fn key(&self) -> &'static str {
        "misfiled"
    }
}

impl Ability for Misfiled {
    fn ability_key(&self) -> &AbilityKey {
        &self.0.0
    }

    fn label(&self) -> TextKey {
        Ability::label(&self.0)
    }

    fn binding(&self) -> Binding {
        self.0.1
    }
}

/// A kind that calls itself something else every time it is asked after the first.
struct Renaming {
    keys: [ActorKindKey; 2],
    parents: [ActorKindKey; 1],
    asked: Arc<AtomicUsize>,
}

impl Keyed for Renaming {
    fn key(&self) -> &str {
        self.keys[0].as_str()
    }
}

impl ActorKind for Renaming {
    fn kind_key(&self) -> &ActorKindKey {
        &self.keys[self.asked.fetch_add(1, Ordering::SeqCst).min(1)]
    }

    fn extends(&self) -> &[ActorKindKey] {
        &self.parents
    }

    fn label(&self) -> TextKey {
        TextKey::parse("actor-kind.sample").expect("sample key")
    }

    fn home(&self) -> Option<HomeKey> {
        Some(HomeKey::person())
    }

    fn as2_type(&self) -> Option<As2Actor> {
        Some(As2Actor::Person)
    }
}

#[test]
fn a_kind_answers_under_its_own_key_only() {
    let mut registry = registry();
    registry
        .register(Box::new(Renaming {
            keys: [kind("first"), kind("second")],
            parents: [top()],
            asked: Arc::default(),
        }))
        .expect("free key");
    let directory = registry.build().into_kinds();
    let found = directory.resolve(&kind("first")).expect("built");
    assert_eq!(found.key(), &kind("first"));
    assert!(directory.resolve(&kind("second")).is_none());
}
