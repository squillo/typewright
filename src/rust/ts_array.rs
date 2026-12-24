//! `TsArray<T>`: TypeScript's `T[]`, and what can be asked of it.
//!
//! An array is built with `Block::array`, from at least one element of type `T`. An empty literal is not offered:
//! the typed layer never annotates a `const`, and TypeScript infers nothing useful for `const a = [];`.
//!
//! An element is read by a run-time index, `a[i]` with `i` a `number`, which is how the owner's ruling "Typed index +
//! Trusted Types" puts a run-time key in the typed layer. The read's type is `T | undefined` (`OrUndefined<T>`):
//! the index may be past the end, negative or fractional, so the value may be absent, which is what TypeScript
//! says under `noUncheckedIndexedAccess`. Using the element needs `Block::guard_defined` first. Writing through an
//! index is not offered here; the owner ruled that an array write goes only to a checked slot (`Block::if_slot`), and
//! that an array grows by `push` only.
//!
//! The index reads an element only when `T` is never null (`NonNull`), so `T | null | undefined` has no spelling
//! and a guard always gives back a plain `T`.
//!
//! An array is `NonNull` (the owner's ruling "Make it NonNull"), so lib.dom's `T[] | null` is `Nullable<TsArray<T>>`, an
//! absent one is `OrUndefined<TsArray<T>>`, and an array of arrays can be indexed.
//!
//! A `TsArray<T>` extends `TsReadonlyArray<T>` (`ts_readonly_array`), so it passes where a readonly array of exactly
//! `T` is wanted. Its element is exact (the owner's ruling "Exact element only"): a `TsArray<HTMLElement>` does not pass
//! where `Element[]` is wanted, as TypeScript's covariant `T[]` would let it, since a `push` through the wider type
//! would put a non-`HTMLElement` in it.
//!
//! Revision History
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index, on the owner's ruling "Typed index + Trusted Types"): NEW.
//! - 2026-11-19T02:34:36Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Write only; reads guarded"): `push`, the one way an array grows; a write to an element goes through a checked slot (`slot`).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-23T17:50:47Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Annotate the const"): an array widens when its element does.
//! - 2026-11-26T13:38:59Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): `NonNull`, and `Extends<TsReadonlyArray<T>>`, appended last; the doc that waited for the first now says what both give; a test, appended last.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-27T23:15:12Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: the code span `Extends<TsReadonlyArray<T>>` is whole again; the line before split it in two, which rustdoc read as an unclosed HTML tag.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `T[]` of the element's spelling with the declarations it names, and `LOCAL`, the element's, appended last; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins the array of `EventTarget` in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): `push`'s value is a `&dyn Given<'s, T>`, so a bare `null` is pushed onto a `(P | null)[]`; an element of exactly `T` passes as before and the printed call is unchanged.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.

/// `T[]`.
#[derive(Debug)]
pub struct TsArray<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for TsArray<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for TsArray<T> {
  fn widens() -> bool {
    <T as crate::rust::ty::Ty>::widens()
  }

  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(
      <T as crate::rust::ty::Ty>::spelling()?.map(crate::domain::ts_module::types::TsType::array),
    )
  }

  const LOCAL: bool = <T as crate::rust::ty::Ty>::LOCAL;
}

impl<'s, T: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, TsArray<T>> {
  /// `self.push(value)`: appends `value` and gives the new length, the one way an array grows. `value` is given
  /// where an element is wanted (`Given`): an element, or a bare `null` where the element is `P | null`.
  pub fn push(
    &self,
    value: &dyn crate::rust::given::Given<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("push", std::vec![value.expr().clone()], value.refs())
  }
}

impl<'s, T: crate::rust::non_null::NonNull> crate::rust::ex::Ex<'s, TsArray<T>> {
  /// `self[index]`: the element at `index`, or `undefined` when there is none.
  pub fn index(
    &self,
    index: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::or_undefined::OrUndefined<T>> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::index(
        self.expr().clone(),
        crate::domain::ts_module::index_key::IndexKey::computed(index.expr().clone()),
      ),
      [self.refs(), index.refs()].concat(),
    )
  }
}

impl<T: crate::rust::ty::Ty> crate::rust::non_null::NonNull for TsArray<T> {}

impl<T: crate::rust::ty::Ty>
  crate::rust::extends::Extends<crate::rust::ts_readonly_array::TsReadonlyArray<T>> for TsArray<T>
{
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for TsArray<T> {
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_array_spells_its_element_type_with_brackets() {
    // Test: `TsArray<Element>` spells `Element[]`, and `TsArray<EventTarget>` `EventTarget[]`.
    // Justification: an annotation is derived from here; every element is spelled (the owner's ruling "Spell all
    // (Recommended)"), never guessed.
    std::assert_eq!(
      <super::TsArray<crate::rust::element::Element> as crate::rust::ty::Ty>::ts_type(),
      <crate::rust::element::Element as crate::rust::ty::Ty>::ts_type()
        .map(crate::domain::ts_module::types::TsType::array)
    );
    std::assert!(
      <super::TsArray<crate::rust::element::Element> as crate::rust::ty::Ty>::ts_type().is_some()
    );
    std::assert_eq!(
      <super::TsArray<crate::rust::event_target::EventTarget> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::array(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Lib(
            crate::domain::ts_module::lib_class::LibClass::EventTarget,
          ),
        )
      ))
    );
  }

  #[test]
  fn a_nullable_or_absent_array_spells_its_union() {
    // Test: `Nullable<TsArray<string>>` spells `string[] | null` and `OrUndefined<TsArray<string>>` spells
    // `string[] | undefined`.
    // Justification: an array is `NonNull` (the owner's ruling "Make it NonNull"), so lib.dom's `T[] | null` members
    // have a type; the spelling is what their annotations print.
    let strings = crate::domain::ts_module::types::TsType::array(
      crate::domain::ts_module::types::TsType::String,
    );
    std::assert_eq!(
      <crate::rust::nullable::Nullable<super::TsArray<crate::rust::ts_string::TsString>> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(strings.clone().or_null())
    );
    std::assert_eq!(
      <crate::rust::or_undefined::OrUndefined<super::TsArray<crate::rust::ts_string::TsString>> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        strings,
        crate::domain::ts_module::types::TsType::Undefined
      ))
    );
  }
}
