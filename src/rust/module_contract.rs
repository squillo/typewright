//! `ModuleContract`: a consumer-declared contract for the namespace of a dynamically imported module: the list of its
//! exports (`ExportSpec::of` each `ModuleExport`), every one a function. `Ex<Unknown>::narrow` checks it at run time.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(PRD-875-EXT 16-module-contract, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

/// The exports of a module's namespace.
pub trait ModuleContract: 'static {
  /// Every export, each made by `ExportSpec::of`.
  fn exports() -> std::vec::Vec<crate::rust::export_spec::ExportSpec>;
}
