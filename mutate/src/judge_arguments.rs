//! `judge_arguments`: the command line of one judge run, after `cargo`.
//!
//! The same line the bash tool ran: `cargo test --quiet <flags>`. `--quiet` is what makes the log's failure list
//! the compact one `failing_tests` reads; changing it would change what a kill looks like.
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `["test", "--quiet", <flags>...]`.
pub fn judge_arguments(flags: &[std::string::String]) -> std::vec::Vec<std::string::String> {
  let mut arguments = std::vec![
    std::string::String::from("test"),
    std::string::String::from("--quiet")
  ];
  arguments.extend(flags.iter().cloned());
  arguments
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_line_is_test_quiet_then_the_flags_in_order() {
    // Test: with flags `--lib --test suite` the arguments are `test --quiet --lib --test suite`; with none, just
    // `test --quiet`.
    // Justification: `--quiet` is part of the contract with `failing_tests`, and the flags' order is the judge.
    let flags = std::vec![
      "--lib".to_string(),
      "--test".to_string(),
      "suite".to_string()
    ];
    std::assert_eq!(
      super::judge_arguments(&flags),
      std::vec!["test", "--quiet", "--lib", "--test", "suite"]
    );
    std::assert_eq!(super::judge_arguments(&[]), std::vec!["test", "--quiet"]);
  }
}
