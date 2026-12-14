//! `Listed<C>`: the mark of an export that the contract `C` lists, which `Namespace::export` asks for.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Implemented by `module_contract!` only, once for each export it lists, so that `Namespace::export` reads only an
/// export whose function-ness the contract's run-time check covered. The supertrait makes a listed export of another
/// contract a compile error, and a listing written twice is two conflicting impls.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not an export that `{C}` lists in its `typewright::module_contract!`",
  label = "not listed by the contract",
  note = "`narrow` checks at run time only the exports a contract lists, so `export` reads only those: add it to the contract's `module_contract!`"
)]
pub trait Listed<C: crate::rust::module_contract::ModuleContract>:
  crate::rust::module_export::ModuleExport<Contract = C>
{
}
