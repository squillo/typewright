//! `crash_hint`: how cargo says the test process died, when it says.
//!
//! When a test binary dies, cargo prints `process didn't exit successfully: <path> (signal: 6, SIGABRT: process
//! abort signal)` or `(exit status: N)`. The parenthesised part is the useful half, and it is only a hint for
//! the report: nothing is decided from it.
//!
//! Revision History
//! - 2026-10-26T05:00:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T06:20:00Z @AI(typewright-v1 P14 phase 1): a test with parentheses in the path and an earlier line about a process (gate findings CH02, CH03).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The parenthesised cause on cargo's `process didn't exit successfully` line, if there is one.
pub fn crash_hint(log: &str) -> std::option::Option<std::string::String> {
  let line = log
    .lines()
    .find(|line| line.contains("process didn't exit successfully"))?;
  let open = line.rfind('(')?;
  let close = line.rfind(')')?;
  if close > open + 1 {
    std::option::Option::Some(std::string::String::from(&line[open + 1..close]))
  } else {
    std::option::Option::None
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_real_abort_log_yields_its_signal() {
    // Test: the captured abort log yields `signal: 6, SIGABRT: process abort signal`.
    // Justification: real cargo output (tests/logs/aborted.log), so the line is parsed as cargo prints it,
    // including a path with its own punctuation before the cause.
    std::assert_eq!(
      super::crash_hint(include_str!("../tests/logs/aborted.log")),
      std::option::Option::Some("signal: 6, SIGABRT: process abort signal".to_string())
    );
  }

  #[test]
  fn an_exit_status_cause_a_log_without_the_line_and_an_empty_pair_of_parentheses() {
    // Test: `(exit status: 1)` is returned; the passed log has no hint; `()` and an unclosed `(` give none.
    // Justification: the hint is optional, and a malformed line must give none rather than a wrong slice.
    std::assert_eq!(
      super::crash_hint("process didn't exit successfully: `/x/y` (exit status: 1)"),
      std::option::Option::Some("exit status: 1".to_string())
    );
    std::assert_eq!(
      super::crash_hint(include_str!("../tests/logs/passed.log")),
      std::option::Option::None
    );
    std::assert_eq!(
      super::crash_hint("process didn't exit successfully: ()"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::crash_hint("process didn't exit successfully: (open"),
      std::option::Option::None
    );
  }

  #[test]
  fn the_cause_is_the_last_parenthesis_pair_on_the_right_line_even_when_the_path_has_parentheses() {
    // Test: with a path containing `(y)` before the cause, and an earlier line that merely contains the word
    // `process`, the hint is still the cause on the `process didn't exit successfully` line.
    // Justification: build directories can contain parentheses, and other lines mention processes; the hint is
    // only useful if it is the cause. (Found by the gate: taking the FIRST parenthesis, or any line with the word
    // `process`, passed every other test, because the captured log's path has no parentheses.)
    let log =
      "processing 3 items\nprocess didn't exit successfully: `/x (y)/z --quiet` (exit status: 2)\n";
    std::assert_eq!(
      super::crash_hint(log),
      std::option::Option::Some("exit status: 2".to_string())
    );
  }
}
