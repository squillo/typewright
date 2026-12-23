//! `Fn1<A, R>`: a function of one parameter of type `A`, returning `R`.
//!
//! It is spelled `(a: A) => R` (`TsType::FunctionOf`, its parameters named by place as an export's signature names
//! them; the owner's ruling "Spell all (Recommended)"), so a record, a map, a parameter or a constant of it is
//! annotated; an arrow's own annotations are derived from its parameter types and `R`, not from this. A generated
//! member that takes or returns a function of one parameter names this marker, and only that exact type passes (the
//! owner's ruling "Exact type only").
//!
//! Revision History
//! - 2026-11-22T22:10:42Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-11-28T22:15:44Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): call a unary function with its exact parameter type.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled: `ts_type` is the function type `(a: A) => R` made from `spelling`, which joins its parts' spellings and the declarations they name, and `LOCAL` is any part's; the doc says so; the test asserts the spelling in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.

/// A function of one parameter of type `A`, returning `R`.
#[derive(Debug)]
pub struct Fn1<A, R>(std::marker::PhantomData<(A, R)>);

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> crate::rust::seal::Seal for Fn1<A, R> {}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> crate::rust::ty::Ty for Fn1<A, R> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::function(
      std::vec![A::spelling()?],
      R::spelling()?,
    ))
  }

  const LOCAL: bool = A::LOCAL || R::LOCAL;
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
  fn the_marker_is_spelled_as_a_function_type_its_parameters_named_by_place() {
    // Test: `Fn1` of number and void is spelled `(a: number) => void`.
    // Justification: a function is a value a record, a map, a parameter or a constant holds, so the marker must have
    // the type TypeScript checks it by; each parameter's name is its place, so a swapped pair of parameter types
    // would spell another function.
    std::assert_eq!(
      <super::Fn1<
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_void::TsVoid,
      > as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::function(
        std::vec![
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("a"),
            crate::domain::ts_module::types::TsType::Number,
          ),
        ],
        crate::domain::ts_module::types::TsType::Void,
      ))
    );
  }
}
