//! `HookEntry`: one entry of a `HookContract`: its name and its function marker, `Fn0` to `Fn3`. An entry belongs
//! to its contract by `Contract`, so `HookWrites::set` of another contract's entry does not compile.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(PRD-875-EXT 18-hook-contract, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

/// One entry of the contract `Contract`.
pub trait HookEntry: 'static {
  /// The contract the entry belongs to.
  type Contract: crate::rust::hook_contract::HookContract;
  /// The entry's function marker, `Fn0` to `Fn3`.
  type Signature: crate::rust::export_signature::ExportSignature;
  /// The property written: a plain identifier other than `__proto__`, `constructor` or `prototype`.
  const NAME: &'static str;
}
