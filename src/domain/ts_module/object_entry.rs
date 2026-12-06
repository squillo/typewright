//! `ObjectEntry`: one `key: value` entry of an object literal (`expr::Expr::Object`).
//!
//! The key is TEXT, not a `MemberName`: an object literal admits any string as a non-computed key
//! (`{ 'Content-Type': value }`), and the printer decides the spelling from the text alone — bare
//! when the text is a valid member name, a string literal through the one encoder otherwise — so
//! one key text has one printed form (injective, the design book ch15 §151). The one key refused is
//! exactly `__proto__`, whose non-computed entry sets the prototype instead of creating a property;
//! that rule's one home is `js_literal::property_key::check_property_key`, which `ObjectProperty::named`
//! calls with the entry position.
//!
//! Language-neutral (the owner's F3): a Python printer (W5-HERMES) prints the same entry as a dict item.
//!
//! Revision History
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): NEW leaf, the entry of M1A's
//!   object-literal node (the request init and the JSON body the second generated seam sends).
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `ObjectEntry` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `key` and `value` are at every vocabulary, for the generic printer and audit; `checked` stays Page's.
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): identify the checked static property builder.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One checked `key: value` entry of an object literal.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectEntry<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The key text, already checked (never `__proto__`).
  key: std::string::String,
  /// The value.
  value: crate::domain::ts_module::expr::Expr<V>,
}

impl ObjectEntry {
  /// Builds a checked entry. The caller supplies a known-safe key or checks it with `check_property_key`.
  pub(crate) fn checked(key: &str, value: crate::domain::ts_module::expr::Expr) -> ObjectEntry {
    ObjectEntry {
      key: std::string::String::from(key),
      value,
    }
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> ObjectEntry<V> {
  /// The key text.
  pub fn key(&self) -> &str {
    &self.key
  }

  /// The value.
  pub fn value(&self) -> &crate::domain::ts_module::expr::Expr<V> {
    &self.value
  }
}
