//! `chrome.runtime` in the typed layer: a packaged file's URL, the manifest, a port, and whether the last callback
//! failed.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `chrome.runtime.getURL(P::PATH)`: the full URL of a packaged file, its path a compile-time constant.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn extension_url<P: crate::domain::ts_module::static_path::StaticPath>(
    &mut self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::RUNTIME,
        crate::domain::ts_module::host_member::GET_URL,
      ],
      std::option::Option::Some(std::vec![crate::domain::ts_module::expr::Expr::string(
        P::PATH
      )]),
      &[],
    )
  }

  /// `(chrome.runtime.getManifest() as unknown)`: the parsed manifest, JSON data.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn runtime_manifest(
    &mut self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue>,
    crate::error::build_error::BuildError,
  > {
    let read: crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue> = self.chrome_call(
      &[
        crate::domain::ts_module::host_member::RUNTIME,
        crate::domain::ts_module::host_member::GET_MANIFEST,
      ],
      std::option::Option::Some(std::vec::Vec::new()),
      &[],
    )?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::as_type(
        read.expr().clone(),
        crate::domain::ts_module::types::TsType::Unknown,
      ),
      std::vec::Vec::new(),
    ))
  }

  /// `chrome.runtime.connect({ name })`: a port named `name`.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn runtime_connect(
    &mut self,
    name: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::runtime_port::RuntimePort>,
    crate::error::build_error::BuildError,
  > {
    let info =
      crate::domain::ts_module::expr::Expr::object(std::vec![("name", name.expr().clone())])?;
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::RUNTIME,
        crate::domain::ts_module::host_member::CONNECT,
      ],
      std::option::Option::Some(std::vec![info]),
      name.refs(),
    )
  }

  /// `chrome.runtime.lastError !== undefined`: whether the last extension API callback failed. Its message is not
  /// offered.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn runtime_failed(
    &mut self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    let read: crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> = self.chrome_call(
      &[
        crate::domain::ts_module::host_member::RUNTIME,
        crate::domain::ts_module::host_member::LAST_ERROR,
      ],
      std::option::Option::None,
      &[],
    )?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
        read.expr().clone(),
        crate::domain::ts_module::expr::Expr::undefined(),
      ),
      std::vec::Vec::new(),
    ))
  }
}
