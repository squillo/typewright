//! `Promise<T>`: TypeScript's `Promise<T>`, and its one handled-rejection form.
//!
//! `ts_type` is `None` (the model has no generic type). `catch` is offered for `Promise<void>` with a
//! `() => void` handler only, the form whose result type is exactly `Promise<void>`; a wider
//! `catch` needs a union result and is a later addition.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `catch` for `Promise<void>`.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): the same annotation-contract test.

/// `Promise<T>`.
#[derive(Debug)]
pub struct Promise<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::domain::typed::ty::Ty> crate::domain::typed::seal::Seal for Promise<T> {}

impl<T: crate::domain::typed::ty::Ty> crate::domain::typed::ty::Ty for Promise<T> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl<T: crate::domain::typed::ty::Ty> crate::domain::typed::non_null::NonNull for Promise<T> {}

impl<'s> crate::domain::typed::ex::Ex<'s, Promise<crate::domain::typed::ts_void::TsVoid>> {
  /// `self.catch(handler)`: a rejection is handled, never reported unhandled.
  pub fn catch(
    &self,
    handler: &crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::fn0::Fn0<crate::domain::typed::ts_void::TsVoid>,
    >,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, Promise<crate::domain::typed::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("catch", std::vec![handler.expr().clone()], handler.refs())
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
      <super::Promise<crate::domain::typed::ts_void::TsVoid> as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
