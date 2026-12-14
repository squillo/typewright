//! `KeyedRecord<'s, K, T>`: an object with a closed key set `K`, every value a `T`, written and read by a typed key.
//!
//! the owner's write contract ("All three") gives a record whose keys are known in advance a write by a run-time key,
//! and his rulings on the keyed record say how. "Typed key, no guard": the record hands out keys from its own set
//! only (`key`, `choose`), so `record[key] = value;` needs no run-time check; a key from outside goes to a map
//! (`TsMap`). "Object type": the record's `const` is annotated with the object type of its keys,
//! `{ a: number; b: number }`. "Read and write": `record[key]` is typed `T` exactly, with no guard, because every key
//! in the set holds a value from construction and nothing removes one.
//!
//! The key set is a `record_keys!` enum, `K` (the owner's ruling "Exhaustive closure"): `key` and `choose` take a
//! `K`, so a key the record was not declared with does not compile, and the key printed is its name in `K::KEYS`,
//! read at its position, the very list the record was declared from. No key outside the record's own set can be
//! printed, even through a key set whose seal was bypassed through `__private`.
//!
//! A keyed record is declared with `Block::keyed_record`; a write is `Block::set_key`; a read is `RecordKey::get`.
//!
//! Revision History
//! - 2026-11-19T03:11:47Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three", "Typed key, no guard", "Object type" and "Read and write"): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-28T22:22:43Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): retain the checked name when indexing a declared record.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T15:04:34Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): the record is `KeyedRecord<'s, K, T>`, over a `record_keys!` key set `K`; `key` and `choose` take a `K` and return the `RecordKey` with no `Result`, printing the key's name from `K::KEYS` at its position. The run-time membership check `literal` made, and its `UnknownKey`, are gone: a key outside the set does not compile, and none can be printed. The key list held here is gone with them.

/// A declared object of `T` values whose keys are exactly the key set `K`.
pub struct KeyedRecord<'s, K: crate::rust::record_keys::RecordKeys, T: crate::rust::ty::Ty> {
  name: crate::domain::js_literal::name::Name,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  keys: std::marker::PhantomData<fn(K) -> K>,
  kind: std::marker::PhantomData<fn(T) -> T>,
}

impl<'s, K: crate::rust::record_keys::RecordKeys, T: crate::rust::ty::Ty> KeyedRecord<'s, K, T> {
  /// The record declared as `id`, printed as `name`, holding every key of `K`; only `Block::keyed_record` calls this.
  pub(crate) fn declared(
    name: crate::domain::js_literal::name::Name,
    id: crate::rust::decl_id::DeclId,
  ) -> KeyedRecord<'s, K, T> {
    KeyedRecord {
      refs: std::vec![crate::rust::decl_ref::DeclRef::new(id, name.clone())],
      name,
      brand: std::marker::PhantomData,
      keys: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }

  /// The key `key`, printed as its name in quotes (`'a'`).
  pub fn key(&self, key: K) -> crate::rust::record_key::RecordKey<'s, T> {
    crate::rust::record_key::RecordKey::chosen(self.object(), Self::literal(key), self.refs.clone())
  }

  /// `test ? 'first' : 'second'`: one of two of the record's keys, chosen at run time.
  pub fn choose(
    &self,
    test: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    first: K,
    second: K,
  ) -> crate::rust::record_key::RecordKey<'s, T> {
    let key = crate::domain::ts_module::expr::Expr::conditional(
      test.expr().clone(),
      Self::literal(first),
      Self::literal(second),
    );
    crate::rust::record_key::RecordKey::chosen(
      self.object(),
      key,
      [self.refs.as_slice(), test.refs()].concat(),
    )
  }

  /// A read of the record's name.
  fn object(&self) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::ident(self.name.clone())
  }

  /// The string literal of `key`: its name in `K::KEYS`, at its position, the list the record was declared from.
  fn literal(key: K) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::string(K::KEYS[key.position()].0)
  }
}
