//! `TsSet<T>`: TypeScript's `Set<T>`, a collection of unique `T`s, and what can be asked of it.
//!
//! A set is declared with `Block::set_of`, an annotated `const` (`new Set()` alone would be `Set<any>`), as a map
//! is. `add`, `has` and `delete` take a `T` only, so the element type is checked where the call is built.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `Set<T>` of the value's spelling with the declarations it names, and `LOCAL`, the value's, appended last; `ts_type` is made from it.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// `Set<T>`.
#[derive(Debug)]
pub struct TsSet<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for TsSet<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for TsSet<T> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    <T as crate::rust::ty::Ty>::spelling()?.try_map(|value| {
      let name = crate::domain::js_literal::js_ident::JsIdent::new(
        crate::domain::ts_module::host_member::SET_CLASS,
      )?;
      let name = crate::domain::ts_module::type_name::TypeName::new(name)?;
      std::result::Result::Ok(crate::domain::ts_module::types::TsType::Generic(
        crate::domain::ts_module::generic_type::GenericType::new(name, std::vec![value])?,
      ))
    })
  }

  const LOCAL: bool = <T as crate::rust::ty::Ty>::LOCAL;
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

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for TsSet<T> {
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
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
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const seen: Set< string> = new Set();\n  seen.add('a');\n  const held = seen.has('a');\n  const gone = seen.delete('a');\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
