//! Why the printer refused a value: the printer area's closed refusal set.
//!
//! Chartered with the refusals PRD-875 plan D5 names for the trailing-comment node (M1A's
//! `domain::ts_module::trailing_comment`): a comment may not end its own line, close a block comment
//! or carry an HTML script-data hazard, because any of those changes what the surrounding script
//! means. The object-key rule adds one: a `__proto__` key, which an object literal turns into a
//! prototype assignment instead of a property. Its one producer is
//! `domain::js_literal::property_key::check_property_key`, the one place `object_body` and M1A's
//! object-literal node call. M1A and M1B append their own printer refusals LAST-POSITION
//! (SQUILLO_BOOK ch15 §172).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(PRD-875 W0-A): NEW. Three comment refusals; no `Other`.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): LAST-POSITION `ProtoKey` (`object_body`).
//! - 2026-10-15T08:14:00Z @AI(PRD-875 W0-A review fix, round 2): `ProtoKey`'s one producer is
//!   `property_key::check_property_key` (the rule moved out of `object_body`); docs only.
//! - 2026-10-24T19:20:00Z @AI(PRD-875-EXT P1): LAST-POSITION `ForeignContentScript` (`TrustedHtml::constant`).
//! - 2026-10-25T01:10:00Z @AI(PRD-875-EXT P1): `ForeignContentScript { foreign, script }` became
//!   `ScriptInTrustedHtml { script }` (Scott's ruling D1: every `<script` start is refused, so there is no
//!   foreign offset). Never pushed, so no consumer exists. Its message test changed with it (Scott's per-edit
//!   permission).
//! - 2026-11-15T04:55:00Z @AI(PRD-875-EXT TW-11 S1, L13): `JsonNumberNotExact` and `JsonTooDeep`, appended last, both produced by `json_expr`.

/// Why the printer refused to print a value.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum PrintError {
  /// A comment carried a line terminator (LF, CR, U+2028, U+2029), which would end the comment and
  /// turn the rest of its text into code.
  #[error("comment text carries a line terminator at byte {index}: a trailing comment is one line")]
  CommentLineTerminator {
    /// The byte offset of the terminator in the comment text.
    index: usize,
  },
  /// A comment carried `*/`, which would close a block comment early.
  #[error("comment text carries `*/` at byte {index}, which would close the comment early")]
  CommentCloser {
    /// The byte offset of the `*` in the comment text.
    index: usize,
  },
  /// A comment carried an HTML script-data hazard, which an inline script's tokenizer would act on.
  #[error("comment text carries the script-data hazard `{hazard}` at byte {index}")]
  CommentScriptDataHazard {
    /// Which hazard.
    hazard: crate::domain::js_literal::script_data_hazard::ScriptDataHazard,
    /// The byte offset of its `<` in the comment text.
    index: usize,
  },
  /// An object-literal entry's key was exactly `__proto__`. Written as a non-computed key (a string
  /// literal or an identifier alike) it sets the new object's prototype instead of creating an own
  /// property, so the entry is silently lost, and a second such key is an early SyntaxError
  /// (ECMA-262 Object Initializer; Boa 0.21.1 refuses it in
  /// `parser/expression/primary/object_initializer/mod.rs`). Returned only by
  /// `domain::js_literal::property_key::check_property_key`, the one place M1A's object-literal
  /// node calls.
  #[error(
    "object entry {entry} has the key `__proto__`, which sets the prototype instead of creating a \
     property: rename the key"
  )]
  ProtoKey {
    /// The index of the refused entry in the slice.
    entry: usize,
  },
  /// A trusted HTML constant has a `<script` start. The check cannot see the receiver, and inside foreign
  /// content (an `svg` or `math` element, or a fragment parsed as the children of one) a script element runs
  /// and entities decode, so the encoder's escapes do not hold there (SQUILLO_BOOK ch15 §527:118). The check
  /// is a deliberate OVER-approximation (it refuses a script written for an HTML receiver too), so it may
  /// refuse markup that is in fact inert, and never accepts markup that is not. Returned only by
  /// `domain::ts_module::html_sink::TrustedHtml::constant`.
  #[error(
    "trusted HTML has a `<script` at byte {script}: the receiver is not known, and a script inside \
     foreign content (`<svg`, `<math`) is not covered by the encoder's escapes; build the markup \
     without it"
  )]
  ScriptInTrustedHtml {
    /// The byte offset of the first `<script` start.
    script: usize,
  },
  /// A JSON integer cannot be held by a JavaScript number without changing value (it is beyond what an
  /// `f64` represents exactly). Returned only by `domain::ts_module::json_expr::json_expr`. Appended last
  /// (TW-11 L13).
  #[error(
    "the JSON number {digits} cannot be a JavaScript number without changing value: pass it as a string, \
     or keep it within what an f64 holds exactly"
  )]
  JsonNumberNotExact {
    /// The integer, as JSON spelled it.
    digits: std::string::String,
  },
  /// A JSON value nests deeper than the converter walks. Returned only by
  /// `domain::ts_module::json_expr::json_expr`. Appended last (TW-11 L13).
  #[error("the JSON value nests deeper than {limit} levels, the bound the converter walks")]
  JsonTooDeep {
    /// The bound, `json_expr::JSON_DEPTH_LIMIT`.
    limit: usize,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_hazard_refusal_prints_the_hazard_text() {
    // Test: the hazard variant's message spells the hazard as it appears in markup.
    // Justification: a reviewer reading the refusal must see `</script`, not an enum name.
    let refusal = super::PrintError::CommentScriptDataHazard {
      hazard: crate::domain::js_literal::script_data_hazard::ScriptDataHazard::ScriptClose,
      index: 3,
    };
    let message = refusal.to_string();
    std::assert!(message.contains("`</script`"));
    std::assert!(message.contains("byte 3"));
    let closer = super::PrintError::CommentCloser { index: 7 };
    std::assert!(closer.to_string().contains("byte 7"));
    let terminator = super::PrintError::CommentLineTerminator { index: 0 };
    std::assert!(terminator.to_string().contains("byte 0"));
  }

  #[test]
  fn the_proto_key_refusal_names_the_entry_and_the_key() {
    // Test: the message carries the entry index and the refused key.
    // Justification: the caller must find which of its entries to rename.
    let refusal = super::PrintError::ProtoKey { entry: 2 };
    let message = refusal.to_string();
    std::assert!(message.contains("entry 2"));
    std::assert!(message.contains("`__proto__`"));
  }

  #[test]
  fn the_script_refusal_names_the_offset_and_the_two_foreign_tags() {
    // Test: the message carries the byte offset and spells the tags as they appear in markup.
    // Justification: a caller must find the script to move, and see WHY a script is refused although it is
    // not inside an svg in the markup (the foreign tags it may meet at the receiver).
    let refusal = super::PrintError::ScriptInTrustedHtml { script: 11 };
    let message = refusal.to_string();
    std::assert!(message.contains("byte 11"));
    std::assert!(message.contains("`<script`"));
    std::assert!(message.contains("`<svg`") && message.contains("`<math`"));
  }
}
