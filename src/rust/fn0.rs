//! `Fn0<R>`: a function of no parameters returning `R`.
//!
//! It is spelled `() => R` (`TsType::FunctionOf`, the owner's ruling "Spell all (Recommended)"), so a record, a map, a
//! parameter or a constant of it is annotated; an arrow's own return annotation is derived from `R`, not from this.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): a test that the marker has no spelling, so a parameter of it is refused as Unannotatable.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-28T22:17:33Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): call the nullary function with its declared result.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled: `ts_type` is the function type `() => R` made from `spelling`, which joins its parts' spellings and the declarations they name, and `LOCAL` is any part's; the doc says so; the test asserts the spelling in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when each parameter and the result are, with their reaches joined, as the audit walks a function type's parameters and result.

/// A function of no parameters returning `R`.
#[derive(Debug)]
pub struct Fn0<R>(std::marker::PhantomData<fn() -> R>);

impl<R: crate::rust::ty::Ty> crate::rust::seal::Seal for Fn0<R> {}

impl<R: crate::rust::ty::Ty> crate::rust::ty::Ty for Fn0<R> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::function(
      std::vec::Vec::new(),
      R::spelling()?,
    ))
  }

  const LOCAL: bool = R::LOCAL;
}

impl<R: crate::rust::ty::Ty> crate::rust::non_null::NonNull for Fn0<R> {}

impl<'s, R: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, Fn0<R>> {
  /// Calls this function with no arguments.
  pub fn call0(&self) -> crate::rust::ex::Ex<'s, R> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::call(self.expr().clone(), std::vec![]),
      self.refs().to_vec(),
    )
  }
}

#[diagnostic::do_not_recommend]
impl<R: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for Fn0<R> {
  type Reach = <R as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_is_spelled_as_a_function_type_of_no_parameters() {
    // Test: `Fn0` of void is spelled `() => void`, and of number `() => number`.
    // Justification: a function is a value a record, a map, a parameter or a constant holds, so the marker must have
    // the type TypeScript checks it by, its result derived from `R`.
    for (spelled, returns) in [
      (
        <super::Fn0<crate::rust::ts_void::TsVoid> as crate::rust::ty::Ty>::ts_type(),
        crate::domain::ts_module::types::TsType::Void,
      ),
      (
        <super::Fn0<crate::rust::ts_number::TsNumber> as crate::rust::ty::Ty>::ts_type(),
        crate::domain::ts_module::types::TsType::Number,
      ),
    ] {
      std::assert_eq!(
        spelled,
        std::option::Option::Some(crate::domain::ts_module::types::TsType::function(
          std::vec::Vec::new(),
          returns,
        ))
      );
    }
  }
}
