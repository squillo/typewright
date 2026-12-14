//! `HookContract`: a consumer-declared, opt-in, write-only contract: the global a harness may set to an object, into
//! which the script writes its typed functions (`Block::export_hooks`). typewright names no hook of its own.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): sealed by `__private::hook_contract_seal::HookContractSeal`; `hook_contract!` is its only implementation, and checks the global at `cargo check`.

/// The global a harness's hook object is read from.
///
/// The trait is sealed: `hook_contract!` is its only implementation. The macro checks the global in a `const` item
/// of the consumer's crate, so a refused global fails `cargo check` at the macro's line; an `impl` written by hand
/// does not compile.
pub trait HookContract: crate::__private::hook_contract_seal::HookContractSeal + 'static {
  /// The global's name: a plain identifier other than `__proto__`, `constructor` or `prototype`.
  const GLOBAL: &'static str;
}
