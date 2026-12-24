//! `Fn5<A, B, C, D, E, R>`: a function of five parameters of types `A`, `B`, `C`, `D` and `E`, returning `R`.
//!
//! It is spelled `(a: A, b: B, c: C, d: D, e: E) => R` (`TsType::FunctionOf`, its parameters named by place as an
//! export's signature names them; the owner's ruling "Spell all (Recommended)"), so a record, a map, a parameter or a
//! constant of it is annotated; an arrow's own annotations are derived from its parameter types and `R`, not from this.
//! A generated member that takes or returns a function of five parameters names this marker, and only that exact type
//! passes (the owner's ruling "Exact type only").
//!
//! Revision History
//! - 2026-11-22T22:10:42Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:51:32Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `call5`, appended last: call a function of five parameters with its exact parameter types.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled: `ts_type` is the function type `(a: A, b: B, c: C, d: D, e: E) => R` made from `spelling`, which joins its parts' spellings and the declarations they name, and `LOCAL` is any part's; the doc says so; the test asserts the spelling in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): each argument of `call5` is a `&dyn Given<'s, _>` of its parameter's type, so a bare `null` passes where the parameter is `P | null`; a value of exactly the parameter's type passes as before and the printed call is unchanged.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when each parameter and the result are, with their reaches joined, as the audit walks a function type's parameters and result.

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
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::function(
      std::vec![
        A::spelling()?,
        B::spelling()?,
        C::spelling()?,
        D::spelling()?,
        E::spelling()?
      ],
      R::spelling()?,
    ))
  }

  const LOCAL: bool = A::LOCAL || B::LOCAL || C::LOCAL || D::LOCAL || E::LOCAL || R::LOCAL;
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

impl<
  's,
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  D: crate::rust::ty::Ty,
  E: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::ex::Ex<'s, Fn5<A, B, C, D, E, R>>
{
  /// `self(a, b, c, d, e)`, typed `R`: each argument is given where its parameter's type is wanted
  /// (`Given`), a value of exactly that type or a bare `null` where the parameter is `P | null`, and the
  /// call keeps every read, the function's first and then each argument's in order.
  pub fn call5(
    &self,
    a: &dyn crate::rust::given::Given<'s, A>,
    b: &dyn crate::rust::given::Given<'s, B>,
    c: &dyn crate::rust::given::Given<'s, C>,
    d: &dyn crate::rust::given::Given<'s, D>,
    e: &dyn crate::rust::given::Given<'s, E>,
  ) -> crate::rust::ex::Ex<'s, R> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        self.expr().clone(),
        std::vec![
          a.expr().clone(),
          b.expr().clone(),
          c.expr().clone(),
          d.expr().clone(),
          e.expr().clone()
        ],
      ),
      [
        self.refs(),
        a.refs(),
        b.refs(),
        c.refs(),
        d.refs(),
        e.refs(),
      ]
      .concat(),
    )
  }
}

#[diagnostic::do_not_recommend]
impl<
  A: crate::rust::ambient::Ambient,
  B: crate::rust::ambient::Ambient,
  C: crate::rust::ambient::Ambient,
  D: crate::rust::ambient::Ambient,
  E: crate::rust::ambient::Ambient,
  R: crate::rust::ambient::Ambient,
> crate::rust::ambient::Ambient for Fn5<A, B, C, D, E, R>
{
  type Reach = <<A as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
    <<B as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
      <<C as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
        <<D as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
          <<E as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
            <R as crate::rust::ambient::Ambient>::Reach,
          >,
        >,
      >,
    >,
  >;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_is_spelled_as_a_function_type_its_parameters_named_by_place() {
    // Test: `Fn5` of number, string, boolean, number, string and void is spelled
    // `(a: number, b: string, c: boolean, d: number, e: string) => void`.
    // Justification: a function is a value a record, a map, a parameter or a constant holds, so the marker must have
    // the type TypeScript checks it by; each parameter's name is its place, so a swapped pair of parameter types
    // would spell another function.
    std::assert_eq!(
      <super::Fn5<
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_string::TsString,
        crate::rust::ts_boolean::TsBoolean,
        crate::rust::ts_number::TsNumber,
        crate::rust::ts_string::TsString,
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
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("d"),
            crate::domain::ts_module::types::TsType::Number,
          ),
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("e"),
            crate::domain::ts_module::types::TsType::String,
          ),
        ],
        crate::domain::ts_module::types::TsType::Void,
      ))
    );
  }
}
