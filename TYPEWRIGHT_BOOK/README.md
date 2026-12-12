# TYPEWRIGHT_BOOK — The typewright Book

The narrative, fundamentals and reference for **typewright**: typed Rust builders that print
TypeScript, and the JavaScript that TypeScript erases to. The public book has three numbered parts. Its reference sections have stable numbers.

It describes what is in the repository today, read from the source, the tests and the scripts.
Where the source states a limit, the chapter states it too. Where a claim has no test behind it,
the chapter says so, or the claim is not in the chapter.

## Where this book lives

`TYPEWRIGHT_BOOK/` sits at the root of the crate, beside `README.md`, so it travels with the
crate when the repository is cut. Two repository tests read this path. One resolves names in Rust samples.
The other checks the public tree for underscore-prefixed paths.

## How to read it

| Tier | Directory | What it holds |
|---|---|---|
| 1 | `1. Getting Started/` | What typewright is, the smallest program end to end, the anatomy of a program, and how to verify one. Start here. |
| 2 | `2. Fundamentals/` | One concept per chapter: the encoder, validated names, the body model, the printer and its three projections, the typed layer, the typed HTML sink, the vectors and the Boa harness, the independent oracle, the mutation gates, writing a test, the Svelte component printer, the data model, the Rust front end, environments and the capability audit, and foreign globals and script loading. Flat `N.` files. |
| 3 | `3. Reference/` | Numbered topic directories; `§N.M` resolves to `3. Reference/N. <Topic>/M. <Chapter>.md`. Module map, error enums, the examples with the test that pins each, the cargo roots, the commands, the verification ladder, the glossary. |

Read the four Getting Started chapters in order, then Fundamentals 1 to 5, which are the
generator. Chapters 6 to 9 are what stands behind the generator's claims. Reference is for
looking things up.

## Relationship to the other surfaces of the repository

| Surface | Role |
|---|---|
| `README.md` (crate root) | The short statement of what the repository does, the quick start, the example table and the layout. Its quick start and its example table are checked against the code by a test (`tests/suite/examples_tour.rs`, `the_readme_quick_start_is_the_unmute_program`). |
| `src/**` `//!` and `///` docs | The authority on each item. This book summarises them and links nothing into them; where the two disagree, the source wins and the book is the defect. |
| `src/examples/` | Complete programs, shared by the byte pins and the Boa vectors. Reference §2.0 and §2.1 list each with the test that pins it. |
| `tests/` | Byte pins, properties, compile-fail cases, the corpus writer. |
| `oracle/`, `harness/`, `mutate/`, `dom-gen/` | Four dev-only cargo roots provide the independent check, the Boa harness, the mutation orchestrator and the DOM generator. |
| `scripts/` | `verify.sh`, `release-gate.sh`, `mutate.sh`, `mutate-all.sh` and the mutant lists; `ts-check.sh` and `ts-tools.sh`, the strict TypeScript check and its pinned tools. Not a cargo root. |
| `TYPEWRIGHT_BOOK/` (this) | The narrative, fundamentals and reference. |

## Status of what the chapters describe

Every numbered chapter describes what exists in the tree. Planned work does not appear in them:
it is tracked outside the book, one item at a time, each saying what exists today, what is
missing and what proof it will need.

What the repository is not, stated once so no chapter has to repeat it:

- It is unpublished. Its licence is Apache-2.0 (`LICENSE` at the repository root); the manifest's
  `license` and `publish` keys are the current statement.
- The six typed tour replacements have a strict TypeScript 6.0.3 check for each shipped and audit projection. Their behavior evidence comes from the Boa vectors. Browser behavior requires a browser run.
- The default typed layer has a small DOM vocabulary. Feature flags enable generated areas of lib.dom. The model layer checks names
  and shapes, not types; the typed-layer guarantees do not cover programs built from it.
- A green run is not accessibility conformance evidence, and no chapter claims one.

## Citation resolution

A code citation pins its section number. Published sections keep their numbers. `3. Reference/0. Doctrine/` is reserved from the outset so the §0
space stays free for doctrine pins; new Reference topics start at higher ordinals.

## Working material

Authoring rules, the audit of the chapters' claims and the list of planned work are kept in
underscore-prefixed directories beside the chapters. They are working material for the maintainers,
not part of the book, and a public cut of the book leaves them out. Nothing in a numbered chapter
depends on them, and no numbered chapter links to them.

## The chapters

Every chapter listed here is written; none is a stub. Not written, on purpose: `3. Reference/0. Doctrine/`
holds only a placeholder, reserved so that the `0.` space stays free for doctrine pins. Not written
because the work is planned and not built: everything tracked as planned work.

### 1. Getting Started

- [0. What is typewright](./1.%20Getting%20Started/0.%20What%20is%20typewright.md)
- [1. The Quick Start](./1.%20Getting%20Started/1.%20The%20Quick%20Start.md)
- [2. Anatomy of a Program](./1.%20Getting%20Started/2.%20Anatomy%20of%20a%20Program.md)
- [3. Verifying a Program](./1.%20Getting%20Started/3.%20Verifying%20a%20Program.md)

### 2. Fundamentals

- [1. The One Encoder](./2.%20Fundamentals/1.%20The%20One%20Encoder.md)
- [2. Validated Names](./2.%20Fundamentals/2.%20Validated%20Names.md)
- [3. The Body Model](./2.%20Fundamentals/3.%20The%20Body%20Model.md)
- [4. The One Printer and Three Projections](./2.%20Fundamentals/4.%20The%20One%20Printer%20and%20Two%20Projections.md)
- [5. The Typed Layer](./2.%20Fundamentals/5.%20The%20Typed%20Layer.md)
- [6. The Typed HTML Sink](./2.%20Fundamentals/6.%20The%20Typed%20HTML%20Sink.md)
- [7. Vectors and the Boa Harness](./2.%20Fundamentals/7.%20Vectors%20and%20the%20Boa%20Harness.md)
- [8. The Independent Oracle](./2.%20Fundamentals/8.%20The%20Independent%20Oracle.md)
- [9. Mutation Gates and the Receipt](./2.%20Fundamentals/9.%20Mutation%20Gates%20and%20the%20Receipt.md)
- [10. Writing a Test](./2.%20Fundamentals/10.%20Writing%20a%20Test.md)
- [11. The Svelte Component Printer](./2.%20Fundamentals/11.%20The%20Svelte%20Component%20Printer.md)
- [12. The Data Model](./2.%20Fundamentals/12.%20The%20Data%20Model.md)
- [13. The Rust Front End](./2.%20Fundamentals/13.%20The%20Rust%20Front%20End.md)
- [14. Environments and the Audit](./2.%20Fundamentals/14.%20Environments%20and%20the%20Audit.md)
- [15. Foreign Globals and Script Loading](./2.%20Fundamentals/15.%20Foreign%20Globals%20and%20Script%20Loading.md)
- [16. Reading Data from the Wire](./2.%20Fundamentals/16.%20Reading%20Data%20from%20the%20Wire.md)

### 3. Reference

- [1.0 Module Map](./3.%20Reference/1.%20The%20Crate/0.%20Module%20Map.md)
- [1.1 Error Reference](./3.%20Reference/1.%20The%20Crate/1.%20Error%20Reference.md)
- [1.2 Body Model Reference](./3.%20Reference/1.%20The%20Crate/2.%20Body%20Model%20Reference.md)
- [1.3 Typed Layer Reference](./3.%20Reference/1.%20The%20Crate/3.%20Typed%20Layer%20Reference.md)
- [1.4 Vector and Host Data Reference](./3.%20Reference/1.%20The%20Crate/4.%20Vector%20and%20Host%20Data%20Reference.md)
- [2.0 The Practical Examples](./3.%20Reference/2.%20Examples/0.%20The%20Practical%20Examples.md)
- [2.1 The Specimens](./3.%20Reference/2.%20Examples/1.%20The%20Specimens.md)
- [3.0 The Cargo Roots](./3.%20Reference/3.%20Repository/0.%20The%20Cargo%20Roots.md)
- [3.1 Commands](./3.%20Reference/3.%20Repository/1.%20Commands.md)
- [3.2 The Verification Ladder](./3.%20Reference/3.%20Repository/2.%20The%20Verification%20Ladder.md)
- [3.3 Release Checklist](./3.%20Reference/3.%20Repository/3.%20Release%20Checklist.md)
- [4.0 Glossary](./3.%20Reference/4.%20Glossary/0.%20Glossary.md)
