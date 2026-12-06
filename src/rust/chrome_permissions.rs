//! `chrome.permissions` in the typed layer, for host origins: each takes the origin patterns and resolves to a
//! `boolean`.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T03:13:17Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `permissions_request` takes the API permissions beside the origins, from the closed `ApiPermission` set, in one request; with none it prints as before.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `chrome.permissions.<member>({ origins })`, or `({ origins, permissions: [...] })` when `apis` is not empty.
  fn permissions_call(
    &mut self,
    member: &'static str,
    origins: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
    apis: &[crate::rust::api_permission::ApiPermission],
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_boolean::TsBoolean>>,
    crate::error::build_error::BuildError,
  > {
    let mut fields = std::vec![("origins", origins.expr().clone())];
    if !apis.is_empty() {
      let spelled = apis
        .iter()
        .map(|api| crate::domain::ts_module::expr::Expr::string(api.spelling()))
        .collect();
      fields.push((
        "permissions",
        crate::domain::ts_module::expr::Expr::array(spelled),
      ));
    }
    let request = crate::domain::ts_module::expr::Expr::object(fields)?;
    self.chrome_call(
      &[crate::domain::ts_module::host_member::PERMISSIONS, member],
      std::option::Option::Some(std::vec![request]),
      origins.refs(),
    )
  }

  /// `chrome.permissions.request({ origins })`: asks the user; resolves to whether they were granted. With API
  /// permissions, `({ origins, permissions: [...] })`: ONE request for both, from the closed `ApiPermission` set.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn permissions_request(
    &mut self,
    origins: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
    apis: &[crate::rust::api_permission::ApiPermission],
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_boolean::TsBoolean>>,
    crate::error::build_error::BuildError,
  > {
    self.permissions_call(
      crate::domain::ts_module::host_member::PERMISSIONS_REQUEST,
      origins,
      apis,
    )
  }

  /// `chrome.permissions.contains({ origins })`: resolves to whether all are granted.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn permissions_contains(
    &mut self,
    origins: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_boolean::TsBoolean>>,
    crate::error::build_error::BuildError,
  > {
    self.permissions_call(
      crate::domain::ts_module::host_member::CONTAINS,
      origins,
      &[],
    )
  }

  /// `chrome.permissions.remove({ origins })`: gives them up; resolves to whether they were removed.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn permissions_remove(
    &mut self,
    origins: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_boolean::TsBoolean>>,
    crate::error::build_error::BuildError,
  > {
    self.permissions_call(crate::domain::ts_module::host_member::REMOVE, origins, &[])
  }
}
