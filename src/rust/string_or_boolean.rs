//! The TypeScript union `string | boolean`.
//!
//! Revision History
//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A string (including a string-literal type) or a boolean.
#[derive(Debug)]
pub enum StringOrBoolean {}

impl crate::rust::seal::Seal for StringOrBoolean {}

impl crate::rust::ty::Ty for StringOrBoolean {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
      crate::domain::ts_module::types::TsType::String,
      crate::domain::ts_module::types::TsType::Boolean,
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
