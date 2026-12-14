//! `__private`: what typewright's own macros name in a consumer's crate, and nothing a program should name itself.
//!
//! `script_url!`, `hook_contract!` and `hook_entry!` expand in the consumer's crate, so the seals they implement and
//! the `const fn` checks their `const _` items run must be public. They are here, hidden from the documentation, and
//! not part of the API: an impl of a seal written by hand skips the macro's check at `cargo check`, and is still
//! refused when the program is built (`Block::load_script`, `Block::export_hooks` and `HookWrites::set` assert the
//! same checks after monomorphization).
//!
//! `state_record!` implements `StateDeclSeal` here for the same reason. A `StateDecl` whose seal is written by hand
//! is the only one that can give a literal or a field handle its shape does not have; `Block::state` and
//! `StateField::of` still refuse it when the script is built (`StateMismatch`), before anything is printed.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. The three seals and the three checks the sealed macros name.
//! - 2026-12-14T14:00:32Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): `state_decl_seal`, appended last: the seal of `StateDecl`, implemented by `state_record!` only; the module documentation says that a seal written by hand reaches the generation-time check.

// `ScriptUrlSeal`: the seal of `ScriptUrl`, implemented by `script_url!` only.
pub mod script_url_seal;
// `HookContractSeal`: the seal of `HookContract`, implemented by `hook_contract!` only.
pub mod hook_contract_seal;
// `HookEntrySeal`: the seal of `HookEntry`, implemented by `hook_entry!` only.
pub mod hook_entry_seal;
// `valid_script_url`: `script_url!`'s check of a source's URL.
pub mod valid_script_url;
// `valid_script_pin`: `script_url!`'s check of a source's optional digest.
pub mod valid_script_pin;
// `valid_hook_name`: `hook_contract!`'s and `hook_entry!`'s check of a name.
pub mod valid_hook_name;
// `StateDeclSeal`: the seal of `StateDecl`, implemented by `state_record!` only.
pub mod state_decl_seal;
