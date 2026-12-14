//! `HookEntry`: one entry of a `HookContract`: its name and its function marker, `Fn0` to `Fn3`. An entry belongs
//! to its contract by `Contract`, so `HookWrites::set` of another contract's entry does not compile.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): sealed by `__private::hook_entry_seal::HookEntrySeal`; `hook_entry!` is its only implementation, and checks the name at `cargo check`.

/// One entry of the contract `Contract`.
///
/// The trait is sealed: `hook_entry!` is its only implementation. The macro checks the name in a `const` item of
/// the consumer's crate, so a refused name fails `cargo check` at the macro's line; an `impl` written by hand does
/// not compile.
pub trait HookEntry: crate::__private::hook_entry_seal::HookEntrySeal + 'static {
  /// The contract the entry belongs to.
  type Contract: crate::rust::hook_contract::HookContract;
  /// The entry's function marker, `Fn0` to `Fn3`.
  type Signature: crate::rust::export_signature::ExportSignature;
  /// The property written: a plain identifier other than `__proto__`, `constructor` or `prototype`.
  const NAME: &'static str;
}
