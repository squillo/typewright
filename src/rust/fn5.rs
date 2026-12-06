//! `Fn5<A, B, C, D, E, R>`: a function of five parameters of types `A`, `B`, `C`, `D` and `E`, returning `R`.
//!
//! `ts_type` is `None`, as for `Fn0` (the model has no function type): an arrow's annotations are derived from its
//! parameter types and `R`, not from this. A generated member that takes or returns a function of five parameters
//! names this marker, and only that exact type passes (the owner's ruling "Exact type only").
//!
//! Revision History
//! - 2026-11-22T22:10:42Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A function of five parameters of types `A`, `B`, `C`, `D` and `E`, returning `R`.
#[derive(Debug)]
pub struct Fn5<A, B, C, D, E, R>(std::marker::PhantomData<(A, B, C, D, E, R)>);

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  E: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::seal::Seal for Fn5<A, B, C, D, E, R>
{
}

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  E: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::ty::Ty for Fn5<A, B, C, D, E, R>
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
  E: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::non_null::NonNull for Fn5<A, B, C, D, E, R>
{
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
      <super::Fn5<
        crate::rust::ts_number::TsNumber,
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
