//! `ModuleContractSeal`: the seal of `rust::module_contract::ModuleContract`.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Implemented by `module_contract!` only, so that every `ModuleContract` lists its exports once each, under distinct
/// names, and marks each one as listed.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a module contract declared with `typewright::module_contract!`",
  label = "`ModuleContract` is sealed",
  note = "`typewright::module_contract!` is the only implementation of `ModuleContract`: it lists the exports, checks their names are distinct when the crate is checked, and marks each as one `Namespace::export` may read"
)]
pub trait ModuleContractSeal {}
