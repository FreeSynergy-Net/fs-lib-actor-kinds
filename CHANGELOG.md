# Changelog

Versions follow ADR 0064 (0.0.N). No tag is set by the work branch.

## 0.0.2

This is the LAST release of this repository: the data and the code move into the kernel actor-kinds crates at the switch to `ReleasedKinds`. It is the first release after the home rule.

- Built against the registry contract `fs-kernel-actor-kinds` 0.9.1 (`HomeKey`; `fs-kernel-registry` 0.8.7, `fs-kernel-decision` 0.8.9); tests ported. AI-written (Claude Sonnet 5.5).
- Two kinds as data: `core.module-seat` (the standing of a module's seat or of a neighbour module's read link) and `core.bot-seat` (a program or link connection the system calls a bot, no attestation). Both extend `core.machine`: they are not AI, never act in person, hold no grants of their own, are never admin (the never list is inherited; the home `workflow` too).
- The home rule and the review fixes below, and the machine kinds as data, are part of this release.
- The minimum Rust version (`rust-version`) is 1.95, the floor of the release tool (`data/msrv.toml`).

- Review fixes of the home rule (AI-written, Claude Sonnet 5.5): the home a package may declare is its own NAME, and the name is the INSTALLED identity: `DataPackage::parse(installed, text)` replaces `from_toml` and refuses a file that names another package (`PackageRefused::NameMismatch`); the `module` key and `Package::module` are gone; a package name is taken once (`PackageRefused::PackageTaken`). A kind with homed parents lives where one of them lives (`Refusal::HomeOverridesParent`); a kind without one may name only its package's own home (`Refusal::HomeNotOwn`). Changed (behaviour). The dependency `fs-types` is replaced by `fs-kernel-types` 0.2.5 (one generation).

- Contract `fs-kernel-actor-kinds` 0.9.0 (minimum): the closed `Home` enum is replaced by the checked key `HomeKey`; the data keys `home = "person"` parse into it. Breaking. AI-written (Claude Sonnet 5.5).
- Home rule (design rule): a kind lives at a home that a loaded package declares (`[[home]]` in the package file), else `Refusal::NoHome`; a package declares only the home equal to its own module (`module = "..."` in the file; `Package::module`, `Package::homes` with defaults), the core declares exactly `person`, `group`, `workflow`, fixed in the floor (`CoreRefused::FloorHomeMissing`); a home is declared once (`PackageRefused::HomeTaken`); a foreign home is refused (`PackageRefused::HomeForeign`); a kind inherits the home of its parent. AI-written (Claude Sonnet 5.5).
- Machine kinds as data (CUT-actor-kinds section 10): `core.machine` now extends only `core.actor` (not `core.person`), home `workflow`, says Never `can-log-in`, `can-sign`, `can-be-admin`, `can-own`, `can-be-member`, `holds-grants`, `acts-in-person`; new kinds `core.workflow-run`, `core.event-run`, `core.build-run` extend it (home inherited). `core.module-seat` is not added: its home is not decided. Changed (behaviour): `core.machine` is no longer a person kind. AI-written (Claude Sonnet 5.5).

## 0.0.1 (unreleased)

- `KindRegistry` builds `ResolvedKinds` from `ActorKind` objects; what cannot be built is listed with all its reasons.
- `ResolvedKinds` is the contract's `KindDirectory` (`resolve`, `ability`, `graph`), so `has`, `matches` and `change` of `KindRulings` work on it.
- `KindRegistry::register_ability`; a kind naming an unregistered ability is refused. `KindRegistry::build` consumes the registry.
- `Refusal::NoAs2`: a kind that is not the top one and has no ActivityStreams 2.0 type, own or inherited, is refused (review K1), like `NoHome`.
- Package `core` (AK-4): `Package`, `PackageName`, `DataPackage` (TOML), `CorePackage` (shipped `data/core.toml`), `Packages` (core first, all-or-nothing `add`, `build`), `PackageRefused`, `CoreRefused`. The floor of the fixed abilities is code; a refused core stops the host (K2).
- Review AK-4 (M1, M2): a kind has at most one fixed ability and only from its carrier (`CoreRefused::FixedMixed`, `Refusal::FixedNotCarried`); `Packages::add` refuses a package named `core` (`PackageRefused::CoreTwice`). `said` moved to its own file.
- Built against the contract `fs-kernel-actor-kinds` 0.8.6 (the crate `fs-actor-kinds` was renamed; `fs-types` 0.2). AI-written (Claude Sonnet 5.5).
- Security floor for machines and AIs (AI-written, Claude Sonnet 5.5): a kind that is or extends `core.machine` or `core.ai` and has `acts-in-person`, or that is or extends `core.machine` and has `holds-grants`, is refused (`Refusal::MachineActsInPerson`, `AiActsInPerson`, `MachineHoldsGrants`; a core kind stops the host with `CoreRefused::KindRefused`). A package may only make this stricter. New registry abilities `holds-grants` and `acts-in-person` (not fixed).
- `core.human` grants `acts-in-person` and `holds-grants`; `core.ai` grants `holds-grants` and says Never `acts-in-person` (CUT-actor-kinds section 10.2). Data only. AI-written (Claude Sonnet 5.5).
