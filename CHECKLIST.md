# Open work – fs-lib-actor-kinds

Open items for this repo. Done = tick the line in the same commit that does the work.

- [ ] 21.12. Actor kinds library first release · version 0.0.1 needs review and an allow entry in the registry before publish
- [ ] 21.12. Actor kinds open questions: may a non-top kind have no AS2 type; MarkKey and ActorKindKey must be one key on next/0.7.0; KindRuling and Held to move to decision types · decision-needed (decision needed)
- [ ] 21.12. Actor-kind rules to refusals: AK-7 (home module joins codes into the refusal; register KindRefused); "change(from,to)" in the cut must be corrected · open
- [x] 21.12. Library steps AK-2 and AK-3b (KindDirectory implementation, KindRulings use); push only after AK-3a landed; one review for both · open (started) · done 22.12. (landed on main bd8b1bb1: directory, core package AK-4, machine/AI floor)
- [ ] 21.12. Actor kinds library fs-lib-actor-kinds · Released contract 0.6.3 work on branch ak-063 (060355f0), local gates and CI green, not landed and not tagged; needs its allow-list line in the registry crate list · proposed repo: fs-lib-actor-kinds (started) · outdated 22.12.: branch ak-063 is superseded by ak4-core on main (bd8b1bb1); the first release still needs review and the allow entry (line 5)

## Review AK-4 (Opus 10.12.2026)

- [ ] C1 (contract, before AK-7) the rule "a fixed ability only by descent from its carrier, one per kind" as a row in the `fs-actor-kinds` directory kit, so no other directory can skip it.
- [ ] C2 (before AK-6) move `Package` and `PackageName` into `fs-actor-kinds` as an additive trait; this lib implements it (country crates must not depend on this implementation).
- [ ] C3 `KindRegistry` is public and builds a directory with no floor; make it `pub(crate)` (tests through `Packages` or a `testing` feature) or gate it in AK-7.
- [ ] C4 floor for the core `never` lines: `core.ai` and `core.machine` keep `never can-be-admin` even in a deployment core (defence in depth).
- [ ] C5 all-or-none in `Packages::add` relies on `Keyed::key` answering the same twice; a lying code `Package` can be half-registered. Check the key once.
- [ ] C7 `PackageName::owns` returns a bare `bool`, `PackageRefused::Unreadable` carries bare text: return `Answer`, carry a reason object.
- [ ] Contract doc of `ResolvedKind::as2_type`: "None only for the top kind" (repo fs-kernel-interfaces).
- [ ] Texts of the keys `ability.*` and `actor-kind.core.*` (text objects) are not written.
- [ ] CI caller pin: the gate pin 2a63db92 lacks the configs (nextest, deny); bump when the next pin exists.
- [x] `check` job is red until `fs-kernel-actor-kinds` 0.8.6 (and `fs-kernel-registry`, `fs-kernel-decision` 0.8.6) are in the index; the repin commit is built against a local patch only. · done 22.12. (0.8.6 indexed, repin builds from the registry, no local patch; CI green on bd8b1bb1)
- [ ] Machine kinds (CUT-actor-kinds section 10), BLOCKED: the contract enum `Home` is replaced by the checked key `HomeKey` (interfaces next/0.9, 50b33a23 + N1 3ee49a22) and the crate needs its own 0.9.0 release + the N2 rows here (a package declares only its own module name; core fixed person/group/workflow; unknown / taken / foreign home refused; a kind extending core.human inherits person); homes: workflow runs = `workflow` (C9), `core.module-seat` home asked from C2. Old text: `Home` of the contract was closed to Person and Group, so `core.machine` cannot leave `core.person` (a kind with no home is refused, `NoHome`). Needs a home for the module that owns runs (contract change, `fs-kernel-actor-kinds`), then: `core.machine` extends only `core.actor` with `never can-be-member, can-log-in, can-sign, can-be-admin, can-own, holds-grants, acts-in-person`; new kinds `core.workflow-run`, `core.event-run`, `core.build-run`, `core.module-seat`.
