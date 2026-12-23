//! `GivenParts`: the expression and the reads of a value given where a type is wanted.
//!
//! It is the supertrait of `Given`, and its module is `pub(crate)`, so nothing outside this crate can name it or
//! implement it; that seals `Given` to `Ex`, `Var` (a read of a declared name, given as its `Ex`) and `NullableInit`.
//! Its methods are named as `Ex`'s own, so a position that takes a `&dyn Given` reads its operand as it read an `&Ex`.
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): NEW.

/// Implemented only by `Ex`, `Var` and `NullableInit`.
pub trait GivenParts {
  /// The body-model expression the value builds.
  fn expr(&self) -> &crate::domain::ts_module::expr::Expr;

  /// The declarations the value reads.
  fn refs(&self) -> &[crate::rust::decl_ref::DeclRef];
}

impl<'s, T: crate::rust::ty::Ty> GivenParts for crate::rust::ex::Ex<'s, T> {
  fn expr(&self) -> &crate::domain::ts_module::expr::Expr {
    crate::rust::ex::Ex::expr(self)
  }

  fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    crate::rust::ex::Ex::refs(self)
  }
}

impl<'s, T: crate::rust::ty::Ty> GivenParts for crate::rust::var::Var<'s, T> {
  fn expr(&self) -> &crate::domain::ts_module::expr::Expr {
    GivenParts::expr(std::ops::Deref::deref(self))
  }

  fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    GivenParts::refs(std::ops::Deref::deref(self))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_given_value_is_its_expression_and_its_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: the constant `x`, given as a `&dyn Given` both as its `Ex` and as its `Var`, is the expression `x` reading
    // `x`, the same as the `Ex`.
    // Justification: a given value that lost its reads would let a value from a closed scope be passed without the
    // scope check refusing it, and one that changed its expression would print a value the script did not give.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let x = b.constant("x", &b.number(2.0))?;
        let given: &dyn crate::rust::given::Given<'_, crate::rust::ts_number::TsNumber> = &*x;
        std::assert_eq!(given.expr(), x.expr());
        std::assert_eq!(given.refs(), x.refs());
        std::assert_eq!(given.refs().len(), 1);
        let named: &dyn crate::rust::given::Given<'_, crate::rust::ts_number::TsNumber> = &x;
        std::assert_eq!(named.expr(), x.expr());
        std::assert_eq!(named.refs(), x.refs());
        std::result::Result::Ok(())
      },
    )
    .map(|_| ())
  }
}
