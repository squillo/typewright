//! `parse_tokens`: the DOM Standard's ordered set parser for a token-list attribute.
//!
//! The text is split on ASCII whitespace (tab, line feed, form feed, carriage return, space; not the
//! vertical tab) and a token that repeats keeps only its first place. `class="a b a"` is the set `a b`.
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The tokens of `text`, in order of first occurrence.
pub fn parse_tokens(text: &str) -> std::vec::Vec<std::string::String> {
  let mut tokens: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  for token in text
    .split(|character: char| character.is_ascii_whitespace())
    .filter(|token| !token.is_empty())
  {
    if !tokens.iter().any(|known| known == token) {
      tokens.push(std::string::String::from(token));
    }
  }
  tokens
}

#[cfg(test)]
mod tests {
  #[test]
  fn splits_on_every_ascii_whitespace_and_keeps_first_occurrences() {
    // Test: tab, line feed, form feed, carriage return and space all separate tokens, runs of them are
    // one separator, and a repeated token keeps its first place.
    // Justification: this is the one parser every `classList` call starts from; a split on a single space
    // would treat `a<TAB>b` as one token.
    std::assert_eq!(
      super::parse_tokens(" a\tb\nc\x0Cd\re  a b "),
      std::vec!["a", "b", "c", "d", "e"]
    );
  }

  #[test]
  fn the_vertical_tab_and_non_ascii_space_are_not_separators() {
    // Test: U+000B and U+00A0 stay inside a token.
    // Justification: the standard's whitespace is the five ASCII characters only; `char::is_whitespace`
    // would split on both.
    std::assert_eq!(
      super::parse_tokens("a\x0Bb\u{a0}c"),
      std::vec!["a\x0Bb\u{a0}c"]
    );
  }

  #[test]
  fn empty_and_blank_text_have_no_tokens() {
    // Test: '' and a string of separators parse to the empty set.
    // Justification: an element with `class=""` has an empty list, not one empty token.
    std::assert!(super::parse_tokens("").is_empty());
    std::assert!(super::parse_tokens(" \t\n").is_empty());
  }
}
