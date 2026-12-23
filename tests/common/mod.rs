//! The sample abilities, kinds, rule and actor of the tests.

#![allow(dead_code)] // each test file uses its own part

use std::sync::Arc;

use fs_kernel_actor_kinds::{
    Ability, AbilityKey, AbilitySays, ActorFacts, ActorKind, ActorKindKey, As2Actor, Binding,
    Consequence, HomeKey, KindRule, KindRuling, MemberCount, Missing, StateHeld, Step, TextKey,
    TrackKey, Warnings,
};
use fs_kernel_decision::{ReasonCode, Reasons, Ruling};
use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::{CheckedName, CommandKey};
use fs_lib_actor_kinds::KindRegistry;

pub fn kind(name: &str) -> ActorKindKey {
    ActorKindKey::parse(&format!("t.{name}")).expect("sample key")
}

pub fn top() -> ActorKindKey {
    ActorKindKey::top()
}

pub fn ability(text: &str) -> AbilityKey {
    AbilityKey::parse(text).expect("sample key")
}

pub fn command() -> CommandKey {
    CommandKey::parse("actor.kind.enter").expect("sample key")
}

/// The abilities the sample kinds speak about; `is-*` are fixed.
pub const ABILITIES: [(&str, Binding); 7] = [
    ("is-human", Binding::Fixed),
    ("is-ai", Binding::Fixed),
    ("is-machine", Binding::Fixed),
    ("can-be-member", Binding::Changeable),
    ("can-sign", Binding::Changeable),
    ("can-be-admin", Binding::Changeable),
    ("has-members", Binding::Changeable),
];

pub struct Can(pub AbilityKey, pub Binding);

impl Keyed for Can {
    fn key(&self) -> &str {
        self.0.as_str()
    }
}

impl Ability for Can {
    fn ability_key(&self) -> &AbilityKey {
        &self.0
    }

    fn label(&self) -> TextKey {
        TextKey::parse("ability.sample").expect("sample key")
    }

    fn binding(&self) -> Binding {
        self.1
    }
}

pub struct Says(pub CommandKey, pub KindRuling);

impl KindRule for Says {
    fn command(&self) -> &CommandKey {
        &self.0
    }

    fn check(&self, _: &dyn ActorFacts, _: &Step) -> KindRuling {
        self.1.clone()
    }
}

pub fn no(code: &'static str) -> KindRuling {
    Ruling::No(Reasons::one(Missing::named(ReasonCode::fixed(code))))
}

pub fn warn(text: &str) -> KindRuling {
    let consequence = Consequence::named(TextKey::parse(text).expect("sample key"));
    Ruling::Yes(Warnings::default().and(consequence))
}

#[derive(Clone)]
pub struct Sample {
    pub registry_key: String,
    key: ActorKindKey,
    pub parents: Vec<ActorKindKey>,
    home: Option<HomeKey>,
    as2: Option<As2Actor>,
    says: Vec<AbilitySays>,
    tracks: Vec<TrackKey>,
    rule: Option<KindRuling>,
}

impl Sample {
    pub fn new(key: ActorKindKey, parents: &[ActorKindKey]) -> Self {
        Self {
            registry_key: key.as_str().to_owned(),
            key,
            parents: parents.to_vec(),
            home: None,
            as2: None,
            says: Vec::new(),
            tracks: Vec::new(),
            rule: None,
        }
    }

    /// A home, and the AS2 type that goes with it (every kind needs both); `as2` may change the type after.
    pub fn home(mut self, home: HomeKey) -> Self {
        let as2 = if home == HomeKey::group() {
            As2Actor::Group
        } else {
            As2Actor::Person
        };
        self.home = Some(home);
        self.as2 = Some(as2);
        self
    }

    /// A home and no AS2 type: the kind a registry must refuse.
    pub fn home_without_as2(mut self, home: HomeKey) -> Self {
        self.home = Some(home);
        self
    }

    pub fn as2(mut self, as2: As2Actor) -> Self {
        self.as2 = Some(as2);
        self
    }

    pub fn grant(mut self, what: &str) -> Self {
        self.says.push(AbilitySays::grant(ability(what)));
        self
    }

    pub fn never(mut self, what: &str) -> Self {
        self.says.push(AbilitySays::never(ability(what)));
        self
    }

    pub fn track(mut self, track: &str) -> Self {
        self.tracks
            .push(TrackKey::parse(track).expect("sample key"));
        self
    }

    pub fn rule(self, lacking: &'static str) -> Self {
        self.ruling(no(lacking))
    }

    pub fn ruling(mut self, says: KindRuling) -> Self {
        self.rule = Some(says);
        self
    }
}

impl Keyed for Sample {
    fn key(&self) -> &str {
        &self.registry_key
    }
}

impl ActorKind for Sample {
    fn kind_key(&self) -> &ActorKindKey {
        &self.key
    }

    fn extends(&self) -> &[ActorKindKey] {
        &self.parents
    }

    fn label(&self) -> TextKey {
        TextKey::parse("actor-kind.sample").expect("sample key")
    }

    fn home(&self) -> Option<HomeKey> {
        self.home.clone()
    }

    fn as2_type(&self) -> Option<As2Actor> {
        self.as2
    }

    fn abilities(&self) -> &[AbilitySays] {
        &self.says
    }

    fn tracks(&self) -> &[TrackKey] {
        &self.tracks
    }

    fn rules(&self) -> Vec<Arc<dyn KindRule>> {
        self.rule
            .iter()
            .map(|says| Arc::new(Says(command(), says.clone())) as Arc<dyn KindRule>)
            .collect()
    }
}

pub struct Someone(pub ActorKindKey);

impl ActorFacts for Someone {
    fn kind(&self) -> &ActorKindKey {
        &self.0
    }

    fn states(&self) -> &[StateHeld] {
        &[]
    }

    fn member_count(&self) -> Option<MemberCount> {
        None
    }
}

/// The sample abilities and the top kind.
pub fn registry() -> KindRegistry {
    let mut registry = KindRegistry::new();
    for (name, binding) in ABILITIES {
        registry
            .register_ability(Box::new(Can(ability(name), binding)))
            .expect("free key");
    }
    registry
        .register(Box::new(Sample::new(top(), &[])))
        .expect("free key");
    registry
}
