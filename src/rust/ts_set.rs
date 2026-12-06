//! `TsSet<T>`: TypeScript's `Set<T>`, a collection of unique `T`s, and what can be asked of it.
//!
//! A set is declared with `Block::set_of`, an annotated `const` (`new Set()` alone would be `Set<any>`), as a map
//! is. `add`, `has` and `delete` take a `T` only, so the element type is checked where the call is built.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Set<T>`.
#[derive(Debug)]
pub struct TsSet<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for TsSet<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for TsSet<T> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    let value = <T as crate::rust::ty::Ty>::ts_type()?;
    let name = crate::domain::js_literal::js_ident::JsIdent::new(
      crate::domain::ts_module::host_member::SET_CLASS,
    )
    .ok()?;
    let name = crate::domain::ts_module::type_name::TypeName::new(name).ok()?;
    crate::domain::ts_module::generic_type::GenericType::new(name, std::vec![value])
      .ok()
      .map(crate::domain::ts_module::types::TsType::Generic)
  }
}

impl<'s, T: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, TsSet<T>> {
  /// `self.add(value)`: holds `value` and gives the set back.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn add(
    &self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, TsSet<T>>, crate::error::build_error::BuildError>
  {
    self.call_method(
      crate::domain::ts_module::host_member::SET_ADD,
      std::vec![value.expr().clone()],
      value.refs(),
    )
  }

  /// `self.has(value)`: whether the set holds `value`.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn has(
    &self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      crate::domain::ts_module::host_member::REFLECT_HAS,
      std::vec![value.expr().clone()],
      value.refs(),
    )
  }

  /// `self.delete(value)`: takes `value` out and says whether it was there.
  ///
  /// # Errors
  ///
  /// None in practice: the member name is fixed.
  pub fn delete(
    &self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      crate::domain::ts_module::host_member::MAP_DELETE,
      std::vec![value.expr().clone()],
      value.refs(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_set_of_strings_is_spelled_and_its_three_calls_print()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `TsSet<TsString>` spells `Set<string>`; a script declares a set of strings, adds, asks and deletes
    // `'a'`, and prints `new Set()` under the annotation and the three calls by their names.
    // Justification: the annotation is what keeps the set from being `Set<any>`, and a wrong member name calls
    // another method.
    std::assert!(std::matches!(
      <super::TsSet<crate::rust::ts_string::TsString> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Generic(_))
    ));
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let seen = b.set_of::<crate::rust::ts_string::TsString>("seen")?;
        let a = b.string("a");
        let added = seen.add(&a)?;
        b.run(&added)?;
        let held = seen.has(&a)?;
        b.constant("held", &held)?;
        let gone = seen.delete(&a)?;
        b.constant("gone", &gone).map(|_| ())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(&module).ts(),
      "(function () {\n  const seen: Set< string> = new Set();\n  seen.add('a');\n  const held = seen.has('a');\n  const gone = seen.delete('a');\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
