//! The two alternatives of `CSSNumberish`.
//!
//! Revision History
//! - 2026-11-29T03:04:50Z @AI(PRD-875-EXT TW-7 general unions, on Scott's ruling "Structural name (Recommended)"): NEW.

/// A number or a CSS numeric value. The vendored lib names this union `CSSNumberish`.
#[derive(Debug)]
pub enum NumberOrCssNumericValue {}

impl crate::rust::seal::Seal for NumberOrCssNumericValue {}

impl crate::rust::ty::Ty for NumberOrCssNumericValue {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
      crate::domain::ts_module::types::TsType::Number,
      <crate::rust::dom::css::css_numeric_value::CssNumericValue as crate::rust::ty::Ty>::ts_type(
      )?,
    ))
  }
}

impl crate::rust::non_null::NonNull for NumberOrCssNumericValue {}

#[diagnostic::do_not_recommend]
impl crate::rust::extends::Extends<NumberOrCssNumericValue> for crate::rust::ts_number::TsNumber {}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::extends::Extends<crate::rust::dom::css::css_numeric_value::CssNumericValue>>
  crate::rust::extends::Extends<NumberOrCssNumericValue> for T
{
}
