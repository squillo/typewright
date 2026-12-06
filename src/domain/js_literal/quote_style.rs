//! Which quote a printed string literal uses: single, double or template.
//!
//! The quote is a typed choice, never a character a caller passes, so a literal cannot be opened with
//! one quote and escaped for another. `Double` output for a hazard-free string is byte-identical to
//! `serde_json::to_string`; `Single` is the quote of the `SingleQuote` print style; `Template` additionally escapes
//! `` ` `` and `${` so the literal never interpolates.
//!
//! A template literal is an expression, never a property name: an object literal's key is an
//! identifier, a string literal or a numeric literal (ECMA-262 Object Initializer,
//! `LiteralPropertyName`). `for_property_key` is the one rule that maps a value style to the style
//! a string-literal KEY is printed in, so no printer that writes object keys decides it again.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. Three styles; `quote_char` and `all`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `for_property_key` (a `Template` key prints
//!   as `Double`, because a template literal is never a property name).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): the doc names the print style by its new name (`PrintStyle::SingleQuote`, `PrintStyle::DoubleQuote`); docs only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The quote a string literal is printed with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuoteStyle {
  /// `'…'`: escapes `'`, leaves `"` and `` ` `` raw.
  Single,
  /// `"…"`: escapes `"`, leaves `'` and `` ` `` raw; equals `serde_json::to_string` on hazard-free text.
  Double,
  /// `` `…` ``: escapes `` ` `` and the `$` of every `${`, leaves both other quotes raw.
  Template,
}

impl QuoteStyle {
  /// The character that opens and closes a literal of this style.
  pub const fn quote_char(self) -> char {
    match self {
      QuoteStyle::Single => '\'',
      QuoteStyle::Double => '"',
      QuoteStyle::Template => '`',
    }
  }

  /// Every style, in declaration order (a test walks all three).
  pub const fn all() -> [QuoteStyle; 3] {
    [QuoteStyle::Single, QuoteStyle::Double, QuoteStyle::Template]
  }

  /// The style an object literal's string KEY is printed in when its values use `self`: the same
  /// quote, except that `Template` keys print as `Double`, because a template literal is never a
  /// property name: an object literal with a template-literal key is a SyntaxError.
  pub const fn for_property_key(self) -> QuoteStyle {
    match self {
      QuoteStyle::Single => QuoteStyle::Single,
      QuoteStyle::Double | QuoteStyle::Template => QuoteStyle::Double,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_style_names_its_own_quote() {
    // Test: the quote characters are the three JavaScript string delimiters, all distinct.
    // Justification: the encoder escapes exactly the active style's quote, so a wrong pairing is a breakout.
    std::assert_eq!(
      super::QuoteStyle::quote_char(super::QuoteStyle::Single),
      '\''
    );
    std::assert_eq!(
      super::QuoteStyle::quote_char(super::QuoteStyle::Double),
      '"'
    );
    std::assert_eq!(
      super::QuoteStyle::quote_char(super::QuoteStyle::Template),
      '`'
    );
    std::assert_eq!(super::QuoteStyle::all().len(), 3);
  }

  #[test]
  fn a_property_key_is_never_a_template_literal() {
    // Test: single and double keep their quote; template maps to double.
    // Justification: a template-literal key is a SyntaxError, so no style may print one.
    std::assert_eq!(
      super::QuoteStyle::for_property_key(super::QuoteStyle::Single),
      super::QuoteStyle::Single
    );
    std::assert_eq!(
      super::QuoteStyle::for_property_key(super::QuoteStyle::Double),
      super::QuoteStyle::Double
    );
    std::assert_eq!(
      super::QuoteStyle::for_property_key(super::QuoteStyle::Template),
      super::QuoteStyle::Double
    );
  }
}
