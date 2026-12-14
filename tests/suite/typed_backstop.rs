//! The sealed macros' backstop, BUILT: a source, contract or entry that bypasses `script_url!`, `hook_contract!` or
//! `hook_entry!` through `typewright::__private` skips the macro's check at `cargo check`, and must still fail the
//! build, at the assert `Block::load_script`, `Block::export_hooks` or `HookWrites::set` makes after
//! monomorphization.
//!
//! Such an assert fails only `cargo build`: `cargo check` does not monomorphize. trybuild checks a suite with no pass
//! case and builds one that has one, so this suite is its own `TestCases` with one pass case
//! (`tests/ui/backstop/declared_through_the_macros.rs`), apart from `typed_compile_fail`'s check-mode cases. The
//! mutation judges skip `typed_compile_fail::` but run this module: it is what kills a mutant that weakens a
//! backstop, which no other test can see.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. One pass case and four bypasses, one per backstop.

#[test]
fn a_bypassed_seal_still_fails_the_build() {
  // Test: the pass case builds and runs; each bypass with a refused URL, digest, global or name fails the build with
  // its pinned diagnostic, the assert in the builder that would have used it.
  // Justification: the seal is public in `__private`, so the run-time refusals the macros replaced need a backstop a
  // hand-written seal cannot skip; see the module docs.
  let cases = trybuild::TestCases::new();
  cases.pass("tests/ui/backstop/declared_through_the_macros.rs");
  cases.compile_fail("tests/ui/backstop/unchecked_*.rs");
}
