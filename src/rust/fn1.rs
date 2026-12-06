//! `Fn1<A, R>`: a function of one parameter of type `A`, returning `R`.
//!
//! `ts_type` is `None`, as for `Fn0` (the model has no function type): an arrow's annotations are derived from its
//! parameter types and `R`, not from this. A generated member that takes or returns a function of one parameter
//! names this marker, and only that exact type passes (the owner's ruling "Exact type only").
//!
//! Revision History
//! - 2026-11-22T22:10:42Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-11-28T22:15:44Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): call a unary function with its exact parameter type.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A function of one parameter of type `A`, returning `R`.
#[derive(Debug)]
pub struct Fn1<A, R>(std::marker::PhantomData<(A, R)>);

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> crate::rust::seal::Seal for Fn1<A, R> {}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> crate::rust::ty::Ty for Fn1<A, R> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> crate::rust::non_null::NonNull for Fn1<A, R> {}

impl<'s, A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, Fn1<A, R>> {
  /// Calls the function with its declared argument and preserves both sets of reads.
  pub fn call1(&self, arg: &crate::rust::ex::Ex<'s, A>) -> crate::rust::ex::Ex<'s, R> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        self.expr().clone(),
        std::vec![arg.expr().clone()],
      ),
      [self.refs(), arg.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_has_no_spelling_so_a_parameter_of_it_is_refused_as_unannotatable() {
    // Test: the marker reports no spelling.
    // Justification: an annotation is always derived, never guessed: a type the model cannot spell must read
    // `None`, so declaring a parameter of it fails as `Unannotatable` instead of printing a type TypeScript never
    // checked.
    std::assert_eq!(
      <super::Fn1<crate::rust::ts_number::TsNumber, crate::rust::ts_void::TsVoid> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
