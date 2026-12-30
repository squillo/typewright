//! `TsMap<T>`: TypeScript's `Map<string, T>`, a map from any string to a `T`, and what can be asked of it.
//!
//! This is the open-ended half of the owner's write contract ("All three"): a key that comes from outside, with no set
//! known in advance, goes in a typed map, never a plain object. A map holds its entries apart from its prototype,
//! so `set` is safe for every key, `__proto__` and `constructor` included, and `get` of an absent key is
//! `undefined` without a guard of its own. A map is declared with `Block::map`, an annotated `const` (the owner's
//! ruling "Annotated const", which covers records and maps): `new Map()` alone would be `Map<any, any>`.
//!
//! `get` is typed `T | undefined` (`OrUndefined<T>`) and so needs `Block::guard_defined` before use; `set`
//! gives the map back, as TypeScript's does, and is run as a statement (`Block::run`); `delete` takes a key out and
//! answers, as a `boolean`, whether it was there. A map is not `NonNull`:
//! nothing holds one in a `Nullable` or an `OrUndefined`, so the impl waits for a use and the owner's word, as
//! `TsArray`'s did.
//!
//! Revision History
//! - 2026-11-19T02:26:37Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Annotated const" (the map card)): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-26T13:38:59Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Make it NonNull"): docs only: `TsArray` is `NonNull` now, so the reason a map is not is stated on its own.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `Map<string, T>` of the value's spelling with the declarations it names, and `LOCAL`, the value's, appended last; `ts_type` is made from it; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins the map of `EventTarget` in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): `set`'s value is a `&dyn Given<'s, T>`, so a bare `null` is held in a map of `P | null`; a value of exactly `T` passes as before and the printed call is unchanged.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.
//! - 2026-12-30T07:01:04Z @AI(typewright-v1 0.2.0 Phase D step (b), Map.delete, on the owner's ruling "Check in place (Recommended)"): `delete`, appended to the first `Ex` block: `self.delete(key)`, a `boolean`, as `Map.delete`; with a test appended last.

/// `Map<string, T>`.
#[derive(Debug)]
pub struct TsMap<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for TsMap<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for TsMap<T> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    <T as crate::rust::ty::Ty>::spelling()?.try_map(|value| {
      let name = crate::domain::js_literal::js_ident::JsIdent::new("Map")?;
      let name = crate::domain::ts_module::type_name::TypeName::new(name)?;
      std::result::Result::Ok(crate::domain::ts_module::types::TsType::Generic(
        crate::domain::ts_module::generic_type::GenericType::new(
          name,
          std::vec![crate::domain::ts_module::types::TsType::String, value],
        )?,
      ))
    })
  }

  const LOCAL: bool = <T as crate::rust::ty::Ty>::LOCAL;
}

impl<'s, T: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, TsMap<T>> {
  /// `self.has(key)`.
  pub fn has(
    &self,
    key: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("has", std::vec![key.expr().clone()], key.refs())
  }

  /// `self.set(key, value)`: holds `value` at `key`, whatever the key, and gives the map back. `value` is given
  /// where a value of the map is wanted (`Given`): one, or a bare `null` where the map holds `P | null`.
  pub fn set(
    &self,
    key: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    value: &dyn crate::rust::given::Given<'s, T>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, TsMap<T>>, crate::error::build_error::BuildError>
  {
    self.call_method(
      "set",
      std::vec![key.expr().clone(), value.expr().clone()],
      &[key.refs(), value.refs()].concat(),
    )
  }
  pub fn delete(
    &self,
    key: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("delete", std::vec![key.expr().clone()], key.refs())
  }
}

impl<'s, T: crate::rust::non_null::NonNull> crate::rust::ex::Ex<'s, TsMap<T>> {
  /// `self.get(key)`: the value at `key`, or `undefined` when the map holds none.
  pub fn get(
    &self,
    key: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::or_undefined::OrUndefined<T>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("get", std::vec![key.expr().clone()], key.refs())
  }
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for TsMap<T> {
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_map_spells_map_of_string_and_its_value_type() {
    // Test: `TsMap<TsNumber>` spells the generic `Map<string, number>`, and `TsMap<EventTarget>` is spelled from
    // `EventTarget`'s spelling.
    // Justification: the map's annotated `const` is derived from here; the key type is always `string`, and every
    // value is spelled (the owner's ruling "Spell all (Recommended)"), never guessed.
    let spelled =
      <super::TsMap<crate::rust::ts_number::TsNumber> as crate::rust::ty::Ty>::ts_type();
    let expected = crate::domain::js_literal::js_ident::JsIdent::new("Map")
      .ok()
      .and_then(|name| crate::domain::ts_module::type_name::TypeName::new(name).ok())
      .and_then(|name| {
        crate::domain::ts_module::generic_type::GenericType::new(
          name,
          std::vec![
            crate::domain::ts_module::types::TsType::String,
            crate::domain::ts_module::types::TsType::Number,
          ],
        )
        .ok()
      })
      .map(crate::domain::ts_module::types::TsType::Generic);
    std::assert!(expected.is_some());
    std::assert_eq!(spelled, expected);
    std::assert_eq!(
      <super::TsMap<crate::rust::event_target::EventTarget> as crate::rust::ty::Ty>::ts_type(),
      expected.map(|_| {
        crate::domain::ts_module::types::TsType::Generic(
          crate::domain::ts_module::generic_type::GenericType::new(
            crate::domain::ts_module::type_name::TypeName::new(
              crate::domain::js_literal::js_ident::JsIdent::fixed("Map"),
            )
            .expect("`Map` is a type name"),
            std::vec![
              crate::domain::ts_module::types::TsType::String,
              crate::domain::ts_module::types::TsType::Dom(
                crate::domain::ts_module::dom_interface::DomInterface::Lib(
                  crate::domain::ts_module::lib_class::LibClass::EventTarget,
                ),
              ),
            ],
          )
          .expect("two arguments"),
        )
      })
    );
  }
  #[test]
  fn delete_takes_a_key_out_and_answers_whether_it_was_there()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `delete` of a declared key on a map of numbers prints `scores.delete(key)`, held as a `boolean`, and
    // reads the map and then the key.
    // Justification: a deletion read after the key's scope closed must be refused where it is used, and one that
    // called another method would leave the entry in place or answer a question not asked.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let scores = b.map::<crate::rust::ts_number::TsNumber>("scores")?;
        let key = b.constant("key", &b.string("a"))?;
        let removed = scores.delete(&key)?;
        std::assert_eq!(removed.refs(), [scores.refs(), key.refs()].concat());
        let removed: crate::rust::ex::Ex<'_, crate::rust::ts_boolean::TsBoolean> = removed;
        b.constant("removed", &removed)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const scores: Map< string, number> = new Map();\n  const key = 'a';\n  const removed = scores.delete(key);\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
