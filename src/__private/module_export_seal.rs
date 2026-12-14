//! `ModuleExportSeal`: the seal of `rust::module_export::ModuleExport`.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Implemented by `module_export!` only, so that every `ModuleExport` had its name checked at `cargo check`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a module export declared with `typewright::module_export!`",
  label = "`ModuleExport` is sealed",
  note = "`typewright::module_export!` is the only implementation of `ModuleExport`: it checks the name when the crate is checked"
)]
pub trait ModuleExportSeal {}
