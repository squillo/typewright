//! `call3` on a function of three parameters: each argument is given where its parameter's type is wanted (`Given`),
//! as every argument of `call1` to `call5` is: a value of exactly that type, or a bare `null` (`Block::null`) where
//! the parameter is `P | null`. A `string | null` parameter takes a `Nullable<TsString>` (`Ex::or_null` of a string)
//! or a bare `null` (the owner's ruling "Where T | null wanted (Recommended)"); the call's type is the function's
//! return type, whatever it is given.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T04:03:39Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): each argument of `call3` is a `&dyn Given<'s, _>` of its parameter's type, so a bare `null` (`Ex<TsNull>`) passes where the parameter is `P | null`; a value of exactly the parameter's type passes as before, and the printed call is unchanged.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): docs only: every argument of `call1` to `call5` is given as `call3`'s is.

impl<
  's,
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
> crate::rust::ex::Ex<'s, crate::rust::fn3::Fn3<A, B, C, R>>
{
  /// `self(a, b, c)`, typed `R`.
  pub fn call3(
    &self,
    a: &dyn crate::rust::given::Given<'s, A>,
    b: &dyn crate::rust::given::Given<'s, B>,
    c: &dyn crate::rust::given::Given<'s, C>,
  ) -> crate::rust::ex::Ex<'s, R> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(
        self.expr().clone(),
        std::vec![a.expr().clone(), b.expr().clone(), c.expr().clone()],
      ),
      [self.refs(), a.refs(), b.refs(), c.refs()].concat(),
    )
  }
}
