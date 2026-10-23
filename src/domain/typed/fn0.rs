//! `Fn0<R>`: a function of no parameters returning `R`.
//!
//! `ts_type` is `None` (the model has no function type); an arrow's own return annotation is derived
//! from `R`, not from this.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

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
