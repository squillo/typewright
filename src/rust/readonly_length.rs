//! `length` on a typed read-only array.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
