//! `Fn0<R>`: a function of no parameters returning `R`.
//!
//! `ts_type` is `None` (the model has no function type); an arrow's own return annotation is derived
//! from `R`, not from this.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): a test that the marker has no spelling, so a parameter of it is refused as Unannotatable.

/// A function of no parameters returning `R`.
#[derive(Debug)]
pub struct Fn0<R>(std::marker::PhantomData<fn() -> R>);

impl<R: crate::domain::typed::ty::Ty> crate::domain::typed::seal::Seal for Fn0<R> {}

impl<R: crate::domain::typed::ty::Ty> crate::domain::typed::ty::Ty for Fn0<R> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl<R: crate::domain::typed::ty::Ty> crate::domain::typed::non_null::NonNull for Fn0<R> {}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_has_no_spelling_so_a_parameter_of_it_is_refused_as_unannotatable() {
    // Test: the marker reports no spelling.
    // Justification: an annotation is always derived, never guessed: a type the model cannot spell must
    // read `None` so that declaring a parameter of it fails as `Unannotatable` and forces a model
    // addition. A marker that silently claimed a spelling would print a type TypeScript never checked.
    std::assert_eq!(
      <super::Fn0<crate::domain::typed::ts_void::TsVoid> as crate::domain::typed::ty::Ty>::ts_type(
      ),
      std::option::Option::None
    );
    std::assert_eq!(
      <super::Fn0<crate::domain::typed::ts_number::TsNumber> as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
