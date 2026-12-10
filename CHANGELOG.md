# Changelog

Versions follow ADR 0064 (0.0.N). No tag is set by the work branch.

## 0.0.1 (unreleased)

- `KindRegistry` builds `ResolvedKinds` from `ActorKind` objects; what cannot be built is listed with all its reasons.
- `ResolvedKinds` is the contract's `KindDirectory` (`resolve`, `ability`, `graph`), so `has`, `matches` and `change` of `KindRulings` work on it.
- `KindRegistry::register_ability`; a kind naming an unregistered ability is refused. `KindRegistry::build` consumes the registry.
- `Refusal::NoAs2`: a kind that is not the top one and has no ActivityStreams 2.0 type, own or inherited, is refused (review K1), like `NoHome`.
- Built against the contract `fs-actor-kinds` 0.7.0.
