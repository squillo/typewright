//! The registered content scripts of `chrome.scripting` in the typed layer.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T17:31:17Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Fix it and update both pins (Recommended)", by card 2026-12-12): `register_content_scripts` asserts `chrome.scripting.RegisteredContentScript[]`, the type `@types/chrome` gives the API's argument, not `unknown[]`, which strict `tsc` refused (TS2345) once the check read the real `@types/chrome`; the JavaScript is unchanged.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `chrome.scripting.registerContentScripts((scripts as chrome.scripting.RegisteredContentScript[]))`: `scripts` is
  /// JSON data (a decoded data model or a `JsonValue`), never a function or a value the program computed some other
  /// way; the browser rejects the promise for a wrong shape. The TypeScript asserts the array the API takes, by the
  /// qualified name `@types/chrome` declares it under (`TsType::Qualified`), so strict `tsc` accepts the call.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn register_content_scripts<T: crate::rust::json_text::JsonText>(
    &mut self,
    scripts: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    let ident = crate::domain::js_literal::js_ident::JsIdent::new;
    let registered = crate::domain::ts_module::qualified_type_name::QualifiedTypeName::new(
      crate::domain::ts_module::type_name::TypeName::new(ident(
        crate::domain::ts_module::host_member::CHROME,
      )?)?,
      ident(crate::domain::ts_module::host_member::SCRIPTING)?,
    )
    .member(ident("RegisteredContentScript")?);
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::SCRIPTING,
        crate::domain::ts_module::host_member::REGISTER_CONTENT_SCRIPTS,
      ],
      std::option::Option::Some(std::vec![crate::domain::ts_module::expr::Expr::as_type(
        scripts.expr().clone(),
        crate::domain::ts_module::types::TsType::array(
          crate::domain::ts_module::types::TsType::Qualified(registered),
        ),
      )]),
      scripts.refs(),
    )
  }

  /// `chrome.scripting.unregisterContentScripts({ ids })`.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn unregister_content_scripts(
    &mut self,
    ids: &crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    let filter =
      crate::domain::ts_module::expr::Expr::object(std::vec![("ids", ids.expr().clone())])?;
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::SCRIPTING,
        crate::domain::ts_module::host_member::UNREGISTER_CONTENT_SCRIPTS,
      ],
      std::option::Option::Some(std::vec![filter]),
      ids.refs(),
    )
  }
}
