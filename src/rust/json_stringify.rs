//! `JSON.stringify(value)` in the typed layer, for a `JsonText` value only.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `JSON.stringify(value)`: the JSON text of a value that came from JSON or is a decoded data model, so the
  /// result is always a string. The global `JSON` is held.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `JSON`.
  pub fn json_stringify<T: crate::rust::json_text::JsonText>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(value.refs())?;
    let json = self
      .scope
      .ambient(crate::domain::ts_module::host_member::JSON)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        crate::domain::ts_module::expr::Expr::ident(json.name().clone()),
        crate::domain::ts_module::member_name::MemberName::fixed(
          crate::domain::ts_module::host_member::JSON_STRINGIFY,
        ),
        std::vec![value.expr().clone()],
      ),
      value.refs().to_vec(),
    ))
  }
}
