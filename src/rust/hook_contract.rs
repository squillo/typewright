//! `HookContract`: a consumer-declared, opt-in, write-only contract: the global a harness may set to an object, into
//! which the script writes its typed functions (`Block::export_hooks`). typewright names no hook of its own.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The global a harness's hook object is read from.
pub trait HookContract: 'static {
  /// The global's name: a plain identifier other than `__proto__`, `constructor` or `prototype`.
  const GLOBAL: &'static str;
}
