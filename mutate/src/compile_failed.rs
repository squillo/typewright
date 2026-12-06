//! `compile_failed`: does a `cargo test` log show a compile error?
//!
//! The same three line shapes the bash tool's regular expression matched (`error: could not compile`,
//! `error: aborting`, and `error[E` followed by digits and `]`), read line by line.
//!
//! Revision History
//! - 2026-10-26T05:00:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether `log` has a line that reports a compile error.
pub fn compile_failed(log: &str) -> bool {
  log.lines().any(|line| {
    line.starts_with("error: could not compile")
      || line.starts_with("error: aborting")
      || line.strip_prefix("error[E").is_some_and(|rest| {
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        digits > 0 && rest[digits..].starts_with(']')
      })
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_three_shapes_are_compile_errors_and_ordinary_output_is_not() {
    // Test: `error: could not compile`, `error: aborting` and `error[E0308]: ...` each match; a normal test
    // log, a line that merely contains the words, `error[E]` (no digits) and `error[Ex1]` do not.
    // Justification: these are the shapes the shipped tool matched, and a false match turns a real kill into
    // INVALID (a mutant that "tested nothing"), which is how a gate loses a finding.
    for yes in [
      "error: could not compile `x` (lib test) due to 1 previous error",
      "error: aborting due to 2 previous errors",
      "error[E0308]: mismatched types",
      "error[E0433]: failed to resolve",
    ] {
      std::assert!(super::compile_failed(yes), "{yes}");
    }
    for no in [
      "test result: ok. 3 passed",
      "the message says error: could not compile",
      "  error: could not compile (indented)",
      "error[E]: no digits",
      "error[Ex1]: not a code",
      "",
    ] {
      std::assert!(!super::compile_failed(no), "{no}");
    }
  }

  #[test]
  fn a_compile_error_anywhere_in_a_multi_line_log_is_found() {
    // Test: the error is on the third line of a log.
    // Justification: cargo prints the diagnostic and the "could not compile" summary after other output.
    std::assert!(super::compile_failed(
      "warning: x\n\nerror: could not compile `y` due to 1 previous error\n"
    ));
  }
}
