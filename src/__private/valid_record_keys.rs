//! `valid_record_keys`: `record_keys!`'s check of each key's name.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Whether every name of `keys` may be a keyed record's key: the crate-private
/// `rust::valid_record_keys::valid_record_keys`, the rules `Block::keyed_record` applies when the record is declared.
pub const fn valid_record_keys<K>(keys: &[(&str, K)]) -> bool {
  crate::rust::valid_record_keys::valid_record_keys(keys)
}
