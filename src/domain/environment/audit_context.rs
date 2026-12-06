//! Host contracts in scope during a module audit.
//!
//! Revision History
//! - 2026-11-28T21:17:32Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Resolve declared names at each execution site.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The module's host contracts travel with the walk, including into a crossing's fresh lexical scope.
pub(super) struct AuditContext<'a, P: ?Sized> {
  pub(super) crossings: &'a P,
  pub(super) declarations: &'a [crate::domain::ts_module::decl::ForeignDecl],
}

impl<P: ?Sized> AuditContext<'_, P> {
  pub(super) fn declaration(
    &self,
    name: &str,
  ) -> std::option::Option<&crate::domain::ts_module::decl::ForeignDecl> {
    self
      .declarations
      .iter()
      .find(|decl| decl.name().as_str() == name)
  }

  pub(super) fn is_foreign_property<V: crate::domain::ts_module::vocabulary::Vocabulary>(
    &self,
    object: &crate::domain::ts_module::expr::Expr<V>,
    name: &str,
  ) -> bool {
    matches!(object, crate::domain::ts_module::expr::Expr::Reference(crate::domain::ts_module::reference::Reference::Name(root))
      if matches!(root.as_str(), "globalThis" | "self" | "window" | "frames" | "parent" | "opener" | "top"))
      && self.declaration(name).is_some()
  }

  pub(super) fn foreign(
    &self,
    name: &str,
    environment: crate::domain::environment::target_environment::Environment,
  ) -> std::result::Result<(), super::environment_refusal::EnvironmentRefusal> {
    match self.declaration(name) {
      Some(decl) if decl.available_in(environment) => super::audit::ty(decl.ty(), environment),
      _ => Err(
        super::environment_refusal::EnvironmentRefusal::ForeignGlobal {
          environment,
          name: name.to_owned(),
        },
      ),
    }
  }
}
