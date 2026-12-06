//! The revision line of a generated file exposing a union of a primitive and a named DOM type.
//!
//! Revision History
//! - 2026-11-29T03:03:42Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Record the union only when the file names its marker.
pub(crate) fn named_union_line(text: &str) -> &'static str {
  if text.contains("crate::rust::value_or_boolean::ValueOrBoolean<")
    || text.contains("crate::rust::number_or_css_numeric_value::NumberOrCssNumericValue")
  {
    "//! - 2026-11-29T03:00:49Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling \"Structural name (Recommended)\"): its unions of a primitive and a named DOM type, generated.\n"
  } else {
    ""
  }
}
