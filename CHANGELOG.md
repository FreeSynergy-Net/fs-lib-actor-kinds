# Changelog

Versions follow ADR 0064 (0.0.N). No tag is set by the work branch.

## 0.0.1 (unreleased)

- `KindRegistry` builds `ResolvedKinds` from `ActorKind` objects; what cannot be built is listed with all its reasons.
- `ResolvedKinds` is the contract's `KindDirectory` (`resolve`, `ability`, `graph`), so `has`, `matches` and `change` of `KindRulings` work on it.
- `KindRegistry::register_ability`; a kind naming an unregistered ability is refused. `KindRegistry::build` consumes the registry.
- `Refusal::NoAs2`: a kind that is not the top one and has no ActivityStreams 2.0 type, own or inherited, is refused (review K1), like `NoHome`.
- Package `core` (AK-4): `Package`, `PackageName`, `DataPackage` (TOML), `CorePackage` (shipped `data/core.toml`), `Packages` (core first, all-or-nothing `add`, `build`), `PackageRefused`, `CoreRefused`. The floor of the fixed abilities is code; a refused core stops the host (K2).
- Review AK-4 (M1, M2): a kind has at most one fixed ability and only from its carrier (`CoreRefused::FixedMixed`, `Refusal::FixedNotCarried`); `Packages::add` refuses a package named `core` (`PackageRefused::CoreTwice`). `said` moved to its own file.
- Built against the contract `fs-actor-kinds` 0.7.0.
