//! `Fn0<R>`: a function of no parameters returning `R`.
//!
//! `ts_type` is `None` (the model has no function type); an arrow's own return annotation is derived
//! from `R`, not from this.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): a test that the marker has no spelling, so a parameter of it is refused as Unannotatable.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-28T22:17:33Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): call the nullary function with its declared result.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A function of no parameters returning `R`.
#[derive(Debug)]
pub struct Fn0<R>(std::marker::PhantomData<fn() -> R>);

impl<R: crate::rust::ty::Ty> crate::rust::seal::Seal for Fn0<R> {}

impl<R: crate::rust::ty::Ty> crate::rust::ty::Ty for Fn0<R> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl<R: crate::rust::ty::Ty> crate::rust::non_null::NonNull for Fn0<R> {}

impl<'s, R: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, Fn0<R>> {
  /// Calls this function with no arguments.
  pub fn call0(&self) -> crate::rust::ex::Ex<'s, R> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(self.expr().clone(), std::vec![]),
      self.refs().to_vec(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_has_no_spelling_so_a_parameter_of_it_is_refused_as_unannotatable() {
    // Test: the marker reports no spelling.
    // Justification: an annotation is always derived, never guessed: a type the model cannot spell must
    // read `None` so that declaring a parameter of it fails as `Unannotatable` and forces a model
    // addition. A marker that silently claimed a spelling would print a type TypeScript never checked.
    std::assert_eq!(
      <super::Fn0<crate::rust::ts_void::TsVoid> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
    std::assert_eq!(
      <super::Fn0<crate::rust::ts_number::TsNumber> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
