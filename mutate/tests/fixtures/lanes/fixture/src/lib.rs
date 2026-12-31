//! The fixture the mutation orchestrator's tests judge (typewright-v1 P14).
//!
//! `double` is the code a mutant edits. Its one test uses the argument 2, on purpose: for 2, `x * 2` and `x + 2`
//! are the same number, so the mutant `x * 2` to `x + 2` SURVIVES this test, which is exactly the kind of
//! blind spot the gate exists to find, and the fixture needs one survivor that is genuinely a survivor.
//!
//! The three features below add a test (or a compile error) so each outcome a judge can have is reproducible
//! without editing a file; see Cargo.toml.
//!
//! Revision History
//! - 2026-10-26T04:30:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T10:00:00Z @AI(typewright-v1 P14 phase 2): `environment_gate`, a second test that fails only when
//!   `MUTATE_FIXTURE_FAIL` is set; the four logs under `mutate/tests/logs` were captured again from this fixture.
//! - 2026-10-28T18:00:00Z @AI(typewright-v1 P14 phase 4): the `needs_env` feature and its test `needs_environment`, which fails unless `MUTATE_FIXTURE_NEEDS` is set (appended after the other tests, so no earlier line moved and the captured logs still match).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Twice `x`.
pub fn double(x: i32) -> i32 {
  x * 2
}

#[cfg(test)]
mod tests {
  #[test]
  fn doubles_two() {
    // Test: `double(2)` is 4.
    // Justification: the one honest test of the fixture; it cannot tell `x * 2` from `x + 2` (both are 4 at 2).
    assert_eq!(super::double(2), 4);
  }

  #[test]
  fn environment_gate() {
    // Test: fails if the variable `MUTATE_FIXTURE_FAIL` is set, and passes otherwise.
    // Justification: lets the orchestrator's end-to-end test prove that the environment it gives a judge really
    // reaches the tests being judged (the oracle gate's judge depends on exactly that for its corpus paths).
    assert!(
      std::env::var_os("MUTATE_FIXTURE_FAIL").is_none(),
      "MUTATE_FIXTURE_FAIL is set"
    );
  }

  #[cfg(feature = "fail")]
  #[test]
  fn fails_on_purpose() {
    // Test: asserts a wrong value, so the run fails with this test named.
    // Justification: the ordinary way a test notices a broken program.
    assert_eq!(super::double(2), 5);
  }

  #[cfg(feature = "abort")]
  #[test]
  fn aborts_on_purpose() {
    // Test: kills its own process.
    // Justification: a crash is NOT a failed assertion. The process dies with no failure list, which is what a
    // stack overflow, an out-of-memory kill or a native abort look like to the judge's caller.
    std::process::abort();
  }

  #[cfg(feature = "nocompile")]
  compile_error!("the fixture does not compile on purpose");

  #[cfg(feature = "needs_env")]
  #[test]
  fn needs_environment() {
    // Test: fails unless the variable `MUTATE_FIXTURE_NEEDS` is set.
    // Justification: the reverse of `environment_gate`. With the variable given, the unmutated tree passes; a judge
    // run WITHOUT it fails this test, so a runner that dropped the environment for its mutants (but not its baseline)
    // would read every mutant as killed, which is exactly what the oracle gate's corpus variables would do.
    assert!(
      std::env::var_os("MUTATE_FIXTURE_NEEDS").is_some(),
      "MUTATE_FIXTURE_NEEDS is not set"
    );
  }
}
