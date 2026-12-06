//! `HookEntry`: one entry of a `HookContract`: its name and its function marker, `Fn0` to `Fn3`. An entry belongs
//! to its contract by `Contract`, so `HookWrites::set` of another contract's entry does not compile.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One entry of the contract `Contract`.
pub trait HookEntry: 'static {
  /// The contract the entry belongs to.
  type Contract: crate::rust::hook_contract::HookContract;
  /// The entry's function marker, `Fn0` to `Fn3`.
  type Signature: crate::rust::export_signature::ExportSignature;
  /// The property written: a plain identifier other than `__proto__`, `constructor` or `prototype`.
  const NAME: &'static str;
}
