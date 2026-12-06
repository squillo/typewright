//! `AnyFunction`: TypeScript's `Function`, what an `unknown` is narrowed to by `instanceof Function`.
//!
//! The only thing offered is the UNTYPED call (`call_untyped`), because that is what TypeScript allows on
//! a `Function`: any arguments in, `any` out (modelled as `unknown`, which is stricter and prints the
//! same). Every argument is spelled `value.untyped()` so the escape is visible at the call.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): the same annotation-contract test.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// TypeScript's `Function`.
#[derive(Debug)]
pub enum AnyFunction {}

impl crate::rust::seal::Seal for AnyFunction {}

impl crate::rust::ty::Ty for AnyFunction {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::rust::non_null::NonNull for AnyFunction {}

impl<'s> crate::rust::ex::Ex<'s, AnyFunction> {
  /// `self(args...)`: an untyped call; the result is `unknown`.
  pub fn call_untyped(
    &self,
    args: &[crate::rust::untyped_arg::UntypedArg],
  ) -> crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> {
    let exprs: std::vec::Vec<crate::domain::ts_module::expr::Expr> =
      args.iter().map(|arg| arg.expr().clone()).collect();
    let refs: std::vec::Vec<crate::rust::decl_ref::DeclRef> = args
      .iter()
      .flat_map(|arg| arg.refs().iter().cloned())
      .collect();
    crate::rust::ex::Ex::from_parts(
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
      <super::AnyFunction as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
