# Open work – fs-lib-actor-kinds

Open items for this repo. Done = tick the line in the same commit that does the work.

- [ ] 21.12. Actor kinds library first release · version 0.0.1 needs review and an allow entry in the registry before publish
- [ ] 21.12. Actor kinds open questions: may a non-top kind have no AS2 type; MarkKey and ActorKindKey must be one key on next/0.7.0; KindRuling and Held to move to decision types · decision-needed (decision needed)
- [ ] 21.12. Actor-kind rules to refusals: AK-7 (home module joins codes into the refusal; register KindRefused); "change(from,to)" in the cut must be corrected · open
- [ ] 21.12. Library steps AK-2 and AK-3b (KindDirectory implementation, KindRulings use); push only after AK-3a landed; one review for both · open (started)
- [ ] 21.12. Actor kinds library fs-lib-actor-kinds · Released contract 0.6.3 work on branch ak-063 (060355f0), local gates and CI green, not landed and not tagged; needs its allow-list line in the registry crate list · proposed repo: fs-lib-actor-kinds (started)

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
- [ ] `check` job is red until `fs-kernel-actor-kinds` 0.8.6 (and `fs-kernel-registry`, `fs-kernel-decision` 0.8.6) are in the index; the repin commit is built against a local patch only.
- [x] 23.12. Machine kinds (CUT-actor-kinds section 10): `core.machine` extends only `core.actor` (home `workflow`, the Never abilities), kinds `core.workflow-run`, `core.event-run`, `core.build-run` added as data; `core.module-seat` split off below · done in c6-n2

- [ ] 23.12. Kind `core.module-seat` (CUT-actor-kinds section 10.3, machine kind naming the caller of a module): its home is NOT decided (C2 leans `packages` or `starter`; the home must be a module that a loaded package declares). Add the kind and the home declaration when decided · open

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Leftovers of 16.12. (wind-down)
- [ ] CS-5: Bind ConsentProof to the confirmed word and a digest of the shown arguments (floor 14); blocked until fs-actor-kinds is ready.
