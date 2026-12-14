//! `ScriptUrlSeal`: the seal of `rust::script_url::ScriptUrl`.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

/// Implemented by `script_url!` only, so that every `ScriptUrl` had its URL and digest checked at `cargo check`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a script source declared with `typewright::script_url!`",
  label = "`ScriptUrl` is sealed",
  note = "`typewright::script_url!` is the only implementation of `ScriptUrl`: it checks the URL and the digest when the crate is checked"
)]
pub trait ScriptUrlSeal {}
