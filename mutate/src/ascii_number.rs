//! `ascii_number`: a non-negative whole number, written only with ASCII digits.
//!
//! Rust's own `parse::<u64>()` also takes a leading `+`, which a ledger record, a command-line count and a limit
//! must not: `+5`, ` 5` and `5 ` are all refused here. The empty string is refused too. One place, so every reader
//! of a count (the record decoder, the argument parser) agrees on what a number is.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW, extracted from `record_decode` (which now calls it) so the argument parser shares the one definition.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `text` as a number, if it is one or more ASCII digits and fits in a `u64`.
pub fn ascii_number(text: &str) -> std::option::Option<u64> {
  if !text.bytes().all(|byte| byte.is_ascii_digit()) {
    return std::option::Option::None;
  }
  text.parse::<u64>().ok()
}

#[cfg(test)]
mod tests {
  #[test]
  fn plain_digits_are_a_number_including_zero_and_the_largest_u64() {
    // Test: `0`, `7`, `007` and `18446744073709551615` parse to 0, 7, 7 and u64::MAX.
    // Justification: these are the values counts and limits actually take.
    std::assert_eq!(super::ascii_number("0"), std::option::Option::Some(0));
    std::assert_eq!(super::ascii_number("7"), std::option::Option::Some(7));
    std::assert_eq!(super::ascii_number("007"), std::option::Option::Some(7));
    std::assert_eq!(
      super::ascii_number("18446744073709551615"),
      std::option::Option::Some(u64::MAX)
    );
  }

  #[test]
  fn anything_else_is_not_a_number() {
    // Test: the empty string, `+5`, `-5`, ` 5`, `5 `, `5x`, `0x10`, a number one past u64::MAX and a non-ASCII digit
    // (an Arabic-Indic five) are each `None`.
    // Justification: a count that arrives from a file or an argument is untrusted input; `parse` alone would
    // accept `+5`, and the empty string must not become zero.
    for text in [
      "",
      "+5",
      "-5",
      " 5",
      "5 ",
      "5x",
      "0x10",
      "18446744073709551616",
      "\u{0665}",
    ] {
      std::assert_eq!(
        super::ascii_number(text),
        std::option::Option::None,
        "{text:?}"
      );
    }
  }
}
