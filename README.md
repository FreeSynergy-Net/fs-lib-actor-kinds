# FreeSynergy actor kinds - who can act, as one graph

**A building block that puts the kinds of actors together and refuses the ones that contradict themselves.**

A kind (a human, an AI, a group, a legal form) says only how it differs from the kinds it extends. This library takes these objects and merges each with its parents, once. It is not a program, it holds no data and it defines no kind. The contract it builds against is the crate `fs-kernel-actor-kinds`.

## What it can do today

- Every ancestor once, in the order of declaration, depth first.
- A kind that grants and never has the same ability is refused, with both paths.
- Parents that disagree on home or ActivityStreams 2.0 type are refused unless the kind declares its own.
- Cycles, unknown or refused parents, and kinds without a home or without an ActivityStreams 2.0 type (`Refusal::NoAs2`, K1) are refused; the other kinds are still built. Only the top kind may have neither.
- A home is the name of the module that owns a kind. A kind lives only at a home that a loaded package declares; a package declares only the home of its own installed name; a kind lives where its parents live; the core declares `person`, `group` and `workflow`; a home is declared once.
- A kind that speaks about an ability nobody registered is refused.
- The graph of the built kinds, to draw.
- The built kinds are the contract's directory: abilities of a kind, filters and whether a change of kind may happen.

## What is not there yet

- Nothing keeps actors or changes them; this only answers.
- The base kinds and the legal forms of any country.
- Nothing is published; no version is tagged. Version 0.0.2 is the last release; the content moves at the ReleasedKinds switch.

## Written with an AI

The code of this library is written with an AI (Claude); the commits name it.

## For developers

Licence: MIT OR Apache-2.0.

## Packages (AK-4)

- `Packages::start(&CorePackage)` is the only way in: the core is taken first, then `add` any other `Package`. A refused core is a `CoreRefused`; the host stops.
- The core is data: `data/core.toml` (the cut's table of kinds and abilities), read with `CorePackage::shipped()`; a deployment may give its own text to `CorePackage::from_toml`.
- The floor is code (`src/floor.rs`): `is-human`, `is-ai`, `is-machine` are fixed whatever the file says, must be declared by the core, and `core.human`/`core.ai`/`core.machine` must keep them, or `build` refuses. A kind has one of them at most, and only as - or below - the kind that carries it: a core kind that breaks this stops the host (`CoreRefused::FixedMixed`), a kind of another package is refused and listed (`Refusal::FixedNotCarried`).
- A package named `core` is refused by `add` (`PackageRefused::CoreTwice`): the core comes only through `start`.
- The first package to bring an ability key or a kind key keeps it; a package may only bring kinds named `<package>.<name>`; a package is taken whole or not at all.

