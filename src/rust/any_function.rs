//! `AnyFunction`: TypeScript's `Function`, the marker of a global the crate reads itself (`Block::global_read`: a
//! global function it calls at once, or the `Promise` class) and never hands to a caller.
//!
//! It offers nothing: there is no untyped call. Foreign code is reached only through a contract the consumer
//! declares (`ModuleContract`, checked by `Ex<Unknown>::narrow`).
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): the same annotation-contract test.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): `call_untyped` removed with the untyped escape; the marker stays for the crate's own global reads.

/// TypeScript's `Function`.
#[derive(Debug)]
pub enum AnyFunction {}

impl crate::rust::seal::Seal for AnyFunction {}

impl crate::rust::ty::Ty for AnyFunction {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::rust::non_null::NonNull for AnyFunction {}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_has_no_spelling_so_a_parameter_of_it_is_refused_as_unannotatable() {
    // Test: the marker reports no spelling.
    // Justification: an annotation is always derived, never guessed: a type the model cannot spell must
    // read `None` so that declaring a parameter of it fails as `Unannotatable` and forces a model
    // addition. A marker that silently claimed a spelling would print a type TypeScript never checked.
    std::assert_eq!(
      <super::AnyFunction as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
