//! Why a kind was not built.
//!
//! Pattern: Result Object - a refusal carries what it is about.

use std::fmt;

use fs_kernel_actor_kinds::{AbilityKey, ActorKindKey, HomeKey};

/// Pattern: Value Object - a way through the graph, from a kind to one it extends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindPath(Vec<ActorKindKey>);

impl KindPath {
    pub(crate) fn new(steps: Vec<ActorKindKey>) -> Self {
        Self(steps)
    }

    /// The kinds on the way, the starting one first.
    #[must_use]
    pub fn steps(&self) -> &[ActorKindKey] {
        &self.0
    }
}

impl fmt::Display for KindPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, step) in self.0.iter().enumerate() {
            if n > 0 {
                f.write_str(" > ")?;
            }
            step.fmt(f)?;
        }
        Ok(())
    }
}

/// Pattern: Result Object - one reason a kind is refused. The reasons are those of the fixed resolution steps.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// The object's registry key is not the text of its kind key.
    KeyMismatch,
    /// It is not the top kind and extends nothing.
    NoParent,
    /// It is the top kind and extends something.
    TopExtends,
    /// A parent nobody registered.
    UnknownParent(ActorKindKey),
    /// A parent that is itself refused.
    ParentRefused(ActorKindKey),
    /// It extends itself, over this way (it starts and ends with the kind).
    Cycle(KindPath),
    /// It names an ability nobody registered (or one registered under another key).
    UnknownAbility(AbilityKey),
    /// An ability is both granted and never had.
    Conflict {
        /// The ability.
        ability: AbilityKey,
        /// The way to the kind that grants it.
        grant_path: KindPath,
        /// The way to the kind that says never.
        never_path: KindPath,
    },
    /// It has a fixed ability (is-human, is-ai, is-machine) without descending from the kind that carries it, or
    /// more than one of them.
    FixedNotCarried,
    /// A machine kind (`core.machine` or below) has `acts-in-person`: a machine never acts as a person.
    MachineActsInPerson,
    /// An AI kind (`core.ai` or below) has `acts-in-person`: an AI never acts as a person.
    AiActsInPerson,
    /// A machine kind (`core.machine` or below) has `holds-grants`: a machine never holds grants of its own.
    MachineHoldsGrants,
    /// No home, neither its own nor from a parent.
    NoHome,
    /// These two parents have different homes and the kind declares none.
    HomeUndecided(ActorKindKey, ActorKindKey),
    /// The kind names a home that none of its parents has: a kind with homed parents lives where they live.
    HomeOverridesParent(HomeKey),
    /// The kind has no homed parent and names a home that is not its package's own (the core: not a home of the floor).
    HomeNotOwn(HomeKey),
    /// No `ActivityStreams` 2.0 type, neither its own nor from a parent.
    NoAs2,
    /// These two parents have different `ActivityStreams` 2.0 types and the kind declares none.
    As2Undecided(ActorKindKey, ActorKindKey),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyMismatch => f.write_str("kind-key-mismatch"),
            Self::NoParent => f.write_str("kind-no-parent"),
            Self::TopExtends => f.write_str("kind-top-extends"),
            Self::UnknownParent(parent) => write!(f, "kind-unknown-parent: {parent}"),
            Self::ParentRefused(parent) => write!(f, "kind-parent-refused: {parent}"),
            Self::UnknownAbility(ability) => write!(f, "kind-unknown-ability: {ability}"),
            Self::Cycle(way) => write!(f, "kind-cycle: {way}"),
            Self::Conflict {
                ability,
                grant_path,
                never_path,
            } => write!(
                f,
                "kind-ability-conflict: {ability} granted by {grant_path}, never by {never_path}"
            ),
            Self::FixedNotCarried => f.write_str("kind-fixed-not-carried"),
            Self::MachineActsInPerson => f.write_str("kind-machine-acts-in-person"),
            Self::AiActsInPerson => f.write_str("kind-ai-acts-in-person"),
            Self::MachineHoldsGrants => f.write_str("kind-machine-holds-grants"),
            Self::NoHome => f.write_str("kind-no-home"),
            Self::HomeOverridesParent(home) => write!(f, "kind-home-overrides-parent: {home}"),
            Self::HomeNotOwn(home) => write!(f, "kind-home-not-own: {home}"),
            Self::NoAs2 => f.write_str("kind-no-as2"),
            Self::HomeUndecided(a, b) => write!(f, "kind-home-undecided: {a}, {b}"),
            Self::As2Undecided(a, b) => write!(f, "kind-as2-undecided: {a}, {b}"),
        }
    }
}

/// Pattern: Result Object - a kind that was not built, with every reason found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindRefused {
    kind: ActorKindKey,
    reasons: Vec<Refusal>,
}

impl KindRefused {
    pub(crate) fn new(kind: ActorKindKey, reasons: Vec<Refusal>) -> Self {
        Self { kind, reasons }
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> &ActorKindKey {
        &self.kind
    }

    /// Why; never empty.
    #[must_use]
    pub fn reasons(&self) -> &[Refusal] {
        &self.reasons
    }
}
