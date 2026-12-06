//! The registered content scripts of `chrome.scripting` in the typed layer.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `chrome.scripting.registerContentScripts((scripts as unknown[]))`: `scripts` is JSON data (a decoded data model
  /// or a `JsonValue`), never a function or a value the program computed some other way; the browser rejects the
  /// promise for a wrong shape. The TypeScript asserts the array the API takes.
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
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::SCRIPTING,
        crate::domain::ts_module::host_member::REGISTER_CONTENT_SCRIPTS,
      ],
      std::option::Option::Some(std::vec![crate::domain::ts_module::expr::Expr::as_type(
        scripts.expr().clone(),
        crate::domain::ts_module::types::TsType::array(
          crate::domain::ts_module::types::TsType::Unknown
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
