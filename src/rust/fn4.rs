//! `Fn4<A, B, C, D, R>`: a function of four parameters of types `A`, `B`, `C` and `D`, returning `R`.
//!
//! `ts_type` is `None`, as for `Fn0` (the model has no function type): an arrow's annotations are derived from its
//! parameter types and `R`, not from this. A generated member that takes or returns a function of four parameters
//! names this marker, and only that exact type passes (the owner's ruling "Exact type only").
//!
//! Revision History
//! - 2026-11-22T22:10:42Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:51:32Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `call4`, appended last: call a function of four parameters with its exact parameter types.

/// A function of four parameters of types `A`, `B`, `C` and `D`, returning `R`.
#[derive(Debug)]
pub struct Fn4<A, B, C, D, R>(std::marker::PhantomData<(A, B, C, D, R)>);

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::seal::Seal for Fn4<A, B, C, D, R>
{
}

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::ty::Ty for Fn4<A, B, C, D, R>
{
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::non_null::NonNull for Fn4<A, B, C, D, R>
{
}

impl<
  's,
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::ex::Ex<'s, Fn4<A, B, C, D, R>>
{
  /// `self(a, b, c, d)`, typed `R`: each argument has exactly its parameter's type, and the call keeps
  /// every read, the function's first and then each argument's in order.
  pub fn call4(
    &self,
    a: &crate::rust::ex::Ex<'s, A>,
    b: &crate::rust::ex::Ex<'s, B>,
    c: &crate::rust::ex::Ex<'s, C>,
    d: &crate::rust::ex::Ex<'s, D>,
  ) -> crate::rust::ex::Ex<'s, R> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        self.expr().clone(),
        std::vec![
          a.expr().clone(),
          b.expr().clone(),
          c.expr().clone(),
          d.expr().clone()
        ],
      ),
      [self.refs(), a.refs(), b.refs(), c.refs(), d.refs()].concat(),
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
      <super::Fn4<
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_void::TsVoid,
      > as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
