//! `ModuleContract`: a consumer-declared contract for the namespace of a dynamically imported module, or for an object
//! the page sets as a global: the list of its exports (`ExportSpec::of` each `ModuleExport`), every one a function.
//! `Ex<Unknown>::narrow` checks it at run time.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T22:10:17Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): the summary names an object the page sets as a global as well as a module namespace, now that the untyped escape is retired; docs only.
//! - 2026-12-14T15:02:45Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): sealed by `__private::module_contract_seal::ModuleContractSeal`; `module_contract!` is its only implementation, marks each export it lists, and checks at `cargo check` that no two have one name.

/// The exports of a module's namespace.
///
/// The trait is sealed: `module_contract!` is its only implementation. The macro marks each export it lists as one
/// `Namespace::export` may read, and checks in a `const` item of the consumer's crate that no two have one name, so a
/// read of an unlisted export, a listing written twice, a listed export of another contract and two exports of one
/// name each fail `cargo check`; an `impl` written by hand does not compile.
pub trait ModuleContract:
  crate::__private::module_contract_seal::ModuleContractSeal + 'static
{
  /// Every export, each made by `ExportSpec::of`.
  fn exports() -> std::vec::Vec<crate::rust::export_spec::ExportSpec>;
}
