//! `length` on a typed read-only array.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

impl<'s, T: crate::rust::ty::Ty>
  crate::rust::ex::Ex<'s, crate::rust::ts_readonly_array::TsReadonlyArray<T>>
{
  /// `self.length`: the number of elements.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn length(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member(crate::domain::ts_module::host_member::LENGTH)
  }
}
