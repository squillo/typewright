//! `JSON.parse(text)` in the typed layer: JSON text in, a sealed `JsonValue` out.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `(JSON.parse(text) as unknown)`: the value the text holds, as a `JsonValue`; the assertion keeps TypeScript
  /// from typing it `any`. Malformed text throws a `SyntaxError`
  /// (`Block::try_` recovers from it). The global `JSON` is held.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `JSON`.
  pub fn json_parse(
    &mut self,
    text: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(text.refs())?;
    let json = self
      .scope
      .ambient(crate::domain::ts_module::host_member::JSON)?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::as_type(
        crate::domain::ts_module::expr::Expr::method_call(
          crate::domain::ts_module::expr::Expr::ident(json.name().clone()),
          crate::domain::ts_module::member_name::MemberName::fixed(
            crate::domain::ts_module::host_member::JSON_PARSE,
          ),
          std::vec![text.expr().clone()],
        ),
        crate::domain::ts_module::types::TsType::Unknown,
      ),
      text.refs().to_vec(),
    ))
  }
}
