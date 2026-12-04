//! Text passed to an accessible control.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "Also dynamic and ID refs"): Text passed to an accessible control.

/// Text kept verbatim for display after checking that it contains a nonblank character.
pub enum ControlText<'s> {
  /// Text checked by Rust before building the script.
  Literal(crate::rust::button_label::ButtonLabel),
  /// A string evaluated once and checked by the emitted script before attachment.
  Dynamic(crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>),
}
impl<'s> ControlText<'s> {
  pub(crate) fn expression(self) -> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
    match self {
      Self::Literal(label) => crate::rust::ex::Ex::from_parts(
        crate::domain::ts_module::expr::Expr::string(label.text()),
        vec![],
      ),
      Self::Dynamic(value) => value,
    }
  }
}
