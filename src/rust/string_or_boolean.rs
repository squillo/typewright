//! The TypeScript union `string | boolean`.
//!
//! Revision History
//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// A string (including a string-literal type) or a boolean.
#[derive(Debug)]
pub enum StringOrBoolean {}

impl crate::rust::seal::Seal for StringOrBoolean {}

impl crate::rust::ty::Ty for StringOrBoolean {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::String,
        crate::domain::ts_module::types::TsType::Boolean,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for StringOrBoolean {}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::extends::Extends<crate::rust::ts_string::TsString>>
  crate::rust::extends::Extends<StringOrBoolean> for T
{
}

#[diagnostic::do_not_recommend]
impl crate::rust::extends::Extends<StringOrBoolean> for crate::rust::ts_boolean::TsBoolean {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for StringOrBoolean {
  type Reach = crate::rust::everywhere::Everywhere;
}
