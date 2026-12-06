//! `HookWrites<'s, C>`: the entries one `Block::export_hooks` writes into the hook object of contract `C`.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The writes of one `export_hooks`, in order.
pub struct HookWrites<'s, C> {
  writes: std::vec::Vec<(&'static str, crate::domain::ts_module::expr::Expr)>,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  contract: std::marker::PhantomData<fn() -> C>,
}

impl<'s, C: crate::rust::hook_contract::HookContract> HookWrites<'s, C> {
  /// No writes yet; only `Block::export_hooks` calls this.
  pub(crate) fn new() -> HookWrites<'s, C> {
    HookWrites {
      writes: std::vec::Vec::new(),
      refs: std::vec::Vec::new(),
      brand: std::marker::PhantomData,
      contract: std::marker::PhantomData,
    }
  }

  /// Writes `value`, a function of the entry's own marker, under the entry's name. A function marker is the only
  /// value an entry takes: data is not one.
  ///
  /// # Errors
  ///
  /// `HookName` when the entry's name is not a plain identifier, or is `__proto__`, `constructor` or `prototype`.
  pub fn set<E: crate::rust::hook_entry::HookEntry<Contract = C>>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, E::Signature>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    HookWrites::<'s, C>::checked(E::NAME)?;
    self.writes.push((E::NAME, value.expr().clone()));
    self.refs.extend(value.refs().iter().cloned());
    std::result::Result::Ok(())
  }

  /// `name`, refused unless it is a plain identifier other than `__proto__`, `constructor` or `prototype`.
  pub(crate) fn checked(
    name: &'static str,
  ) -> std::result::Result<&'static str, crate::error::build_error::BuildError> {
    let refused = || crate::error::build_error::BuildError::HookName {
      name: std::string::String::from(name),
    };
    if ["__proto__", "constructor", "prototype"].contains(&name) {
      return std::result::Result::Err(refused());
    }
    crate::domain::js_literal::js_ident::JsIdent::new(name).map_err(|_| refused())?;
    std::result::Result::Ok(name)
  }

  /// The writes and the declarations they read; only `Block::export_hooks` calls this.
  pub(crate) fn into_parts(
    self,
  ) -> (
    std::vec::Vec<(&'static str, crate::domain::ts_module::expr::Expr)>,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) {
    (self.writes, self.refs)
  }
}

#[cfg(test)]
mod tests {
  /// A contract whose global reaches the prototype.
  struct Proto;

  impl crate::rust::hook_contract::HookContract for Proto {
    const GLOBAL: &'static str = "__proto__";
  }

  #[test]
  fn a_name_that_reaches_a_prototype_or_is_no_identifier_is_refused() {
    // Test: `__proto__`, `constructor`, `prototype`, `on-x` and the empty name are each `HookName`; `onReady` passes;
    // and `export_hooks` of a contract whose global is `__proto__` is refused before anything is written.
    // Justification: a write under one of the three would reach an object's prototype rather than a property of its
    // own, and a name that is no identifier is not a plain property a harness reads by name.
    for name in ["__proto__", "constructor", "prototype", "on-x", ""] {
      std::assert!(
        std::matches!(
          super::HookWrites::<'_, Proto>::checked(name),
          std::result::Result::Err(crate::error::build_error::BuildError::HookName { .. })
        ),
        "{name}"
      );
    }
    std::assert!(std::matches!(
      super::HookWrites::<'_, Proto>::checked("onReady"),
      std::result::Result::Ok("onReady")
    ));
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
      |b| b.export_hooks::<Proto, _>(|_| std::result::Result::Ok(())),
    );
    std::assert!(std::matches!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::HookName { name }) if name == "__proto__"
    ));
  }
}
