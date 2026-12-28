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
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): `call1`'s argument is a `&dyn Given<'s, A>`, so a bare `null` passes where the parameter is `P | null`; a value of exactly `A` passes as before and the printed call is unchanged. A test, appended last, of a bare `null` given to a `string | null` parameter.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when each parameter and the result are, with their reaches joined, as the audit walks a function type's parameters and result.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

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
  /// Calls the function with its argument and preserves both sets of reads. The argument is given where the parameter's
  /// type is wanted (`Given`): a value of exactly that type, or a bare `null` where the parameter is `P | null`.
  pub fn call1(&self, arg: &dyn crate::rust::given::Given<'s, A>) -> crate::rust::ex::Ex<'s, R> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        self.expr().clone(),
        std::vec![arg.expr().clone()],
      ),
      [self.refs(), arg.refs()].concat(),
    )
  }
}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::ambient::Ambient, R: crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for Fn1<A, R>
{
  type Reach = <<A as crate::rust::ambient::Ambient>::Reach as crate::rust::reach::Reach>::Join<
    <R as crate::rust::ambient::Ambient>::Reach,
  >;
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

  #[test]
  fn a_bare_null_is_given_to_a_nullable_parameter()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an arrow of a `string | null` parameter, called with `b.null()`, prints `show(null)`, and the arrow's
    // parameter is annotated `string | null`.
    // Justification: a bare `null` is given where a `P | null` is wanted (the owner's ruling "Convert all
    // (Recommended)"), so a function of a nullable parameter is called with `null` as TypeScript would call it, and
    // the call prints the literal `null` and nothing else.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let show = b
          .void_arrow1::<crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>, _>(
            "label",
            |b, label| {
              b.constant("seen", label)?;
              std::result::Result::Ok(())
            },
          )?;
        let show = b.constant("show", &show)?;
        b.run(&show.call1(&b.null()))?;
        std::result::Result::Ok(())
      },
    )?;
    let native = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      native.ts(),
      "(function () {\n  const show = (label: string | null): void => {\n    const seen = label;\n  };\n  show(null);\n})();\n"
    );
    std::assert_eq!(
      native.js(),
      "(function () {\n  const show = (label) => {\n    const seen = label;\n  };\n  show(null);\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
