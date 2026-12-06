//! `replace_nth`: the text with the nth occurrence of a fragment replaced.
//!
//! One difference from the awk tool, on purpose: the text is returned byte for byte except for the one
//! replacement. The awk tool re-printed every line with a newline, so a file without a final newline gained one
//! in the mutated copy. The original is restored from its own bytes either way; this just never touches a byte
//! it was not asked to.
//!
//! Revision History
//! - 2026-10-26T04:50:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `text` with the `nth` (1-based) occurrence of `old` replaced by `new`, or `None` if there is no such
/// occurrence.
pub fn replace_nth(
  text: &str,
  old: &str,
  new: &str,
  nth: usize,
) -> std::option::Option<std::string::String> {
  let at = crate::locate_nth::locate_nth(text, old, nth)?;
  let mut mutated = std::string::String::with_capacity(text.len() - old.len() + new.len());
  mutated.push_str(&text[..at.offset]);
  mutated.push_str(new);
  mutated.push_str(&text[at.offset + old.len()..]);
  std::option::Option::Some(mutated)
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_chosen_occurrence_changes_and_every_other_byte_stays() {
    // Test: replacing the 2nd "x" in "x\nx x" gives "x\ny x"; the 1st gives "y\nx x"; the 3rd "x x" -> "x\nx y".
    // Justification: a mutant is ONE edit; replacing every occurrence, or the wrong one, tests a different
    // program from the one the row describes.
    std::assert_eq!(
      super::replace_nth("x\nx x", "x", "y", 2),
      std::option::Option::Some("x\ny x".to_string())
    );
    std::assert_eq!(
      super::replace_nth("x\nx x", "x", "y", 1),
      std::option::Option::Some("y\nx x".to_string())
    );
    std::assert_eq!(
      super::replace_nth("x\nx x", "x", "y", 3),
      std::option::Option::Some("x\nx y".to_string())
    );
  }

  #[test]
  fn a_missing_occurrence_is_none_and_a_text_without_a_final_newline_stays_without_one() {
    // Test: occurrence 4 of 3 is None; occurrence 0 is None; "a b" with the last "b" replaced stays "a c" with
    // no newline added.
    // Justification: "no such place" must be a value the caller refuses (NotApplied), never a silent no-op
    // that reads as a surviving mutant; and the bytes outside the edit must be untouched.
    std::assert_eq!(
      super::replace_nth("x x x", "x", "y", 4),
      std::option::Option::None
    );
    std::assert_eq!(
      super::replace_nth("x", "x", "y", 0),
      std::option::Option::None
    );
    std::assert_eq!(
      super::replace_nth("a b", "b", "c", 1),
      std::option::Option::Some("a c".to_string())
    );
  }

  #[test]
  fn the_replacement_may_be_longer_shorter_or_empty_and_multibyte_text_is_cut_on_a_boundary() {
    // Test: replacing "é" (2 bytes) by "ab", "ab" by "", and a one-byte fragment before a multibyte character
    // all give the expected text without panicking.
    // Justification: offsets are bytes; a replacement that changes the length, or that sits beside multi-byte
    // text, is where a character-versus-byte mix-up would cut inside a character and panic.
    std::assert_eq!(
      super::replace_nth("é-é", "é", "ab", 2),
      std::option::Option::Some("é-ab".to_string())
    );
    std::assert_eq!(
      super::replace_nth("xaby", "ab", "", 1),
      std::option::Option::Some("xy".to_string())
    );
    std::assert_eq!(
      super::replace_nth("a€", "a", "bb", 1),
      std::option::Option::Some("bb€".to_string())
    );
  }
}
