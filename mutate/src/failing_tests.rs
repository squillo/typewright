//! `failing_tests`: the names of the tests a `cargo test` log reports as failed.
//!
//! libtest ends a failing binary with a block that starts `failures:` and lists each failed test by name on
//! its own line, indented four spaces. (The detail block before it also starts `failures:`, but is followed by
//! `---- name stdout ----`, so it is skipped.) A crash prints no such list, which is the point of reading it.
//!
//! Revision History
//! - 2026-10-26T05:00:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T05:30:00Z @AI(typewright-v1 P14 phase 1): simplified to a scan with no index juggling: the `next.max(at + 1)` could not change a result, and the blank-line skip after the heading was dead for libtest's real format (the compact list follows its heading immediately), so it is gone and a blank after the heading now ends the list.
//! - 2026-10-26T06:20:00Z @AI(typewright-v1 P14 phase 1): tests of the four-space indent and the whitespace-only line that ends a list (gate findings FT02, FT05), and that a blank right after the heading is no list.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The failed test names in `log`, in order, without repeats. The compact list follows its `failures:` heading
/// immediately (as libtest prints it, checked against the captured logs), so a heading followed by anything else
/// (the detail block's blank line and `---- name stdout ----`) contributes nothing.
pub fn failing_tests(log: &str) -> std::vec::Vec<std::string::String> {
  let lines: std::vec::Vec<&str> = log.lines().collect();
  let mut names: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  for (at, line) in lines.iter().enumerate() {
    if *line != "failures:" {
      continue;
    }
    for candidate in &lines[at + 1..] {
      if !candidate.starts_with("    ") || candidate.trim().is_empty() {
        break;
      }
      let name = std::string::String::from(candidate.trim());
      if !names.contains(&name) {
        names.push(name);
      }
    }
  }
  names
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_real_failed_log_names_its_one_failing_test() {
    // Test: the captured log of a run with one failing test yields exactly that test's name.
    // Justification: this is real `cargo test --quiet` output (tests/logs/failed.log), so the parser is checked
    // against the format cargo prints and not against my memory of it.
    std::assert_eq!(
      super::failing_tests(include_str!("../tests/logs/failed.log")),
      std::vec!["tests::fails_on_purpose".to_string()]
    );
  }

  #[test]
  fn a_log_without_a_failure_list_names_nothing() {
    // Test: the passed log, the aborted log (a crash prints no list) and the compile-error log yield no names.
    // Justification: the aborted log is the case that matters: the run died and failed no named test, and a
    // reader that guessed a name from anywhere else would call the crash a kill.
    for log in [
      include_str!("../tests/logs/passed.log"),
      include_str!("../tests/logs/aborted.log"),
      include_str!("../tests/logs/nocompile.log"),
      "",
    ] {
      std::assert_eq!(
        super::failing_tests(log),
        std::vec::Vec::<std::string::String>::new()
      );
    }
  }

  #[test]
  fn several_failures_and_several_blocks_are_collected_in_order_without_repeats() {
    // Test: two tests in one list and a second binary's block with one new and one repeated name give three
    // names in order.
    // Justification: a mutant often breaks several tests, and cargo prints one block per failing binary.
    let log = "failures:\n\n---- a stdout ----\nboom\n\nfailures:\n    a\n    b\n\ntest result: FAILED. x\n\
               failures:\n    b\n    c\n\ntest result: FAILED. y\n";
    std::assert_eq!(
      super::failing_tests(log),
      std::vec!["a".to_string(), "b".to_string(), "c".to_string()]
    );
  }

  #[test]
  fn only_four_space_indented_lines_under_failures_are_names() {
    // Test: an unindented line, a deeper-indented panic message line and a `failures:` with nothing under it add
    // no names.
    // Justification: the detail block holds free text (panic messages, a test's own prints); only the compact
    // list is a list of names.
    let log = "failures:\n\n---- t stdout ----\n    not a name, this is the detail block\n\nfailures:\nplain\n\nfailures:\n";
    std::assert_eq!(
      super::failing_tests(log),
      std::vec::Vec::<std::string::String>::new()
    );
  }

  #[test]
  fn three_spaces_do_not_make_a_name_and_a_blank_line_ends_the_list() {
    // Test: a line indented three spaces under the heading is not a name; in a list `a`, a line of only spaces,
    // `b`, only `a` is collected, because the whitespace-only line ends the list.
    // Justification: libtest indents names four spaces exactly, and a list ends at its first line that is not a
    // name; a looser reading would collect an empty "name" or a stray line as a failing test and call a crash a
    // kill. (Found by the gate: the indent width and the blank-line end were each unchecked.)
    std::assert_eq!(
      super::failing_tests("failures:\n   three\n"),
      std::vec::Vec::<std::string::String>::new()
    );
    std::assert_eq!(
      super::failing_tests("failures:\n    a\n    \n    b\n"),
      std::vec!["a".to_string()]
    );
  }

  #[test]
  fn a_blank_line_straight_after_the_heading_means_there_is_no_compact_list() {
    // Test: `failures:` then a blank line then an indented name yields nothing.
    // Justification: this PINS the simplification made while planning the mutants: libtest prints the compact
    // list immediately after its heading (see tests/logs/failed.log), so a blank after the heading is the detail
    // block, never a list. If a future libtest changed the format, the real-log test above fails first and the
    // classification degrades to Crashed (never to a false kill).
    std::assert_eq!(
      super::failing_tests("failures:\n\n    a\n"),
      std::vec::Vec::<std::string::String>::new()
    );
  }
}
