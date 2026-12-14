//! `RecordKeysSeal`: the seal of `rust::record_keys::RecordKeys`.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Implemented by `record_keys!` only, so that every `RecordKeys` had its key names checked at `cargo check`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a key set declared with `typewright::record_keys!`",
  label = "`RecordKeys` is sealed",
  note = "`typewright::record_keys!` is the only implementation of `RecordKeys`: it checks that each key's name is a member name other than `__proto__`, and that no two are the same, when the crate is checked"
)]
pub trait RecordKeysSeal {}
