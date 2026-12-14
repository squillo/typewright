//! `HookEntrySeal`: the seal of `rust::hook_entry::HookEntry`.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

/// Implemented by `hook_entry!` only, so that every `HookEntry` had its name checked at `cargo check`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a hook entry declared with `typewright::hook_entry!`",
  label = "`HookEntry` is sealed",
  note = "`typewright::hook_entry!` is the only implementation of `HookEntry`: it checks the name when the crate is checked"
)]
pub trait HookEntrySeal {}
