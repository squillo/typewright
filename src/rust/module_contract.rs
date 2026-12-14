//! `ModuleContract`: a consumer-declared contract for the namespace of a dynamically imported module, or for an object
//! the page sets as a global: the list of its exports (`ExportSpec::of` each `ModuleExport`), every one a function.
//! `Ex<Unknown>::narrow` checks it at run time.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T22:10:17Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): the summary names an object the page sets as a global as well as a module namespace, now that the untyped escape is retired; docs only.

/// The exports of a module's namespace.
pub trait ModuleContract: 'static {
  /// Every export, each made by `ExportSpec::of`.
  fn exports() -> std::vec::Vec<crate::rust::export_spec::ExportSpec>;
}
