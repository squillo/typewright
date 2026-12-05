//! `HookContract`: a consumer-declared, opt-in, write-only contract: the global a harness may set to an object, into
//! which the script writes its typed functions (`Block::export_hooks`). typewright names no hook of its own.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(PRD-875-EXT 18-hook-contract, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

/// The global a harness's hook object is read from.
pub trait HookContract: 'static {
  /// The global's name: a plain identifier other than `__proto__`, `constructor` or `prototype`.
  const GLOBAL: &'static str;
}
