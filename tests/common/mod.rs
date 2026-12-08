//! The sample kinds, rule and actor of the tests.

use std::sync::Arc;

use fs_actor_kinds::{
    AbilityKey, AbilitySays, ActorFacts, ActorKind, ActorKindKey, As2Actor, Home, KindRule,
    KindRuling, Lacking, MemberCount, Missing, StateHeld, Step, TextKey, TrackKey,
};
use fs_kernel_registry::Keyed;
use fs_types::contract_name::{CheckedName, CommandKey};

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

struct Lacks(CommandKey, TextKey);

impl KindRule for Lacks {
    fn command(&self) -> &CommandKey {
        &self.0
    }

    fn check(&self, _: &dyn ActorFacts, _: &Step) -> KindRuling {
        KindRuling::No(Lacking::of(Missing::named(self.1.clone())))
    }
}

#[derive(Clone)]
pub struct Sample {
    pub registry_key: String,
    key: ActorKindKey,
    pub parents: Vec<ActorKindKey>,
    home: Option<Home>,
    as2: Option<As2Actor>,
    says: Vec<AbilitySays>,
    tracks: Vec<TrackKey>,
    rule: Option<TextKey>,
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

    pub fn home(mut self, home: Home) -> Self {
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

    pub fn rule(mut self, lacking: &str) -> Self {
        self.rule = Some(TextKey::parse(lacking).expect("sample key"));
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

    fn home(&self) -> Option<Home> {
        self.home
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
            .map(|text| Arc::new(Lacks(command(), text.clone())) as Arc<dyn KindRule>)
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
