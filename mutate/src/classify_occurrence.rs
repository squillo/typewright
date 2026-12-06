//! `classify_occurrence`: is an occurrence code, a comment, or in the test module?
//!
//! The rule is the shipped pre-flight's, kept exactly so every row it accepted is accepted here: a line whose
//! first non-blank characters are `//` is a comment; a line below the first line that starts with
//! `mod tests {` is the test module; anything else is code. That check came out of a real finding: mutant
//! `TB03` of the fetch list edited a DOC COMMENT on the M1 (its fragment occurred first in the module's
//! preamble), which can only "survive".
//!
//! KNOWN LIMIT, stated so nobody trusts this more than it deserves: an occurrence AFTER code on the same line
//! (`foo(); // old`) is classified by the line's start and so counts as code. Reading to the `//` would
//! misclassify the many fragments that contain `//` inside a string (`"https://..."`), which is worse. Block
//! comments (`/* ... */`) are not recognised at all (the house style has none). Only a
//! parse of the file would be exact.
//!
//! Revision History
//! - 2026-10-26T04:55:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T06:20:00Z @AI(typewright-v1 P14 phase 1): a test that a code line starting with one slash is code, the block-comment limit stated (gate finding CO02).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The kind of place `position` is in `text`.
pub fn classify_occurrence(
  text: &str,
  position: &crate::position::Position,
) -> crate::code_position::CodePosition {
  let on_a_comment_line = text
    .split('\n')
    .nth(position.line - 1)
    .is_some_and(|line| line.trim_start().starts_with("//"));
  if on_a_comment_line {
    return crate::code_position::CodePosition::Comment;
  }
  let test_module_line = text
    .split('\n')
    .position(|line| line.starts_with("mod tests {"))
    .map(|index| index + 1);
  match test_module_line {
    std::option::Option::Some(first) if position.line > first => {
      crate::code_position::CodePosition::TestModule
    }
    _ => crate::code_position::CodePosition::Code,
  }
}

#[cfg(test)]
mod tests {
  type Kind = crate::code_position::CodePosition;

  fn kind_of(text: &str, needle: &str, nth: usize) -> Kind {
    let at = crate::locate_nth::locate_nth(text, needle, nth);
    match at {
      std::option::Option::Some(position) => super::classify_occurrence(text, &position),
      std::option::Option::None => std::panic!("no occurrence {nth} of {needle:?}"),
    }
  }

  #[test]
  fn a_comment_line_is_a_comment_whatever_its_indentation_or_slashes() {
    // Test: `//`, `///`, `//!` and an indented `//` line each classify as a comment; the same fragment on a
    // code line is code.
    // Justification: the TB03 finding. A doc comment that quotes the code is the commonest place a fragment
    // first occurs.
    let text = "// old\n/// old\n//! old\n    // old\nold();\n";
    for nth in 1..=4 {
      std::assert_eq!(kind_of(text, "old", nth), Kind::Comment, "occurrence {nth}");
    }
    std::assert_eq!(kind_of(text, "old", 5), Kind::Code);
  }

  #[test]
  fn everything_below_the_first_mod_tests_line_is_the_test_module() {
    // Test: an occurrence above `mod tests {` is code; below it is the test module; the line `mod tests {` itself
    // is code (the test module starts after it).
    // Justification: a mutant inside a test changes the judge, not the subject; it can only make a test fail
    // for a reason unrelated to the code it claims to test.
    let text = "fn a() { x }\nmod tests {\n  fn t() { x }\n}\n";
    std::assert_eq!(kind_of(text, "x", 1), Kind::Code);
    std::assert_eq!(kind_of(text, "x", 2), Kind::TestModule);
    std::assert_eq!(kind_of("mod tests { x }\n", "x", 1), Kind::Code);
  }

  #[test]
  fn only_a_line_that_starts_with_mod_tests_opens_the_test_module() {
    // Test: an indented `mod tests {` and a `mod tests_extra {` do not open it; a comment mentioning it does not.
    // Justification: the rule is "starts with `mod tests {`" exactly (the shipped one); loosening it would
    // reclassify real code as test code and silently drop mutants from the gate.
    let text = "  mod tests {\nmod tests_extra {\n// mod tests {\nx\n";
    std::assert_eq!(kind_of(text, "x", 1), Kind::Code);
  }

  #[test]
  fn a_code_line_that_starts_with_one_slash_is_code() {
    // Test: a line that begins with a single `/` (a division continued onto its own line) is code, not a comment.
    // Justification: only `//` opens a comment; `/` is an operator. (Found by the gate: matching a lone `/`
    // passed every other test, and would silently drop mutants on such lines from the gate as NoOps.)
    std::assert_eq!(kind_of("let r = a\n  / old;\n", "old", 1), Kind::Code);
    std::assert_eq!(kind_of("/* old */\n", "old", 1), Kind::Code);
  }

  #[test]
  fn a_comment_after_code_on_the_same_line_counts_as_code_the_known_limit() {
    // Test: `foo(); // old` classifies as code.
    // Justification: this PINS the documented limit; if the rule is ever made exact (a parse), this test is the
    // one to change, on purpose.
    std::assert_eq!(kind_of("foo(); // old\n", "old", 1), Kind::Code);
  }
}
