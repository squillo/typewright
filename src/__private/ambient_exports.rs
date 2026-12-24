//! `AmbientExports`: the carrier of a module contract's reach, which `rust::namespace::Namespace` reads as its own.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "Carry via macros (Recommended)"): NEW.

/// Implemented by `module_contract!` only, for a contract whose every listed export's signature is `Ambient`, with
/// their reach joined.
///
/// The macro writes it as `impl<R> AmbientExports for Contract where for<'a> (<A as ModuleExport>::Signature, ..):
/// AmbientList<Reach = R>`: the higher-ranked bound is checked where the contract is used, not where it is declared.
/// Only a seal of `ModuleContract` written by hand, through `__private`, can write it apart from the exports;
/// `ForeignGlobal`'s run-time checks (`BuildError::ForeignAnnotation`, `BuildError::Data`) are the backstop of that
/// bypass.
pub trait AmbientExports: crate::rust::module_contract::ModuleContract {
  /// The reach of the contract's exports' signatures joined.
  type Reach: crate::rust::reach::Reach;
}
