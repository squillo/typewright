//! `IndexKey`: the key of a computed member access, `object['data-id']`, `items[0]` or, from the typed layer, `items[i]`.
//!
//! the owner's ruling (2026-11-17, "Typed index + Trusted Types"): the untyped model takes LITERAL keys only. A key
//! computed at run time belongs to the typed layer, on arrays and records, where its type is known. So the third
//! kind, a key that is an expression (`IndexKey::computed`), is crate-private: only the typed layer builds one, and
//! only on a receiver whose type says what the read gives (`TsArray::index`, which reads `T | undefined`). The key
//! kind is private, so no caller outside the crate can name it. A computed key holds an expression, which is not
//! `Eq`, so a key is `PartialEq` only.
//!
//! A key is a non-negative integer (`IndexKey::position`) or a string (`IndexKey::string`). A string that is an
//! IdentifierName is REFUSED (`IdentError::KeyIsAName`): `a['b']` is `a.b`, which `MemberName` spells, so a
//! property has one spelling. The same refusal closes a bypass: every HTML sink name (`innerHTML`), and
//! `__proto__`, are IdentifierNames, so an index never reaches a name a member access would refuse or that only
//! the typed sink node may write. The string may hold any other text; the one encoder prints it.
//!
//! Language-neutral (the owner's F3): a Python printer spells the same key `object['data-id']`.
//!
//! Revision History
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): NEW. `IndexKey::string`, `IndexKey::position`, `value`.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index, on the owner's ruling "Typed index + Trusted Types"): the crate-private `IndexKey::computed` and `IndexKeyValue::Computed`, appended last; `Eq` and `Hash` dropped (an expression has neither; nothing relied on them); one test.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `IndexKey`, its private `Key` and `IndexKeyValue` gain the vocabulary parameter `V` (default `Page`); a run-time key is an `Expr<V>`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `value` is at every vocabulary, for the generic printer and audit; the builders stay Page's.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The key of `object[key]`: a checked literal, or a run-time key the typed layer built.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexKey<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The key, as built.
  key: Key<V>,
}

/// The kinds of key, private so a string key is only ever built through the check, and a run-time key only by
/// the typed layer.
#[derive(Debug, Clone, PartialEq)]
enum Key<V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page>
{
  /// A string that is not an IdentifierName.
  String(std::string::String),
  /// A non-negative integer.
  Position(u32),
  /// An expression evaluated at run time; built only by `IndexKey::computed`.
  Computed(std::boxed::Box<crate::domain::ts_module::expr::Expr<V>>),
}

/// A key as the printer and the digest read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IndexKeyValue<
  'a,
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// A string key, printed as a string literal.
  String(&'a str),
  /// An integer key, printed in decimal.
  Position(u32),
  /// A run-time key, printed as its expression. Appended last (TW-11, typed index).
  Computed(&'a crate::domain::ts_module::expr::Expr<V>),
}

impl IndexKey {
  /// The string key `key`, or `IdentError::KeyIsAName` when a `.` could spell it.
  ///
  /// ```
  /// let key = typewright::domain::ts_module::index_key::IndexKey::string("data-id")?;
  /// std::assert_eq!(
  ///   key.value(),
  ///   typewright::domain::ts_module::index_key::IndexKeyValue::String("data-id")
  /// );
  /// std::assert!(typewright::domain::ts_module::index_key::IndexKey::string("innerHTML").is_err());
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn string(key: &str) -> std::result::Result<IndexKey, crate::error::ident_error::IdentError> {
    if crate::domain::ts_module::member_name::MemberName::shaped(key).is_ok() {
      return std::result::Result::Err(crate::error::ident_error::IdentError::KeyIsAName {
        key: std::string::String::from(key),
      });
    }
    std::result::Result::Ok(IndexKey {
      key: Key::String(std::string::String::from(key)),
    })
  }

  /// The integer key `position`.
  pub const fn position(position: u32) -> IndexKey {
    IndexKey {
      key: Key::Position(position),
    }
  }

  /// The run-time key `key`. Crate-private: the typed layer builds one only on a receiver whose type says what the
  /// read gives, so the untyped model keeps its literal keys.
  pub(crate) fn computed(key: crate::domain::ts_module::expr::Expr) -> IndexKey {
    IndexKey {
      key: Key::Computed(std::boxed::Box::new(key)),
    }
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> IndexKey<V> {
  /// The key.
  pub fn value(&self) -> IndexKeyValue<'_, V> {
    match &self.key {
      Key::String(text) => IndexKeyValue::String(text),
      Key::Position(position) => IndexKeyValue::Position(*position),
      Key::Computed(key) => IndexKeyValue::Computed(key),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_key_a_dot_could_spell_is_refused_and_any_other_text_is_kept() {
    // Test: `b`, a reserved word, `__proto__` and every HTML sink name are refused with the key; a hyphenated
    // key, a key with a space, the empty key, a non-ASCII key and a digit-led key are kept as given.
    // Justification: the refusal is the whole safety argument of a computed key. A sink name through an index
    // would write HTML around the typed sink node, and `__proto__` would set a prototype.
    let refused = |key: &str| super::IndexKey::string(key);
    for key in [
      "b",
      "default",
      "__proto__",
      "innerHTML",
      "outerHTML",
      "insertAdjacentHTML",
      "write",
    ] {
      std::assert_eq!(
        refused(key),
        std::result::Result::Err(crate::error::ident_error::IdentError::KeyIsAName {
          key: std::string::String::from(key)
        }),
        "{key:?}"
      );
    }
    for key in ["data-id", "a b", "", "caf\u{e9}", "0", "1a"] {
      std::assert_eq!(
        refused(key).map(|kept| kept.value() == super::IndexKeyValue::String(key)),
        std::result::Result::Ok(true),
        "{key:?}"
      );
    }
  }

  #[test]
  fn a_position_is_kept_as_given() {
    // Test: 0 and the largest `u32` read back unchanged.
    // Justification: the printer writes the number it reads here, so a changed value is a different property.
    std::assert_eq!(
      super::IndexKey::position(0).value(),
      super::IndexKeyValue::Position(0)
    );
    std::assert_eq!(
      super::IndexKey::position(u32::MAX).value(),
      super::IndexKeyValue::Position(u32::MAX)
    );
  }

  #[test]
  fn a_computed_key_reads_back_as_its_expression() {
    // Test: `computed(i)` reads back as `Computed` holding the expression `i`, and is not equal to a literal key.
    // Justification: the printer writes the expression it reads here; a computed key read back as anything else
    // would print a different property than the typed layer built.
    let read = crate::domain::ts_module::expr::Expr::ident(
      crate::domain::js_literal::js_ident::JsIdent::new("i").expect("`i` is a name"),
    );
    let key = super::IndexKey::computed(read.clone());
    std::assert_eq!(key.value(), super::IndexKeyValue::Computed(&read));
    std::assert_ne!(key, super::IndexKey::position(0));
  }
}
