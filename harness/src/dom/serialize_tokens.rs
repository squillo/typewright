//! `serialize_tokens`: the DOM Standard's ordered set serializer: the tokens joined by one space.
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `tokens` joined with a single U+0020 between them.
pub fn serialize_tokens(tokens: &[std::string::String]) -> std::string::String {
  tokens.join(" ")
}

#[cfg(test)]
mod tests {
  #[test]
  fn joins_with_exactly_one_space() {
    // Test: three tokens serialize with one space between, none at the ends; no tokens serialize to ''.
    // Justification: the serialization is what `add` and `remove` write back, so it is also what
    // `getAttribute('class')` returns afterwards.
    let tokens = [
      std::string::String::from("a"),
      std::string::String::from("b"),
      std::string::String::from("c"),
    ];
    std::assert_eq!(super::serialize_tokens(&tokens), "a b c");
    std::assert_eq!(super::serialize_tokens(&[]), "");
  }
}
