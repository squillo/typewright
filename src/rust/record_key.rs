//! `RecordKey<'s, T>`: one key of a keyed record, typed by the record's closed key set.
//!
//! A key is made only by the record it indexes (`KeyedRecord::key`, `KeyedRecord::choose`), so it is always one of
//! that record's keys, and it carries the record with it: a key of one record can never index another. Its printed
//! form is a string literal or a choice between two (`flag ? 'a' : 'b'`), which TypeScript types as the literal
//! union of the record's keys, so `record[key]` is a `T` and `record[key] = value` type-checks with no guard (the owner's
//! rulings "Typed key, no guard" and "Read and write").
//!
//! Revision History
//! - 2026-11-19T03:11:47Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three", "Typed key, no guard", "Object type" and "Read and write"): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A key of a keyed record of `T`, bound to that record.
pub struct RecordKey<'s, T: crate::rust::ty::Ty> {
  object: crate::domain::ts_module::expr::Expr,
  key: crate::domain::ts_module::expr::Expr,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(T) -> T>,
}

impl<'s, T: crate::rust::ty::Ty> RecordKey<'s, T> {
  /// The key `key` of the record `object`, reading `refs`; only `KeyedRecord` calls this.
  pub(crate) fn chosen(
    object: crate::domain::ts_module::expr::Expr,
    key: crate::domain::ts_module::expr::Expr,
    refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) -> RecordKey<'s, T> {
    RecordKey {
      object,
      key,
      refs,
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }

  /// `record[key]`: the value at this key, a `T`. Every key of the set holds a value, so no guard is needed.
  pub fn get(&self) -> crate::rust::ex::Ex<'s, T> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::Reference(self.target()),
      self.refs.clone(),
    )
  }

  /// The place `record[key]`, for a read or a write.
  pub(crate) fn target(&self) -> crate::domain::ts_module::reference::Reference {
    crate::domain::ts_module::reference::Reference::index(
      self.object.clone(),
      crate::domain::ts_module::index_key::IndexKey::computed(self.key.clone()),
    )
  }

  /// The names the key reads: the record's, and the choice's test's.
  pub(crate) fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    &self.refs
  }
}
