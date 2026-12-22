<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/typewright-logo-dark.svg">
    <img src="assets/logo/typewright-logo-light.svg" alt="typewright: the t:w seal, a name with its type" width="200">
  </picture>
</p>

<h3 align="center">TypeScript tells you your code <em>looks</em> like it works.<br>typewright makes it <em>prove</em> it.</h3>

<p align="center">Write the program in Rust. If it compiles, typewright prints the TypeScript, and the JavaScript it erases to,<br>and then checks the printed program with tools that are not the printer.</p>

---

## The problem: a type check is a promise nobody keeps

TypeScript's types are erased before a single line runs. A green `tsc` proves the program *agrees with
itself*. It says nothing about the JSON the server actually sent, the element the page actually has, or the
string a visitor actually typed. Every one of these type-checks today:

```ts
const page = (await res.json()) as Page;              // `as` is a promise. Nobody checks it.
document.querySelector('video')!.muted = false;       // `!` silences the null that crashes it.
greeting.innerHTML = 'Hello, ' + visitorName;         // An XSS sink, accepted as a string.
setTimeout("document.title = 'late'", 300);           // A string handler is `eval` with extra steps.
```

`tsc` is happy with all four. All four can fail in production. TypeScript is a very good linter for code that
*looks* right; it was never designed to prove that what runs is what you meant.

## The idea: let a compiler that cannot be talked out of it hold the line

With typewright you do not write TypeScript. You write a Rust program that *builds* one, through typed
builders, and the Rust compiler becomes the gate: no `as`, no `!`, no `any`, no string that turns into code.
What the types cannot make safe is simply not offered. Code you did not build is reached only through a contract
you declare in Rust: the generated typed members for browser and extension APIs, a `ModuleContract` checked by
`narrow` for an imported module or a global the page sets, and decoding for data. There is no untyped call.

This Rust (`src/examples/unmute.rs`): the first click turns on a muted hero video's sound, and a page without
the video must not throw.

```rust
typewright::rust::script::Script::iife(ScriptKind::Classic, PrintStyle::SingleQuote, |b| {
  let document = b.document();
  b.add_event_listener(&document, typewright::rust::click::Click, "event", true, |h, _event| {
    let found = document.query_selector(&h.string("video"))?;   // Ex<Nullable<Element>>: maybe nothing
    let film = h.constant("film", &found)?;
    let film = h.guard_instance_of::<_, typewright::rust::html_video_element::HtmlVideoElement>(&film)?;
    film.set_muted(h, &h.boolean(false))                       // only a proven <video> has `muted`
  })
})
```

prints exactly this TypeScript (and the JavaScript is the same text without the two annotations):

```typescript
(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const film = document.querySelector('video');
    if (!(film instanceof HTMLVideoElement)) {
      return;
    }
    film.muted = false;
  }, true);
})();
```

Skip the guard and the program does not compile; there is no `!` to reach for. The other three lines from the
problem fare the same way:

| What TypeScript accepts | What typewright does instead |
|---|---|
| `(await res.json()) as Page` | `then_decode::<Page>` prints a decoder generated from your Rust data model, and the page renders only after the whole response is validated. A wrong shape takes the failure path; it never becomes a `Page`. |
| `document.querySelector(...)!.muted = false` | A lookup is `Nullable`; calling through it is a compile error (`tests/ui/typed/method_through_nullable.rs`). You narrow it first, and the narrowing is printed. |
| `el.innerHTML = name` | The HTML-parsing sinks are not generated at all. Text goes through one encoder, so a visitor named `</script><script>` stays text (`safe_greeting`). |
| `setTimeout("code", 300)` | A timer takes a Rust closure; a string is a compile error (`tests/ui/typed/timeout_string_handler.rs`). `clearTimeout` takes only a timeout id, `clearInterval` only an interval id. |

## Proven, not believed

A guarantee that is only stated is just another `as`. So typewright does not stop at "it compiles" either.
Every claim is checked by something that can fail, run by a tool that is not the one making the claim.

| Question | Checked by |
|---|---|
| Is the printed program well formed? | An independent parser (`oxc`) compares a structural digest of what the printer meant with what the parser sees, over a generated corpus. |
| Is the JavaScript the real erasure of the TypeScript? | The same oracle erases the TypeScript and compares. |
| Does the program do what it should? | The program runs in an embedded JavaScript engine (Boa) against a small host (DOM, events, Web Storage, cookies, `location`, `window`, `fetch` answered from scripted responses, timers on virtual time, `publish`), and the test reads back what happened. |
| Is the TypeScript strict-clean? | The pinned TypeScript 6.0.3 compiler, run strict with ES2022, the DOM library and the real `@types/chrome`, checks every typed-layer program of the corpus, each file alone beside the declarations of what it imports. Any diagnostic fails `scripts/verify.sh`. Model-layer programs are not checked. |
| Can the tests fail at all? | Mutation gates: the code is broken on purpose, one edit at a time, and the run fails if the tests stay green. A mutant the *compiler* rejects, in exactly the way its row declares, counts as a kill with recorded evidence (`REFUSED`). |
| Did all of that happen on *this* tree? | `mutation-receipt.txt` binds every gate's verdicts to the exact sources and mutant lists; `receipt verify` fails on any drift. |

Anything the host does not implement is absent, not faked: a script that uses it fails with a visible error,
and a `fetch` nobody scripted is refused and recorded, never sent anywhere. (The few `fetch` options that
cannot change a scripted answer are accepted and ignored; the module documentation of
`harness/src/host/mod.rs` lists them.) A green run never claims an API the host does not have.

`publish(name, value)` is a capability of the TEST host only and is never shipped: it sets one named global (a
string that is a valid identifier, never `__proto__`) and throws a `TypeError` when the engine refuses the write.
"Never shipped" is checked for the programs in this repository: every corpus pair is marked as shipped, and the
oracle refuses a shipped pair in which either projection names `publish`.

**What it does not claim.** The model layer under the typed builders does not check that a name is declared
once or before it is used, so a program built there can still print an early syntax error; the book's Body
Model chapter says which gaps the typed layer closes. TypeScript cannot prove a call is pure, and typewright
does not pretend to. The host is small on purpose, and keyboard behaviour and screen-reader output need their
own evidence. No script in this repository is hand-written JavaScript.

> **Status:** open source under the Apache License 2.0 (`LICENSE`, and `license = "Apache-2.0"` in each
> manifest), and on crates.io as [`typewright`](https://crates.io/crates/typewright): add it with `cargo add typewright`.
> Only the library is published; the four verification roots (`harness/`, `oracle/`, `mutate/`, `dom-gen/`) stay
> in the repository with `publish = false`.

## Quick start

```sh
cargo test --test suite -- examples_tour::   # the byte pins of every example, and the check on the block above
cargo test --doc unmute                      # the doctests on the example
bash scripts/verify.sh                       # everything a tree must pass: fmt, lints, tests, docs, wasm, audit, oracle, harness, strict tsc
```

The TypeScript block above is checked by a test: if `unmute` ever prints something else, the test fails, so
this README cannot drift from the code.

## Examples

`src/examples/` holds complete programs: a specimen to read, printed bytes that are pinned, and a program the
Boa harness runs. `src/examples/mod.rs` lists them all. The practical ones, by the problem each solves:

| Example | The problem it solves | Layer |
|---|---|---|
| `unmute` | The first click turns the sound on for an autoplaying muted video, and a page with no video does not throw. | typed |
| `safe_greeting` | A visitor's registered name holding a quote or a script-closing tag stays text. | typed |
| `settings` | A `__proto__` key read from the URL is refused when the program is built. | model |
| `consent_banner` | Ask for cookie consent once, and remember the answer. | typed |
| `theme_toggle` | Dark mode is persisted and announced with `aria-pressed`. | typed |
| `disclosure` | An FAQ button says whether its panel is open (`aria-expanded`) and hides the panel. | typed |
| `autosave` | One save after the last change, not one per change, on virtual time. | typed |
| `load_more` | The next page loads on demand, a failure is visible, and a retry asks for the same page. | typed |

Only `unmute` is typed among the eight original entry points. The six model-layer programs other than `settings` are retired, on the owner's ruling "Approve, retire old later (Recommended)". Their typed replacements are the examples now. They live in the same example modules, their names start with `typed_`, and each builds through `typewright::rust`. Each needs the DOM features it uses, and `typed_load_more` also needs `serde-trace`. `settings` is the one model-layer program left. The six typed programs pass every behaviour vector the originals ran, in Boa. Their shipped and audit TypeScript passed strict checking with TypeScript 6.0.3, ES2022 and the DOM library. The disclosure vectors check attribute state. Browser keyboard behavior and assistive-technology output require separate evidence.

**Sharing types with ts-rs.** The optional `ts-rs` feature (it turns on `serde-trace`) lets a data model whose Rust
type derives both serde and `ts_rs::TS` import ts-rs's declaration instead of declaring it again. ts-rs owns the
shared TypeScript declarations; typewright adds the run-time proof. A shared decode takes a checked bindings root
at the call (`then_decode_shared::<Page>(b, &shared)`, with `shared = TsRsBindings::new("./bindings", config)?`), in
any script, and still decodes with the decoder built from serde's own `Deserialize`. A script built with
`Script::module_iife` prints `import type { Page } from './bindings/Page';`; any other script, which has no top
level to import at, prints `type Page = import('./bindings/Page').Page;` at the top of its IIFE and stays a
script. Before anything is printed, ts-rs's declaration of every type the root
reaches is compared with the serde trace: field names, optionality, enum tags, element and number types. Any
disagreement, such as a `#[ts(rename)]` serde does not see or ts-rs's default `bigint` for a `u64` that the wire
carries as a JSON number, is a build error. The `shared_load` example, its byte pins
(`tests/suite/ts_rs_bindings.rs`) and its Boa vectors (`harness/tests/suite/ts_rs_bindings.rs`) show it end to end;
`shared_load_classic` is the same page as a classic script. The printed TypeScript of both passes strict checking
with TypeScript 6.0.3, ES2022 and the DOM library, beside the files ts-rs exported. The book's Data Model chapter lists the closed mapping of spellings.

The printed TypeScript and JavaScript of each practical example are pinned byte for byte in
`tests/suite/examples_tour.rs`, which also writes each pair for the independent `oxc` check. Each example's
behaviour vectors run in the Boa harness (`harness/tests/suite/examples_tour.rs`). The pins of the six typed
programs run only on a leg that turns their features on, such as `--all-features`. `disclosure` asserts
attribute state only: keyboard use, focus and what a screen reader announces are not tested, so a green run
is not accessibility conformance evidence.

A corpus pair built through the typed layer carries a label beside it, `<name>.<kind>.layer`, holding `typed` on
one line, written by `emit_typed` (`tests/corpus/typed.rs`). The labelled stems are the two `unmute` pairs
(`tour_unmute`), the six typed tour pairs (`typed_tour_<name>`) and every fixture in `tests/suite/` built through `typewright::rust`: those of `typed_script`,
`typed_listeners`, `typed_primary_gate`, `typed_aria`, `typed_conversions`, `dom_members` and `dom_areas`, and the
ones of `foreign_globals` built through `Script`. `settings`, the one model-layer example left, carries no label, and neither do the other model-built or
randomized fixtures, which stay parser and digest coverage. `emit`, the writer of an unlabelled pair, refuses a
module that holds a constant the typed layer declared, so such a fixture cannot be written without its label.
The strict check for the six typed tour programs used TypeScript 6.0.3 with the ES2022 and DOM libraries. An environment-wide compiler verdict requires a run over every labelled stem with its own environment libraries.

## Layout

Four cargo roots support the main library. Each of the five roots has its own lock file. The library has no dependency on the four development tools.

| Path | What it is |
|---|---|
| `.` | The crate: the typed model, the printer, and the vector and host data. No I/O, no clock, no `unsafe`. |
| `oracle/` | The independent `oxc` check. Dev-only. It does not depend on the generator. |
| `harness/` | The Boa harness that runs vectors. Dev-only. |
| `mutate/` | The mutation orchestrator, `typewright-mutate`. Dev-only. |
| `dom-gen/` | The generator checks the DOM markers against pinned TypeScript declarations. Dev-only. |
| `scripts/` | `verify.sh`, `release-gate.sh`, `mutate.sh` and `mutate-all.sh`, and the mutant lists (`mutants*.tsv`) they read; `ts-check.sh`, the strict TypeScript check `verify.sh` runs last, and `ts-tools.sh`, which fetches the compiler it pins. Not a cargo root. |
| `src/examples/` | The worked programs above and the shared kit `l0.rs`. Part of the crate. |

## Verify

```sh
bash scripts/verify.sh                 # the one command that decides whether the repository is ready
bash scripts/mutate-all.sh --list      # every mutation gate, its mutant list and the judge it uses
bash scripts/mutate-all.sh             # run every mutation gate (slow; they edit source files while they run)
bash scripts/mutate.sh                 # one mutant list only (by default scripts/mutants.tsv)
```

`scripts/verify.sh` lists every step, in order, in its header; it also runs the orchestrator's own tests,
including its parity with the bash gate tools. Its last step is the strict TypeScript check of every typed-layer
program the tests wrote (`scripts/ts-check.sh`). The compiler, `@types/chrome` and its one dependency are the
versions `scripts/ts-tools.sh` pins with their hashes. It fetches them into `.gate/ts-tools/` with no system
install, so the first run needs the network. The mutation gates are not part of that run: they
prove the tests can fail, and `scripts/mutate-all.sh` is the command that runs all of them. `scripts/mutate.sh`
runs a single list. The toolchain is pinned by `rust-toolchain.toml`.

## The mutation receipt

A mutation gate run proves the tests can fail, but afterwards nothing tracked says which tree it judged. The
receipt is the tracked file that does: `mutation-receipt.txt` at the repository root records, for every gate, that
every mutant was killed (or is listed as expected to survive) against one exact tree. The file exists at the
repository root; whether it describes a given tree is what `receipt verify` answers, and a tree whose mutant lists
or judged sources have changed since the receipt was written fails it until the receipt is written again.

```sh
cargo run --manifest-path mutate/Cargo.toml --locked -- receipt write --repository . --bash-output FILE
cargo run --manifest-path mutate/Cargo.toml --locked -- receipt verify --repository .
```

- `receipt write` runs after the mutation runs have filled the ledger. For every gate and mutant it recomputes the key
  from the live tree and requires a recorded kill, or a list note saying the mutant is expected to survive. A miss, an
  unreadable record or a survivor refuses and writes nothing. It never runs a mutant. `FILE` is the output of the bash
  tool (`scripts/mutate-all.sh`) for the `mutate` gate; with no default, a stale file is never picked up by accident.
- `receipt verify` needs no ledger. It recomputes the orchestrator's identity, the toolchain and, per gate, the base
  key, the list digest, the row counts and a digest of every row's key and verdict, and compares them with the file.
  It holds the run lock and refuses while a journal entry says a mutation may be live.
- The file is sealed plain lines, not JSON: the header `typewright-mutate receipt v2`, an `instrument` line, a
  `toolchain` line, one tab-separated `gate` line per gate in the gate table's order (name, list, list digest, base,
  rows, killed, expected, `judged_by` as `runner` or `bash:` plus the hash of `mutate/`, row digest) and a final
  `check` line, a checksum of every byte before it. The field set is closed and each receipt has one spelling: an
  unknown version, a missing or extra field, a duplicate, missing or reordered gate, a NUL byte, an oversize file or
  a bad `check` is refused. A new field means a new version.
- `scripts/release-gate.sh` is everything a tree must pass before it is pushed, in one command: `verify.sh`, every
  runner gate with one served kill per gate killed again (`run --reverify 1`), the corpus regenerated from the tree,
  `receipt write` and `receipt verify`, and `receipt verify` again in a fresh export of the commit (no `.git`). It
  never pushes: it prints the commit that is ready, and a person pushes that exact sha.

Exit codes are the names in `mutate/src/gate_exit.rs`: `Ok` 0 (the receipt describes this tree, or was written);
`Failed` 1 (it parses but differs from the tree, or a gate did not hold); `Refused` 2 (no receipt, unreadable or
malformed, a mutant with no recorded kill, no `--bash-output`); `TreeChanged` 5 (the tree changed during the check);
`JournalPending` 6 (a mutation may be live, or another run holds the lock); `ReverifyFailed` 7 (a served kill, run
again, did not die). Several problems at once exit with the largest code.

**What it does not prove.** The receipt is self-consistency plus a sample re-kill, not a signature: `check` is a
checksum anyone can recompute.

- It detects accident, staleness and edits: change one byte of the file, of a judged source or of a mutant list and
  `verify` fails. It does not detect someone who holds the tree and the ledger and runs `receipt write` themselves;
  the re-kill makes that person survive one real run per gate, and only a signature would close it. None is built.
- An `expected` row (a list line with a note) carries no evidence that it ran: the note says so, nothing measured it.
- The `mutate` gate is judged by the bash tool on purpose, so the instrument is not the only judge of its own code.
  Its entry binds only to the hash of `mutate/` when it was written, and its rows are in no ledger, so `verify`
  cannot re-derive them and `--reverify` cannot sample them. A later edit under `mutate/` makes the entry stale.
- The shell glue (`scripts/release-gate.sh`, `scripts/ts-check.sh`, `scripts/ts-tools.sh`, the calls in `scripts/verify.sh`) is not mutation-tested: no mutant list covers it. The strict TypeScript check was shown live once, by hand, with a deliberately mistyped program; no test repeats that.

## The book

`TYPEWRIGHT_BOOK/` is the book for this repository: a chaptered narrative, the fundamentals, and a
reference. It sits at the root of the crate, beside this file, and nothing in the crate reads it, so
moving it changes no code. Start with `TYPEWRIGHT_BOOK/README.md`, which lists every chapter.

| Part | What it holds |
|---|---|
| `1. Getting Started/` | What typewright is, the smallest program end to end, the anatomy of a program, and how to verify one. |
| `2. Fundamentals/` | One concept per chapter: the encoder, validated names, the body model, the printer and its three projections, the typed layer, the typed HTML sink, the vectors and the Boa harness, the independent oracle, and the mutation gates with the receipt. |
| `3. Reference/` | The module map, the error enums, the model and typed-layer reference, each example with the test that pins it, the cargo roots, the commands, the verification ladder and a glossary. |

The book describes what is in the tree and says where a claim has no test behind it. Where this README
and the book disagree, the source wins, and whichever of the two is wrong is a defect to fix. No test reads
the book. The one block a test checks is the quick start above, so a copy of a pinned program in the book is
a copy, and the pin in `tests/suite/examples_tour.rs` is the authority.

## Direction: the TypeScript it prints is functional

This is the vision for the project. **It is not built yet**, and the section after it says exactly what is
missing.

The code typewright emits should be *functional by construction*: not a style the author is asked to follow
and a linter hopes to enforce, but the only thing the builders can express.

- Bindings are `const`. Nothing is reassigned and nothing is mutated in place.
- A function is an expression: an arrow with an expression body, taking values and returning a value.
- Choice is a conditional *expression*, not a statement that assigns in each branch.
- Data is built, not edited: object and array literals and spreads, never a mutation of a value already made.
- Side effects are not scattered through the program. An effect is a typed `Effect` value, and a program has
  one explicit tail that hands them to the outside world.

The enforcement follows the rest of the crate: make the wrong program unrepresentable, then have an
independent tool confirm it on the emitted tree.

1. **Unrepresentable.** The model itself, not an optional layer beside it, has no `let`, no assignment, no
   expression statement and no statement-level branching to build. There is one way to write a program and
   one place that prints it. A compile-fail test per removed construct proves it cannot be written.
2. **Confirmed independently.** The oracle walks the emitted tree and fails if it finds a `let`, an
   assignment or a loop in a program that was built as functional. The check does not trust the builder.
3. **Run.** The same round-trip vectors execute it in Boa, so "functional" never costs "correct".

One honest limit: TypeScript cannot prove that a call is pure. The guarantee is about the *shape* of the
emitted code, which is checkable, not about what a host function does when it is called, which is not. That
is why effects are confined to one edge rather than claimed away.

### What exists today

The model is small and general, and it is not functional yet. It has no classes or `this`,
but it does have `new`, `let`, assignment, expression statements, a statement-level `if`, `for`..`of`, `while`,
`throw` and `try`,
because the host tests that drive a DOM are written with them today. The first functional replacement is in:
choice can be built as a conditional expression, `test ? consequent : alternate`. Nothing above is enforced
today. Those constructs are removed last: first the functional replacements are added, then everything that
builds with the old ones moves over, and only then do the old ones go.

`settings`, the one model-layer example left, does not spell the old constructs itself. It builds its two
expression statements only through `run` in `src/examples/l0.rs`, and it builds no statement-level `if`. Four
functions there (`run`, `set`, `cell` and `replace`) are the migration points, the one place in the examples
where the removal described above lands. Since the six model-layer tour programs were retired, `settings` is
the only example that calls one of them.

The typed layer writes one reassignment, and only one: the sealed timer cell (the owner's ruling "Sealed timer cell
(Recommended)"). A debounce clears the timeout the last call scheduled and schedules another, so the id has to
outlive the call that made it, and no `const` can hold it. `Block::timer_cell` declares `let timer: number = 0;`,
and the cell's only operations are restart, `clearTimeout(timer); timer = setTimeout(...);`, and cancel,
`clearTimeout(timer);`. Its value is never an `Ex`, so nothing reads, passes or narrows it, and the one value
ever assigned to it is the id `setTimeout` just gave. Every other binding the typed layer writes is a `const`.
This is the exception to "Bindings are `const`" above, and the only one.
