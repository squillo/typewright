//! The body of an array literal of strings: every item through the one encoder, in slice order.
//!
//! Prints the items only, `"a", "b"`, without the brackets, because the callers it replaces fill
//! the inside of an array that a template or the `TsModule` printer already opened (the browser
//! extension's content-arm act list is the first, typewright-v1 W0-EXT). Order is the slice's order and
//! nothing else, so the output is deterministic in every cargo root (plan D11).
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `string_list`.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Prints `values` as the comma-separated body of an array literal, each value a string literal in
/// `style`.
///
/// ```
/// let body = typewright::domain::js_literal::string_list::string_list(
///   &["first", "it's"],
///   typewright::domain::js_literal::quote_style::QuoteStyle::Double,
/// );
/// std::assert_eq!(body, "\"first\", \"it's\"");
/// ```
pub fn string_list(
  values: &[&str],
  style: crate::domain::js_literal::quote_style::QuoteStyle,
) -> std::string::String {
  let mut out = std::string::String::new();
  for (index, value) in values.iter().enumerate() {
    if index > 0 {
      out.push_str(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    crate::domain::js_literal::encode_into::encode_into(&mut out, value, style);
  }
  out
}

#[cfg(test)]
mod tests {
  // The expected values are COMPOSED from the encoder and the one separator rather than spelled as
  // script text, so this module carries no hand-written list of literals (the doctest above shows
  // the bytes); the separator's own bytes are pinned in `list_separator`.

  #[test]
  fn items_print_in_slice_order_with_the_one_separator() {
    // Test: two items, the separator once, slice order kept; one item, no separator.
    // Justification: zero byte movement for the hand array bodies this replaces.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    let expected = std::format!(
      "{}{}{}",
      crate::domain::js_literal::encode::encode("b", double),
      crate::domain::js_literal::list_separator::LIST_SEPARATOR,
      crate::domain::js_literal::encode::encode("a", double),
    );
    std::assert_eq!(super::string_list(&["b", "a"], double), expected);
    let only = crate::domain::js_literal::encode::encode("only", double);
    std::assert_eq!(super::string_list(&["only"], double), only);
  }

  #[test]
  fn an_empty_slice_prints_nothing() {
    // Test: no items, no text.
    // Justification: `[]` must stay `[]` when a computed list is empty.
    let single = crate::domain::js_literal::quote_style::QuoteStyle::Single;
    std::assert_eq!(super::string_list(&[], single), "");
  }

  #[test]
  fn every_item_goes_through_the_encoder() {
    // Test: a quote and a hazard inside an item come out exactly as the encoder writes them.
    // Justification: a slice printer that formatted an item itself would be a fourteenth escaper.
    let single = crate::domain::js_literal::quote_style::QuoteStyle::Single;
    let expected = std::format!(
      "{}{}{}",
      crate::domain::js_literal::encode::encode("it's", single),
      crate::domain::js_literal::list_separator::LIST_SEPARATOR,
      crate::domain::js_literal::encode::encode("</script>", single),
    );
    let printed = super::string_list(&["it's", "</script>"], single);
    std::assert_eq!(printed, expected);
    std::assert!(
      !printed.contains("</script"),
      "the hazard must not survive raw"
    );
  }
}
