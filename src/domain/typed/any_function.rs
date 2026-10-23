//! `AnyFunction`: TypeScript's `Function`, what an `unknown` is narrowed to by `instanceof Function`.
//!
//! The only thing offered is the UNTYPED call (`call_untyped`), because that is what TypeScript allows on
//! a `Function`: any arguments in, `any` out (modelled as `unknown`, which is stricter and prints the
//! same). Every argument is spelled `value.untyped()` so the escape is visible at the call.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): the same annotation-contract test.

/// TypeScript's `Function`.
#[derive(Debug)]
pub enum AnyFunction {}

impl crate::domain::typed::seal::Seal for AnyFunction {}

impl crate::domain::typed::ty::Ty for AnyFunction {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::domain::typed::non_null::NonNull for AnyFunction {}

impl<'s> crate::domain::typed::ex::Ex<'s, AnyFunction> {
  /// `self(args...)`: an untyped call; the result is `unknown`.
  pub fn call_untyped(
    &self,
    args: &[crate::domain::typed::untyped_arg::UntypedArg],
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::unknown::Unknown> {
    let exprs: std::vec::Vec<crate::domain::ts_module::expr::Expr> =
      args.iter().map(|arg| arg.expr().clone()).collect();
    let refs: std::vec::Vec<crate::domain::typed::decl_ref::DeclRef> = args
      .iter()
      .flat_map(|arg| arg.refs().iter().cloned())
      .collect();
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(self.expr().clone(), exprs),
      [self.refs(), &refs[..]].concat(),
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
      <super::AnyFunction as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
