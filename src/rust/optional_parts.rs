//! `OptionalParts<'s>`: the expression and reads of an optional argument, or nothing when it is left out.
//!
//! It is the supertrait of `OptionalArg`, and its module is `pub(crate)`, so nothing outside this crate can name it,
//! implement it or call `parts`; that seals `OptionalArg` to its two impls. A generated member's body calls `parts` on
//! each optional argument, and on each item of a rest argument, and passes the results to `Ex::call_trailing`. It is
//! compiled with `dom-core`, which every `dom-*` area turns on, because only the generated members call it.
//!
//! Revision History
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's ruling "Given or None"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Implemented only by `&Ex` (a value given) and `Option<&Ex>` (a value given, or one left out).
pub trait OptionalParts<'s> {
  /// The argument's expression and the declarations it reads, or `None` when it is left out.
  fn parts(
    self,
  ) -> std::option::Option<(
    crate::domain::ts_module::expr::Expr,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  )>;
}

impl<'s, A: crate::rust::ty::Ty> OptionalParts<'s> for &crate::rust::ex::Ex<'s, A> {
  fn parts(
    self,
  ) -> std::option::Option<(
    crate::domain::ts_module::expr::Expr,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  )> {
    std::option::Option::Some((self.expr().clone(), self.refs().to_vec()))
  }
}

impl<'s, A: crate::rust::ty::Ty> OptionalParts<'s>
  for std::option::Option<&crate::rust::ex::Ex<'s, A>>
{
  fn parts(
    self,
  ) -> std::option::Option<(
    crate::domain::ts_module::expr::Expr,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  )> {
    self.and_then(OptionalParts::parts)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_given_value_is_its_expression_and_reads_and_a_left_out_one_is_nothing()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: the constant `x`, given bare or as `Some`, is the expression `x` reading `x` once; `None` is nothing.
    // Justification: a given argument that lost its reads would let a value from a closed scope be passed without
    // the scope check refusing it, and a left-out one that became something would print an argument the script did
    // not give.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let two = b.number(2.0);
        let x = b.constant("x", &two)?;
        let given = super::OptionalParts::parts(&*x);
        std::assert_eq!(
          given.as_ref().map(|(expr, reads)| (expr, reads.len())),
          std::option::Option::Some((x.expr(), 1))
        );
        std::assert_eq!(
          super::OptionalParts::parts(std::option::Option::Some(&*x)),
          given
        );
        std::assert_eq!(
          super::OptionalParts::parts(
            std::option::Option::<&crate::rust::ex::Ex<'_, crate::rust::ts_number::TsNumber>>::None
          ),
          std::option::Option::None
        );
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }
}
