//! Rows of two-string arrays, `["left", "right"], ["l2", "r2"]`, in slice order.
//!
//! Prints the rows only, without the enclosing brackets, because the callers it replaces fill the
//! inside of an array a template or the `TsModule` printer already opened (the browser extension's
//! attribution tables are the first, typewright-v1 W0-EXT). Each row is a two-element array literal whose
//! elements go through the one encoder. Order is the slice's order (plan D11).
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `pair_rows`.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Prints `rows` as comma-separated two-element array literals; each element is a string literal in
/// `style`.
///
/// ```
/// let rows = typewright::domain::js_literal::pair_rows::pair_rows(
///   &[("en", "English"), ("fr", "French")],
///   typewright::domain::js_literal::quote_style::QuoteStyle::Double,
/// );
/// std::assert_eq!(rows, "[\"en\", \"English\"], [\"fr\", \"French\"]");
/// ```
pub fn pair_rows(
  rows: &[(&str, &str)],
  style: crate::domain::js_literal::quote_style::QuoteStyle,
) -> std::string::String {
  let mut out = std::string::String::new();
  for (index, (left, right)) in rows.iter().enumerate() {
    if index > 0 {
      out.push_str(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    out.push('[');
    crate::domain::js_literal::encode_into::encode_into(&mut out, left, style);
    out.push_str(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    crate::domain::js_literal::encode_into::encode_into(&mut out, right, style);
    out.push(']');
  }
  out
}

#[cfg(test)]
mod tests {
  // Expected values are COMPOSED from the encoder and the one separator rather than spelled as
  // script text (the doctest above shows the bytes).

  /// One `[left, right]` row as the encoder and the one separator write it.
  fn row(
    left: &str,
    right: &str,
    style: crate::domain::js_literal::quote_style::QuoteStyle,
  ) -> std::string::String {
    std::format!(
      "[{}{}{}]",
      crate::domain::js_literal::encode::encode(left, style),
      crate::domain::js_literal::list_separator::LIST_SEPARATOR,
      crate::domain::js_literal::encode::encode(right, style),
    )
  }

  #[test]
  fn rows_print_as_two_element_arrays_in_order() {
    // Test: two rows, each bracketed, the one separator inside and between them.
    // Justification: the byte shape of the hand attribution rows this replaces.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    let expected = std::format!(
      "{}{}{}",
      row("x", "1", double),
      crate::domain::js_literal::list_separator::LIST_SEPARATOR,
      row("y", "2", double),
    );
    std::assert_eq!(
      super::pair_rows(&[("x", "1"), ("y", "2")], double),
      expected
    );
  }

  #[test]
  fn an_empty_slice_prints_nothing() {
    // Test: no rows, no text.
    // Justification: a table whose computed rows are empty must print `[]` around nothing.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    std::assert_eq!(super::pair_rows(&[], double), "");
  }

  #[test]
  fn both_elements_go_through_the_encoder() {
    // Test: a hazard on either side comes out exactly as the encoder writes it, never raw.
    // Justification: neither element may reach the page as raw markup.
    let single = crate::domain::js_literal::quote_style::QuoteStyle::Single;
    let printed = super::pair_rows(&[("<!--", "</script")], single);
    std::assert_eq!(printed, row("<!--", "</script", single));
    std::assert!(!printed.contains("<!--") && !printed.contains("</script"));
  }
}
