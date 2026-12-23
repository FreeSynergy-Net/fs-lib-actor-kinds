//! What no package may give to a machine or an AI.
//!
//! Pattern: Specification - a table of "kinds under this carrier must never have this ability", held in code as a
//! floor: a package may say Never to more, never Grant what is listed here.

use fs_kernel_actor_kinds::{AbilityKey, ActorKindKey, ResolvedKind};
use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CheckedName;

use crate::Refusal;

/// Pattern: Specification - one floor line: under `carrier` the kind never has `ability`; `refusal` says so.
struct Line {
    carrier: &'static str,
    ability: &'static str,
    refusal: fn() -> Refusal,
}

/// The floor lines. A new one is a new row, no new branch.
const LINES: [Line; 3] = [
    Line {
        carrier: "core.machine",
        ability: "acts-in-person",
        refusal: || Refusal::MachineActsInPerson,
    },
    Line {
        carrier: "core.ai",
        ability: "acts-in-person",
        refusal: || Refusal::AiActsInPerson,
    },
    Line {
        carrier: "core.machine",
        ability: "holds-grants",
        refusal: || Refusal::MachineHoldsGrants,
    },
];

/// Pattern: Specification - the machine and AI floor.
pub(crate) struct MachineFloor;

impl MachineFloor {
    /// Every floor line `kind` breaks: it is, or descends from, the carrier and has the ability.
    pub(crate) fn broken_by(kind: &ResolvedKind) -> Vec<Refusal> {
        LINES
            .iter()
            .filter(|line| {
                let carrier = ActorKindKey::parse(line.carrier).expect("floor key");
                let ability = AbilityKey::parse(line.ability).expect("floor key");
                (kind.key() == &carrier || kind.ancestors().contains(&carrier))
                    && kind.has(&ability) == Answer::Yes
            })
            .map(|line| (line.refusal)())
            .collect()
    }
}
