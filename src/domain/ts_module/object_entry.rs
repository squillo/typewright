//! `ObjectEntry`: one `key: value` entry of an object literal (`expr::Expr::Object`).
//!
//! The key is TEXT, not a `MemberName`: an object literal admits any string as a non-computed key
//! (`{ 'Content-Type': value }`), and the printer decides the spelling from the text alone — bare
//! when the text is a valid member name, a string literal through the one encoder otherwise — so
//! one key text has one printed form (injective, SQUILLO_BOOK ch15 §151). The one key refused is
//! exactly `__proto__`, whose non-computed entry sets the prototype instead of creating a property;
//! that rule's one home is `js_literal::property_key::check_property_key`, which `expr::Expr::object`
//! calls for every entry with its position. Only `Expr::object` builds an entry, so a built entry
//! is a checked one.
//!
//! Language-neutral (Scott's F3): a Python printer (W5-HERMES) prints the same entry as a dict item.
//!
//! Revision History
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): NEW leaf, the entry of M1A's
//!   object-literal node (the request init and the JSON body the second generated seam sends).
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): `ObjectEntry` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(PRD-875-EXT TW-10 E8 stage 2, on Scott's ruling "Generic now, Page in core"): `key` and `value` are at every vocabulary, for the generic printer and audit; `checked` stays Page's.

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
  /// Builds a checked entry. Crate-private: `expr::Expr::object` is the one caller, and it runs the
  /// `__proto__` check with the entry's position before calling this.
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
