//! `ModuleExport`: one export of a consumer-declared module contract: its name, its contract and its function
//! marker. typewright declares no export of its own: every name lives in the consumer's code.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(PRD-875-EXT 16-module-contract, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

/// One export of the contract `Contract`.
pub trait ModuleExport: 'static {
  /// The contract the export belongs to.
  type Contract: crate::rust::module_contract::ModuleContract;
  /// The function marker of the export, `Fn0` to `Fn3`.
  type Signature: crate::rust::export_signature::ExportSignature;
  /// The exported name, `default` for the default export.
  const NAME: &'static str;
}
