//! `WeakSet<T>`: the ES built-in `WeakSet` (lib.es2015.collection.d.ts), a set that holds its objects weakly.
//!
//! A weak set marks objects without keeping them alive: when nothing else holds an object, it leaves the set. It can
//! hold only objects, so `T` is a `WeakKey`, the lib's `T extends WeakKey` (the owner's ruling "Sealed WeakKey trait
//! (Recommended)"). It is spelled `WeakSet<T>` of its element's spelling, declared with `Block::weak_set_of`, an
//! annotated `const` as a map or a set is, and offers `add`, `has` and `delete`. It is not `NonNull`, as `TsSet` is
//! not: nothing holds one in a `Nullable` or an `OrUndefined`. Its reach is its element's. dom-gen's ES agreement
//! check proves its spelling, its bound, its reach and its three members against the vendored lib.
//!
//! Revision History
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): NEW.

/// `WeakSet<T>`.
#[derive(Debug)]
pub struct WeakSet<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::weak_key::WeakKey> crate::rust::seal::Seal for WeakSet<T> {}

impl<T: crate::rust::weak_key::WeakKey> crate::rust::ty::Ty for WeakSet<T> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    <T as crate::rust::ty::Ty>::spelling()?.try_map(|value| {
      let name = crate::domain::js_literal::js_ident::JsIdent::new("WeakSet")?;
      let name = crate::domain::ts_module::type_name::TypeName::new(name)?;
      std::result::Result::Ok(crate::domain::ts_module::types::TsType::Generic(
        crate::domain::ts_module::generic_type::GenericType::new(name, std::vec![value])?,
      ))
    })
  }
  const LOCAL: bool = <T as crate::rust::ty::Ty>::LOCAL;
}

impl<'s, T: crate::rust::weak_key::WeakKey> crate::rust::ex::Ex<'s, WeakSet<T>> {
  /// `self.add(value)`: marks `value`, giving the set back, as the lib's `add` returns `this`; run it as a statement.
  ///
  /// # Errors
  ///
  /// None of its own; a `Result` like every member call.
  pub fn add(
    &self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, WeakSet<T>>, crate::error::build_error::BuildError>
  {
    self.call_method("add", std::vec![value.expr().clone()], value.refs())
  }

  /// `self.has(value)`: whether `value` is marked, a `boolean`.
  ///
  /// # Errors
  ///
  /// None of its own; a `Result` like every member call.
  pub fn has(
    &self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("has", std::vec![value.expr().clone()], value.refs())
  }

  /// `self.delete(value)`: unmarks `value`, answering, as a `boolean`, whether it was marked.
  ///
  /// # Errors
  ///
  /// None of its own; a `Result` like every member call.
  pub fn delete(
    &self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("delete", std::vec![value.expr().clone()], value.refs())
  }
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::weak_key::WeakKey + crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for WeakSet<T>
{
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_weak_set_of_ports_marks_tests_and_unmarks_a_port()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a weak set of ports, with a port added, asked about and deleted, prints `ports.add(port)`,
    // `ports.has(port)` and `ports.delete(port)`, each reading the set and then the port.
    // Justification: each member is the lib's of the same name on `WeakSet<chrome.runtime.Port>`; a call of
    // another, or one that dropped the port's reads, would mark, ask or unmark something not asked for, or read a
    // name out of scope.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let ports = b.weak_set_of::<crate::rust::runtime_port::RuntimePort>("ports")?;
        let opened = b.runtime_connect(&b.string("p"))?;
        let port = b.constant("port", &opened)?;
        let added = ports.add(&port)?;
        std::assert_eq!(added.refs(), [ports.refs(), port.refs()].concat());
        b.run(&added)?;
        let known = ports.has(&port)?;
        std::assert_eq!(known.refs(), [ports.refs(), port.refs()].concat());
        b.constant("known", &known)?;
        let removed = ports.delete(&port)?;
        std::assert_eq!(removed.refs(), [ports.refs(), port.refs()].concat());
        b.constant("removed", &removed)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const ports: WeakSet< chrome.runtime.Port> = new WeakSet();\n  const port = chrome.runtime.connect({ name: 'p' });\n  ports.add(port);\n  const known = ports.has(port);\n  const removed = ports.delete(port);\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
