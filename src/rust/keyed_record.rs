//! `KeyedRecord<'s, T>`: an object with a closed key set, every value a `T`, written and read by a typed key.
//!
//! the owner's write contract ("All three") gives a record whose keys are known in advance a write by a run-time key,
//! and his rulings on the keyed record say how. "Typed key, no guard": the record hands out keys from its own set
//! only (`key`, `choose`), so `record[key] = value;` needs no run-time check; a name not in the set is refused when
//! the key is made (`BuildError::UnknownKey`), and a key from outside goes to a map (`TsMap`). "Object type": the
//! record's `const` is annotated with the object type of its keys, `{ a: number; b: number }`. "Read and write":
//! `record[key]` is typed `T` exactly, with no guard, because every key in the set holds a value from construction
//! and nothing removes one.
//!
//! A keyed record is declared with `Block::keyed_record`; a write is `Block::set_key`; a read is `RecordKey::get`.
//! The key set is kept here, so a key is checked against the record it indexes and against no other.
//!
//! Revision History
//! - 2026-11-19T03:11:47Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three", "Typed key, no guard", "Object type" and "Read and write"): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-28T22:22:43Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): retain the checked name when indexing a declared record.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A declared object of `T` values with a closed key set.
pub struct KeyedRecord<'s, T: crate::rust::ty::Ty> {
  name: crate::domain::js_literal::name::Name,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  keys: std::vec::Vec<std::string::String>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(T) -> T>,
}

impl<'s, T: crate::rust::ty::Ty> KeyedRecord<'s, T> {
  /// The record declared as `id`, printed as `name`, holding `keys`; only `Block::keyed_record` calls this.
  pub(crate) fn declared(
    name: crate::domain::js_literal::name::Name,
    id: crate::rust::decl_id::DeclId,
    keys: std::vec::Vec<std::string::String>,
  ) -> KeyedRecord<'s, T> {
    KeyedRecord {
      refs: std::vec![crate::rust::decl_ref::DeclRef::new(id, name.clone())],
      name,
      keys,
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }

  /// The key `key`, printed `'key'`; refused when the record was not declared with it.
  pub fn key(
    &self,
    key: &str,
  ) -> std::result::Result<
    crate::rust::record_key::RecordKey<'s, T>,
    crate::error::build_error::BuildError,
  > {
    std::result::Result::Ok(crate::rust::record_key::RecordKey::chosen(
      self.object(),
      self.literal(key)?,
      self.refs.clone(),
    ))
  }

  /// `test ? 'first' : 'second'`: one of two keys, chosen at run time; refused when either is not one of the
  /// record's keys.
  pub fn choose(
    &self,
    test: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    first: &str,
    second: &str,
  ) -> std::result::Result<
    crate::rust::record_key::RecordKey<'s, T>,
    crate::error::build_error::BuildError,
  > {
    let key = crate::domain::ts_module::expr::Expr::conditional(
      test.expr().clone(),
      self.literal(first)?,
      self.literal(second)?,
    );
    std::result::Result::Ok(crate::rust::record_key::RecordKey::chosen(
      self.object(),
      key,
      [self.refs.as_slice(), test.refs()].concat(),
    ))
  }

  /// A read of the record's name.
  fn object(&self) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::ident(self.name.clone())
  }

  /// The string literal `key`, when the record holds it.
  fn literal(
    &self,
    key: &str,
  ) -> std::result::Result<
    crate::domain::ts_module::expr::Expr,
    crate::error::build_error::BuildError,
  > {
    if self.keys.iter().any(|held| held == key) {
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::string(key))
    } else {
      std::result::Result::Err(crate::error::build_error::BuildError::UnknownKey {
        key: std::string::String::from(key),
      })
    }
  }
}
