//! `distinct_names`: `module_contract!`'s check of its exports' names and `record_keys!`'s of its keys' names.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Whether no two names of `entries` are the same: the crate-private `rust::distinct_names::distinct_names`.
pub const fn distinct_names<K>(entries: &[(&str, K)]) -> bool {
  crate::rust::distinct_names::distinct_names(entries)
}
