//! The typed layer's compile-fail suite: every program under `tests/ui/typed/` must FAIL to compile,
//! with the diagnostic pinned next to it (`*.stderr`).
//!
//! typewright-v1 TW-3. This is the proof the layer's slogan rests on: an ill-typed script has no
//! constructor. A passing case here is a program rustc REFUSED; a case that starts to compile is a
//! hole in a typing rule, and fails this test. A rule without a case here is a comment (the design book
//! ch15 §192). To re-pin after a deliberate change, run the test with `TRYBUILD=overwrite` and read
//! the diff; the diagnostics are rustc's, so they are pinned to the toolchain in
//! `rust-toolchain.toml`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. Nine cases.
//! - 2026-10-22T19:50:00Z @AI(typewright-v1 TW-3): INERT until the typed layer's first green compile:
//!   the crate-level `cfg(any())` below compiles this target to an empty crate (the nine programs
//!   are not even built). Deleting that one line, in the same edit that declares `pub mod typed;`,
//!   re-enables it.
//! - 2026-10-23T00:20:00Z @AI(typewright-v1 TW-3): RE-ENABLED, on the owner's no-workarounds rule (FLEET
//!   134712: a test target kept inert is a disabled test). The nine cases run for real. Until their
//!   `.stderr` files are pinned the target is RED and VISIBLE (trybuild reports a missing pin as a
//!   failure); each diagnostic is then read and checked to be the intended one BEFORE it is pinned.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): the generated markers' cases under `tests/ui/dom/`, run with `dom-all` on.
//! - 2026-11-22T20:14:38Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors, on the owner's ruling "Move it to ui/dom"): the `dom-all` cases are those whose program or pin names a generated path, as `guard_unrelated_class`'s pin now does (comment only; no case or expected value changes here).
//! - 2026-11-23T15:48:22Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Re-pin it" and "Move it to ui/dom"): the `dom-all` cases also take one whose pin otherwise changes with the areas on, as `forge_a_type`'s does now that generated variants named `Ended` exist (comment only; no case changes here).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/typed_compile_fail.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once; no test body or expected value changes otherwise.
//! - 2026-12-03T21:27:44Z @AI(typewright-v1 G7, on the owner's ruling "data_record! macro (Recommended)"): Pin the rejection of unchecked schema and field uses.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:32:22Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): the `ts-rs` cases under `tests/ui/ts_rs/`, run with that feature on.

#[test]
fn ill_typed_scripts_do_not_compile() {
  // Test: each ill-typed program is refused by rustc with its pinned diagnostic.
  // Justification: see the module docs.
  let cases = trybuild::TestCases::new();
  cases.compile_fail("tests/ui/typed/*.rs");
  // The cases whose program or pin names a generated path, or whose pin otherwise changes with the areas that are
  // on, run only with every area on: no pin depends on which areas are.
  #[cfg(feature = "dom-all")]
  cases.compile_fail("tests/ui/dom/*.rs");
  #[cfg(feature = "serde-trace")]
  cases.compile_fail("tests/ui/serde/*.rs");
  #[cfg(feature = "ts-rs")]
  cases.compile_fail("tests/ui/ts_rs/*.rs");
}
