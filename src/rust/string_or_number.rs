//! The TypeScript union `string | number`.
//!
//! Revision History
//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.

/// A string (including a string-literal type) or a number.
#[derive(Debug)]
pub enum StringOrNumber {}

impl crate::rust::seal::Seal for StringOrNumber {}

impl crate::rust::ty::Ty for StringOrNumber {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::String,
        crate::domain::ts_module::types::TsType::Number,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for StringOrNumber {}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::extends::Extends<crate::rust::ts_string::TsString>>
  crate::rust::extends::Extends<StringOrNumber> for T
{
}

#[diagnostic::do_not_recommend]
impl crate::rust::extends::Extends<StringOrNumber> for crate::rust::ts_number::TsNumber {}
