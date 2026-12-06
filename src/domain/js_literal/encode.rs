//! THE ONE ENCODER, value form: one JavaScript string literal as a new `String`.
//!
//! typewright-v1 plan D5, the design book ch15 §527 "The one encoder". This is a thin value-in, value-out
//! wrapper over the writer form (`encode_into`), which holds the only escape table; nothing here
//! decides an escape of its own, so the two forms cannot disagree.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. The one encoder (value form).
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): the tautological value-form-equals-writer-form
//!   test (`encode` delegates to `encode_into`) is replaced by a cross-style test tied to the
//!   serde_json oracle.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Returns `value` as one quoted JavaScript string literal in `style`.
///
/// For a string free of the HTML script-data hazards and of U+2028/U+2029, `Double` output equals
/// `serde_json::to_string`; every output is one line and evaluates in JavaScript to exactly `value`.
///
/// ```
/// let literal = typewright::domain::js_literal::encode::encode(
///   "a</script>b",
///   typewright::domain::js_literal::quote_style::QuoteStyle::Double,
/// );
/// std::assert_eq!(literal, "\"a\\u003c/script>b\"");
/// ```
pub fn encode(
  value: &str,
  style: crate::domain::js_literal::quote_style::QuoteStyle,
) -> std::string::String {
  // Two quotes plus the text; escapes grow it further, but never shrink it.
  let mut out = std::string::String::with_capacity(value.len() + 2);
  crate::domain::js_literal::encode_into::encode_into(&mut out, value, style);
  out
}

#[cfg(test)]
mod tests {
  /// The inside of a double-quoted literal: `printed` without its two delimiters.
  fn double_inner(printed: &str) -> &str {
    match printed
      .strip_prefix('"')
      .and_then(|rest| rest.strip_suffix('"'))
    {
      std::option::Option::Some(inner) => inner,
      std::option::Option::None => std::panic!("not a double-quoted literal: {printed:?}"),
    }
  }

  #[test]
  fn the_styles_differ_only_in_their_delimiters() {
    // Test: on text carrying no quote character and no `$`, the Single and Template literals are the
    // Double literal with only its two delimiters swapped (hazards, controls, separators and `\`
    // included).
    // Justification: Double is pinned to serde_json (next test), an oracle independent of this
    // crate; this ties the other two styles to it, so a style-specific escape cannot drift on the
    // text every style shares.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    let samples = [
      "",
      "plain",
      "<!--<script></SCRIPT></span>",
      "\n\r\t\u{8}\u{c}\u{0}\u{1f}",
      "\u{2028}\u{2029}\\{}",
    ];
    for sample in samples {
      let printed = super::encode(sample, double);
      let inner = double_inner(&printed);
      for style in [
        crate::domain::js_literal::quote_style::QuoteStyle::Single,
        crate::domain::js_literal::quote_style::QuoteStyle::Template,
      ] {
        let quote = crate::domain::js_literal::quote_style::QuoteStyle::quote_char(style);
        std::assert_eq!(
          super::encode(sample, style),
          std::format!("{quote}{inner}{quote}")
        );
      }
    }
  }

  #[test]
  fn hazard_free_double_matches_serde_json() {
    // Test: a hazard-free string prints exactly as serde_json prints it.
    // Justification: D5's byte-identity promise to every seam that quoted with serde_json before.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    for sample in [
      "",
      "a",
      "tab\there",
      "quote\"",
      "back\\slash",
      "\u{1}\u{1f}",
      "</span>",
      "\u{e9}",
    ] {
      let expected = serde_json::Value::String(std::string::String::from(sample)).to_string();
      std::assert_eq!(super::encode(sample, double), expected);
    }
  }

  #[test]
  fn the_empty_string_is_two_quotes() {
    // Test: an empty value prints as an empty literal in each style.
    // Justification: the boundary case of the loop; an empty literal must still be a literal.
    let style = crate::domain::js_literal::quote_style::QuoteStyle::Single;
    std::assert_eq!(super::encode("", style), "''");
    let template = crate::domain::js_literal::quote_style::QuoteStyle::Template;
    std::assert_eq!(super::encode("", template), "``");
  }
}
