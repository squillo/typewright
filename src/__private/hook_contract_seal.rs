//! `HookContractSeal`: the seal of `rust::hook_contract::HookContract`.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

/// Implemented by `hook_contract!` only, so that every `HookContract` had its global checked at `cargo check`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a hook contract declared with `typewright::hook_contract!`",
  label = "`HookContract` is sealed",
  note = "`typewright::hook_contract!` is the only implementation of `HookContract`: it checks the global when the crate is checked"
)]
pub trait HookContractSeal {}
