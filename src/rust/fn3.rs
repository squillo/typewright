//! `Fn3<A, B, C, R>`: a function of three parameters of types `A`, `B` and `C`, returning `R`.
//!
//! It is spelled `(a: A, b: B, c: C) => R` (`TsType::FunctionOf`, its parameters named by place as an export's
//! signature names them; the owner's ruling "Spell all (Recommended)"), so a record, a map, a parameter or a constant
//! of it is annotated; an arrow's own annotations are derived from its parameter types and `R`, not from this. A
//! generated member that takes or returns a function of three parameters names this marker, and only that exact type
//! passes (the owner's ruling "Exact type only").
//!
//! Revision History
//! - 2026-11-22T22:10:42Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled: `ts_type` is the function type `(a: A, b: B, c: C) => R` made from `spelling`, which joins its parts' spellings and the declarations they name, and `LOCAL` is any part's; the doc says so; the test asserts the spelling in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when each parameter and the result are, with their reaches joined, as the audit walks a function type's parameters and result.

/// A function of three parameters of types `A`, `B` and `C`, returning `R`.
#[derive(Debug)]
pub struct Fn3<A, B, C, R>(std::marker::PhantomData<(A, B, C, R)>);

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, C: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  crate::rust::seal::Seal for Fn3<A, B, C, R>
{
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, C: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  crate::rust::ty::Ty for Fn3<A, B, C, R>
{
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::function(
      std::vec![A::spelling()?, B::spelling()?, C::spelling()?],
      R::spelling()?,
    ))
  }

  const LOCAL: bool = A::LOCAL || B::LOCAL || C::LOCAL || R::LOCAL;
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, C: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  crate::rust::non_null::NonNull for Fn3<A, B, C, R>
{
}

#[diagnostic::do_not_recommend]
impl<
  A: crate::rust::ambient::Ambient,
  B: crate::rust::ambient::Ambient,
  C: crate::rust::ambient::Ambient,
  R: crate::rust::ambient::Ambient,
> crate::rust::ambient::Ambient for Fn3<A, B, C, R>
{
  type Reach = <<A as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
    <<B as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
      <<C as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
        <R as crate::rust::ambient::Ambient>::Reach,
      >,
    >,
  >;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_is_spelled_as_a_function_type_its_parameters_named_by_place() {
    // Test: `Fn3` of number, string, boolean and void is spelled `(a: number, b: string, c: boolean) => void`.
    // Justification: a function is a value a record, a map, a parameter or a constant holds, so the marker must have
    // the type TypeScript checks it by; each parameter's name is its place, so a swapped pair of parameter types
    // would spell another function.
    std::assert_eq!(
      <super::Fn3<
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_string::TsString,
        crate::rust::ts_boolean::TsBoolean,
        crate::rust::ts_void::TsVoid,
      > as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::function(
        std::vec![
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("a"),
            crate::domain::ts_module::types::TsType::Number,
          ),
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("b"),
            crate::domain::ts_module::types::TsType::String,
          ),
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("c"),
            crate::domain::ts_module::types::TsType::Boolean,
          ),
        ],
        crate::domain::ts_module::types::TsType::Void,
      ))
    );
  }
}
