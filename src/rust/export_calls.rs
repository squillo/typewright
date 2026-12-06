//! `call3` on a function of three parameters: each argument has exactly its parameter's type, as
//! `call1`'s does; a `string | null` parameter takes a `Nullable<TsString>` (`Block::null`, or `Ex::or_null` of a
//! string).
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
    a: &crate::rust::ex::Ex<'s, A>,
    b: &crate::rust::ex::Ex<'s, B>,
    c: &crate::rust::ex::Ex<'s, C>,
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
