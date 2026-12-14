//! `RecordKeys`: the closed key set of a keyed record, a consumer's enum declared with `record_keys!`, one variant per
//! key. `Block::keyed_record::<K, T>` takes the record's values from a closure over `K`, so a `match` that leaves a key
//! out does not compile (E0004), and a key cannot be written twice; `KeyedRecord::key` and `choose` take a `K`.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// A keyed record's keys: each key with its printed name.
///
/// The trait is sealed: `record_keys!` is its only implementation. The macro checks every name in a `const` item of
/// the consumer's crate, so a name that is not a member name, is `__proto__`, or is another key's name fails
/// `cargo check` at the macro's line; an `impl` written by hand does not compile. Every key the record prints, in its
/// declaration and at each read or write, is a name of `KEYS`, read at the key's `position`, so no key outside the
/// record's own set is ever printed, even through a seal bypassed through `__private`.
pub trait RecordKeys:
  crate::__private::record_keys_seal::RecordKeysSeal + std::marker::Copy + 'static
{
  /// Every key's printed name, with the key, in the order the record declares them: the record's key set.
  const KEYS: &'static [(&'static str, Self)];

  /// The key's position in `KEYS`.
  fn position(self) -> usize;
}
