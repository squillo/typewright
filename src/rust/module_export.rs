//! `ModuleExport`: one export of a consumer-declared module contract: its name, its contract and its function
//! marker. typewright declares no export of its own: every name lives in the consumer's code.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T15:02:45Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): sealed by `__private::module_export_seal::ModuleExportSeal`; `module_export!` is its only implementation, and checks the name at `cargo check`.

/// One export of the contract `Contract`.
///
/// The trait is sealed: `module_export!` is its only implementation. The macro checks the name in a `const` item of
/// the consumer's crate, so a name `narrow` could not type nor `export` read fails `cargo check` at the macro's line;
/// an `impl` written by hand does not compile.
pub trait ModuleExport: crate::__private::module_export_seal::ModuleExportSeal + 'static {
  /// The contract the export belongs to.
  type Contract: crate::rust::module_contract::ModuleContract;
  /// The function marker of the export, `Fn0` to `Fn3`.
  type Signature: crate::rust::export_signature::ExportSignature;
  /// The exported name, `default` for the default export: an IdentifierName, a reserved word allowed, that is not an
  /// HTML sink name.
  const NAME: &'static str;
}
