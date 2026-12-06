//! `literal_variant`: the Rust variant that names a string literal.
//!
//! A literal is folded like a type name, with every character that cannot be in an identifier read as a word break:
//! `"f32-planar"` is `F32Planar`, `"characterData"` is `CharacterData` and `"application/xhtml+xml"` is
//! `ApplicationXhtmlXml`. A name that would start with a digit gets `N` (`"1d"` is `N1d`), and the empty literal
//! is `Empty` (the owner's ruling "N prefix, Empty"). Each variant's doc names its exact text, so the name never has to
//! carry it.
//!
//! Revision History
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "N prefix, Empty"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The variant naming the literal `text`.
pub fn literal_variant(text: &str) -> std::string::String {
  let folded = crate::fold_type_name::fold_type_name(
    &text.replace(|character: char| !character.is_ascii_alphanumeric(), "_"),
  );
  if folded.is_empty() {
    std::string::String::from("Empty")
  } else if folded.starts_with(|character: char| character.is_ascii_digit()) {
    std::format!("N{folded}")
  } else {
    folded
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_literal_folds_to_upper_camel_with_n_before_a_digit_and_empty_for_nothing() {
    // Test: dashes, slashes, pluses and camel case break words; an all-capital word is folded like a type name's
    // acronym; a leading digit gets `N`; the empty literal is `Empty`.
    // Justification: a variant must be a Rust identifier in UpperCamel case (rustc and clippy refuse the others
    // under `-D warnings`), and the names must be the ones the owner ruled.
    for (text, variant) in [
      ("f32-planar", "F32Planar"),
      ("characterData", "CharacterData"),
      ("application/xhtml+xml", "ApplicationXhtmlXml"),
      ("SHA-256", "Sha256"),
      ("1d", "N1d"),
      ("2d-array", "N2dArray"),
      ("", "Empty"),
      ("auto", "Auto"),
    ] {
      std::assert_eq!(super::literal_variant(text), variant, "{text}");
    }
  }
}
