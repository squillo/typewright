# typewright

Typed Rust builders that print TypeScript, and the JavaScript that TypeScript erases to.

If the Rust compiles, the script it prints is well formed: an identifier is a validated type, a string is
encoded by one encoder, and a program is a value you build, never a string you concatenate. No script in
this repository is hand-written JavaScript.

> **Status:** private, unlicensed and unpublished. The licence is decided at the publish step. This is an
> interim README: it describes what the repository does today and, separately and plainly marked, where it is
> going. The full statement of the guarantee and its known limits is written when the project is prepared
> for release.

## Why it is built the way it is

TypeScript's types are erased before anything runs, so a type that checks says nothing about what the
emitted program does. typewright therefore does not stop at "it type-checks". Every claim is checked by
something that can fail, by a tool that is not the one making the claim.

| Question | Checked by |
|---|---|
| Is the printed program well formed? | An independent parser (`oxc`) compares a structural digest of what the printer meant with what the parser sees, over a generated corpus. |
| Is the JavaScript the real erasure of the TypeScript? | The same oracle erases the TypeScript and compares. |
| Does the program do what it should? | The program runs in an embedded JavaScript engine (Boa) against a small host (DOM, events, Web Storage, cookies, `location`, timers on virtual time), and the test reads back what happened. |
| Can the tests fail at all? | Mutation gates: the code is broken on purpose, one edit at a time, and the run fails if the tests stay green. |

Anything the host does not implement is absent, not faked: a script that uses it fails with a visible error.
A green run never claims an API the host does not have.

## Layout

Three cargo roots, each with its own lock, so the engine-linking roots never become dependencies of the crate.

| Root | What it is |
|---|---|
| `.` | The crate: the typed model, the printer, and the vector and host data. No I/O, no clock, no `unsafe`. |
| `oracle/` | The independent `oxc` check. Dev-only. It does not depend on the generator. |
| `harness/` | The Boa harness that runs vectors. Dev-only. |

## Verify

```sh
bash scripts/verify.sh      # format, clippy, tests, docs, wasm32, cargo-deny, oracle, harness
bash scripts/mutate.sh      # the mutation gates (slow; they edit source files while they run)
```

`scripts/verify.sh` lists every step and every mutation list in its header. The toolchain is pinned by
`rust-toolchain.toml`.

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
