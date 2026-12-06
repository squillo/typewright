//! `killers_text`: the tests that killed a mutant, as the shipped tool printed them after `by:`.
//!
//! The first twelve names, each followed by one space, then `(+N more)` if there were more; or the tool's own words
//! when no test was named. The twelve-name cap is `mutate.sh`'s (a longer list drowned the line, a shorter one cut
//! the names that sort last).
//!
//! Revision History
//! - 2026-10-28T10:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// How many names are shown.
const SHOWN: usize = 12;

/// The text after `by:` for `tests`.
pub fn killers_text(tests: &[std::string::String]) -> std::string::String {
  if tests.is_empty() {
    return std::string::String::from(
      "(no failing test named: a crash or a signal; treat as suspect)",
    );
  }
  let names: std::string::String = tests
    .iter()
    .take(SHOWN)
    .map(|name| std::format!("{name} "))
    .collect();
  if tests.len() > SHOWN {
    std::format!("{names}(+{} more)", tests.len() - SHOWN)
  } else {
    names
  }
}

#[cfg(test)]
mod tests {
  fn names(count: usize) -> std::vec::Vec<std::string::String> {
    (1..=count).map(|n| std::format!("t{n}")).collect()
  }

  #[test]
  fn up_to_twelve_names_are_each_followed_by_a_space_and_nothing_more() {
    // Test: one name is `t1 `; twelve names end `t12 ` with no `(+`.
    // Justification: the trailing space is the shipped tool's (awk's `printf "%s "`), kept so the lines agree.
    std::assert_eq!(super::killers_text(&names(1)), "t1 ");
    let twelve = super::killers_text(&names(12));
    std::assert!(
      twelve.starts_with("t1 t2 ") && twelve.ends_with("t12 "),
      "{twelve}"
    );
    std::assert!(!twelve.contains("(+"), "{twelve}");
  }

  #[test]
  fn past_twelve_the_rest_is_counted_not_listed() {
    // Test: thirteen names show twelve and `(+1 more)`; twenty show twelve and `(+8 more)`; the thirteenth name is
    // not in the text.
    // Justification: the cap and the count are the format; an off-by-one in either hides or invents a test.
    let thirteen = super::killers_text(&names(13));
    std::assert!(thirteen.ends_with("t12 (+1 more)"), "{thirteen}");
    std::assert!(!thirteen.contains("t13"), "{thirteen}");
    std::assert!(super::killers_text(&names(20)).ends_with("t12 (+8 more)"));
  }

  #[test]
  fn no_named_test_says_so_in_the_shipped_tools_words() {
    // Test: an empty list gives the "(no failing test named: ...)" text.
    // Justification: a kill that names no test is suspect and must read as suspect.
    std::assert_eq!(
      super::killers_text(&[]),
      "(no failing test named: a crash or a signal; treat as suspect)"
    );
  }
}
