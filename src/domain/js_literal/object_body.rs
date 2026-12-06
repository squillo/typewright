//! The body of an object literal whose keys and values are strings, in slice order.
//!
//! Prints the entries only, `"key": "value", "k2": "v2"`, without the braces, because the callers
//! it replaces fill the inside of an object a template or the `TsModule` printer already opened (the
//! browser extension's per-act arm table and its role-selector table are the first, typewright-v1
//! W0-EXT). Every key is a STRING LITERAL written through the one encoder, so a key never depends on
//! being an identifier. Values take the caller's style; keys take
//! `QuoteStyle::for_property_key` of it, because a template literal is never a property name
//! (ECMA-262 Object Initializer): with `Template`, keys print double-quoted and values print as
//! template literals.
//!
//! The one key refused is exactly `__proto__`: as a non-computed key it sets the object's prototype
//! instead of creating a property (the entry would be silently lost), and a second one is an early
//! SyntaxError, so the printer returns `PrintError::ProtoKey` rather than print either. That rule's
//! one home is `property_key::check_property_key`, which this printer calls for every entry and
//! M1A's object-literal node calls too. Entries print in slice order; any other repeated key is
//! printed as given, because an ordered slice is the caller's declaration (plan D11) and a
//! duplicate is the caller's to refuse.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `object_body` and its key-value separator.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): keys print in `for_property_key` of the
//!   style (never a template literal); a `__proto__` key is refused, so the function returns
//!   `Result`.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the `__proto__` refusal is
//!   `property_key::check_property_key`'s (one home); the private `PROTO_KEY` constant is gone.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Written between an entry's key and its value: a colon and one space.
const KEY_VALUE_SEPARATOR: &str = ": ";

/// Prints `entries` as the comma-separated body of an object literal: each value a string literal
/// in `style`, each key a string literal in `style`'s property-key form; refuses a `__proto__` key.
///
/// ```
/// let body = typewright::domain::js_literal::object_body::object_body(
///   &[("open", "first"), ("close", "last")],
///   typewright::domain::js_literal::quote_style::QuoteStyle::Double,
/// );
/// std::assert_eq!(
///   body,
///   std::result::Result::Ok(std::string::String::from("\"open\": \"first\", \"close\": \"last\""))
/// );
/// ```
pub fn object_body(
  entries: &[(&str, &str)],
  style: crate::domain::js_literal::quote_style::QuoteStyle,
) -> std::result::Result<std::string::String, crate::error::print_error::PrintError> {
  let key_style = crate::domain::js_literal::quote_style::QuoteStyle::for_property_key(style);
  let mut out = std::string::String::new();
  for (index, (key, value)) in entries.iter().enumerate() {
    crate::domain::js_literal::property_key::check_property_key(key, index)?;
    if index > 0 {
      out.push_str(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    crate::domain::js_literal::encode_into::encode_into(&mut out, key, key_style);
    out.push_str(KEY_VALUE_SEPARATOR);
    crate::domain::js_literal::encode_into::encode_into(&mut out, value, style);
  }
  std::result::Result::Ok(out)
}

#[cfg(test)]
mod tests {
  // Expected values are COMPOSED from the encoder and the two separators rather than spelled as
  // script text (the doctest above shows the bytes); the separators' bytes are pinned below and in
  // `list_separator`. The key style is passed to the helper explicitly, so no expectation is
  // derived from `for_property_key`, the rule under test.

  /// One `key: value` entry as the encoder and the key-value separator write it.
  fn entry(
    key: &str,
    key_style: crate::domain::js_literal::quote_style::QuoteStyle,
    value: &str,
    value_style: crate::domain::js_literal::quote_style::QuoteStyle,
  ) -> std::string::String {
    std::format!(
      "{}{}{}",
      crate::domain::js_literal::encode::encode(key, key_style),
      super::KEY_VALUE_SEPARATOR,
      crate::domain::js_literal::encode::encode(value, value_style),
    )
  }

  #[test]
  fn entries_print_as_quoted_key_value_pairs_in_order() {
    // Test: two entries, keys and values quoted, the one separator between them, slice order kept.
    // Justification: the byte shape of the hand object bodies this replaces.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    let expected = std::format!(
      "{}{}{}",
      entry("b", double, "2", double),
      crate::domain::js_literal::list_separator::LIST_SEPARATOR,
      entry("a", double, "1", double),
    );
    std::assert_eq!(
      super::object_body(&[("b", "2"), ("a", "1")], double),
      std::result::Result::Ok(expected)
    );
    std::assert_eq!(super::KEY_VALUE_SEPARATOR.as_bytes(), b": ");
  }

  #[test]
  fn a_value_needing_escapes_matches_serde_json() {
    // Test: a selector carrying quotes prints its value exactly as serde_json would.
    // Justification: one hand printer this replaces quoted its values with serde_json; zero byte movement.
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    let selector = "input[type=\"checkbox\"]";
    let expected_value = serde_json::Value::String(std::string::String::from(selector)).to_string();
    let printed = super::object_body(&[("checkbox", selector)], double);
    std::assert!(
      printed
        .as_ref()
        .is_ok_and(|body| body.ends_with(&expected_value)),
      "{printed:?} must end with {expected_value}"
    );
    std::assert_eq!(
      printed,
      std::result::Result::Ok(entry("checkbox", double, selector, double))
    );
  }

  #[test]
  fn an_empty_slice_prints_nothing_and_keys_are_encoded() {
    // Test: no entries print nothing; a key with a quote is escaped by the encoder.
    // Justification: a key is caller data like a value, so it takes the same escaping.
    let single = crate::domain::js_literal::quote_style::QuoteStyle::Single;
    std::assert_eq!(
      super::object_body(&[], single),
      std::result::Result::Ok(std::string::String::new())
    );
    let printed = super::object_body(&[("o'k", "v")], single);
    std::assert_eq!(
      printed,
      std::result::Result::Ok(entry("o'k", single, "v", single))
    );
    std::assert!(printed.is_ok_and(|body| body.starts_with("'o\\'k'")));
  }

  #[test]
  fn template_values_take_double_quoted_keys() {
    // Test: in `Template`, the key is a double-quoted string literal and the value a template literal.
    // Justification: a template-literal key is a SyntaxError, so the style may never reach a key.
    let template = crate::domain::js_literal::quote_style::QuoteStyle::Template;
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    let printed = super::object_body(&[("k", "v")], template);
    std::assert_eq!(
      printed,
      std::result::Result::Ok(entry("k", double, "v", template))
    );
    std::assert!(printed.is_ok_and(|body| body.starts_with('"') && body.ends_with('`')));
  }

  #[test]
  fn a_proto_key_is_refused_and_near_misses_print() {
    // Test: an exact `__proto__` key is refused with its entry index, in every style; a case
    // variant and a longer key print.
    // Justification: the exact key loses its entry in every engine; refusing more would refuse valid keys.
    for style in crate::domain::js_literal::quote_style::QuoteStyle::all() {
      std::assert_eq!(
        super::object_body(&[("a", "1"), ("__proto__", "x")], style),
        std::result::Result::Err(crate::error::print_error::PrintError::ProtoKey { entry: 1 })
      );
    }
    let double = crate::domain::js_literal::quote_style::QuoteStyle::Double;
    std::assert!(super::object_body(&[("__PROTO__", "x"), ("__proto__x", "y")], double).is_ok());
  }
}
