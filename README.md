# typewright

Typed Rust builders that print TypeScript, and the JavaScript that TypeScript erases to.

If the Rust compiles, the script it prints is well formed: an identifier is a validated type, a string is
encoded by one encoder, and a program is a value you build, never a string you concatenate. No script in
this repository is hand-written JavaScript.

> **Status:** private and unpublished. The manifest says `license = "LicenseRef-Proprietary"` and
> `publish = false`, and the licence is decided at the publish step. This is an interim README: it describes
> what the repository does today and, separately and plainly marked, where it is going. The full statement of
> the guarantee and its known limits is written when the project is prepared for release.

## Why it is built the way it is

TypeScript's types are erased before anything runs, so a type that checks says nothing about what the
emitted program does. typewright therefore does not stop at "it type-checks". Every claim is checked by
something that can fail, by a tool that is not the one making the claim.

| Question | Checked by |
|---|---|
| Is the printed program well formed? | An independent parser (`oxc`) compares a structural digest of what the printer meant with what the parser sees, over a generated corpus. |
| Is the JavaScript the real erasure of the TypeScript? | The same oracle erases the TypeScript and compares. |
| Does the program do what it should? | The program runs in an embedded JavaScript engine (Boa) against a small host (DOM, events, Web Storage, cookies, `location`, `window`, `fetch` answered from scripted responses, timers on virtual time), and the test reads back what happened. |
| Can the tests fail at all? | Mutation gates: the code is broken on purpose, one edit at a time, and the run fails if the tests stay green. |

Anything the host does not implement is absent, not faked: a script that uses it fails with a visible error,
and a `fetch` nobody scripted is refused and recorded, never sent anywhere. (The few `fetch` options that
cannot change a scripted answer are accepted and ignored; the module documentation of
`harness/src/host/mod.rs` lists them.) A green run never claims an API the host does not have.

## Quick start

The smallest example is `unmute` (`src/examples/unmute.rs`). A page autoplays a muted hero video, and
browsers generally refuse to play sound before a gesture, so the visitor's first click must turn the sound
on; a page whose `video` is missing, or is not a video, must not throw. The program is built only through the
typed layer and prints this TypeScript:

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

The JavaScript is the same text with `: MouseEvent` and `: void` removed. The builder calls that produce this
text are in `src/examples/unmute.rs`. A test reads this file and fails if the block above stops being the
program that example prints, so the quick start cannot drift from the code.

```sh
cargo test --test examples_tour    # the byte pins of every example, and the check on the block above
cargo test --doc unmute            # the doctests on the example
```

## Examples

`src/examples/` holds complete programs: a specimen to read, printed bytes that are pinned, and a program the
Boa harness runs. `src/examples/mod.rs` lists them all. The practical ones, by the problem each solves:

| Example | The problem it solves | Layer |
|---|---|---|
| `unmute` | The first click turns the sound on for an autoplaying muted video, and a page with no video does not throw. | typed |
| `safe_greeting` | A visitor's registered name holding a quote or a script-closing tag stays text. | model |
| `settings` | A `__proto__` key read from the URL is refused when the program is built. | model |
| `consent_banner` | Ask for cookie consent once, and remember the answer. | model |
| `theme_toggle` | Dark mode is persisted and announced with `aria-pressed`. | model |
| `disclosure` | An FAQ button says whether its panel is open (`aria-expanded`) and hides the panel. | model |
| `autosave` | One save after the last change, not one per change, on virtual time. | model |
| `load_more` | The next page loads on demand, a failure is visible, and a retry asks for the same page. | model |

Only `unmute` is typed: it is built through `domain::typed`, where a mistyped program does not compile (the
cases under `tests/ui/typed/`). The other seven are model-layer programs: they are built from the body model
(`domain::ts_module`) through a small shared kit, `src/examples/l0.rs`, and the typed-layer claims do not
cover them. What covers them is the printer's well-formedness (the `oxc` parse-back and the erasure check) and
their Boa vectors. None of them is claimed to be `tsc`-clean, and none has been run in a browser.

The printed TypeScript and JavaScript of each practical example are pinned byte for byte in
`tests/examples_tour.rs`, which also writes each pair for the independent `oxc` check. Each example's
behaviour vectors run in the Boa harness (`harness/tests/suite/examples_tour.rs`). `disclosure` asserts
attribute state only: keyboard use, focus and what a screen reader announces are not tested, so a green run
is not accessibility conformance evidence.

## Layout

Four cargo roots, each with its own lock. The three dev roots are never dependencies of the crate.

| Path | What it is |
|---|---|
| `.` | The crate: the typed model, the printer, and the vector and host data. No I/O, no clock, no `unsafe`. |
| `oracle/` | The independent `oxc` check. Dev-only. It does not depend on the generator. |
| `harness/` | The Boa harness that runs vectors. Dev-only. |
| `mutate/` | The mutation orchestrator, `typewright-mutate`. Dev-only. |
| `scripts/` | `verify.sh`, `mutate.sh` and `mutate-all.sh`, and the mutant lists (`mutants*.tsv`) they read. Not a cargo root. |
| `src/examples/` | The worked programs above and the shared kit `l0.rs`. Part of the crate. |

## Verify

```sh
bash scripts/verify.sh                 # the one command that decides whether the repository is ready
bash scripts/mutate-all.sh --list      # every mutation gate, its mutant list and the judge it uses
bash scripts/mutate-all.sh             # run every mutation gate (slow; they edit source files while they run)
bash scripts/mutate.sh                 # one mutant list only (by default scripts/mutants.tsv)
```

`scripts/verify.sh` lists every step, in order, in its header; it also runs the orchestrator's own tests,
including its parity with the bash gate tools. The mutation gates are not part of that run: they
prove the tests can fail, and `scripts/mutate-all.sh` is the command that runs all of them. `scripts/mutate.sh`
runs a single list. The toolchain is pinned by `rust-toolchain.toml`.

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

The model is small and general, and it is not functional yet. It has no loops, classes, `this`, `new`,
`throw` or `try`, but it does have `let`, assignment, expression statements and a statement-level `if`,
because the host tests that drive a DOM are written with them today. The first functional replacement is in:
choice can be built as a conditional expression, `test ? consequent : alternate`. Nothing above is enforced
today. Those constructs are removed last: first the functional replacements are added, then everything that
builds with the old ones moves over, and only then do the old ones go.

The seven model-layer examples do not spell the old constructs themselves. Each builds a `let`, an assignment
or an expression statement only through four named functions in `src/examples/l0.rs` (`run`, `set`, `cell`
and `replace`), and none of the seven builds a statement-level `if`: choice is a conditional expression. Those
four functions are the migration points, the one place in the examples where the removal described above lands.
