//! `TsArray<T>`: TypeScript's `T[]`, and what can be asked of it.
//!
//! An array is built with `Block::array`, from at least one element of type `T`. An empty literal is not offered:
//! the typed layer never annotates a `const`, and TypeScript infers nothing useful for `const a = [];`.
//!
//! An element is read by a run-time index, `a[i]` with `i` a `number`, which is how Scott's ruling "Typed index +
//! Trusted Types" puts a run-time key in the typed layer. The read's type is `T | undefined` (`OrUndefined<T>`):
//! the index may be past the end, negative or fractional, so the value may be absent, which is what TypeScript
//! says under `noUncheckedIndexedAccess`. Using the element needs `Block::guard_defined` first. Writing through an
//! index is not offered here; Scott ruled that an array write goes only to a checked slot (`Block::if_slot`), and
//! that an array grows by `push` only.
//!
//! The index reads an element only when `T` is never null (`NonNull`), so `T | null | undefined` has no spelling
//! and a guard always gives back a plain `T`.
//!
//! An array is not itself `NonNull` yet, so it cannot be held in a `Nullable` or an `OrUndefined`, and an array of
//! arrays cannot be indexed. Nothing needs either today. Adding the impl would change the compile-fail suite's
//! pinned rustc diagnostics (the list of `NonNull` implementors), so it waits for a use and Scott's word.
//!
//! Revision History
//! - 2026-11-18T21:50:53Z @AI(PRD-875-EXT TW-11, typed index, on Scott's ruling "Typed index + Trusted Types"): NEW.
//! - 2026-11-19T02:34:36Z @AI(PRD-875-EXT TW-11, write contract, on Scott's rulings "All three" and "Write only; reads guarded"): `push`, the one way an array grows; a write to an element goes through a checked slot (`slot`).
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-23T17:50:47Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's ruling "Annotate the const"): an array widens when its element does.

/// `T[]`.
#[derive(Debug)]
pub struct TsArray<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for TsArray<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for TsArray<T> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    <T as crate::rust::ty::Ty>::ts_type().map(crate::domain::ts_module::types::TsType::array)
  }

  fn widens() -> bool {
    <T as crate::rust::ty::Ty>::widens()
  }
}

impl<'s, T: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, TsArray<T>> {
  /// `self.push(value)`: appends `value` and gives the new length, the one way an array grows.
  pub fn push(
    &self,
    value: &crate::rust::ex::Ex<'s, T>,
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

#[cfg(test)]
mod tests {
  #[test]
  fn an_array_spells_its_element_type_with_brackets() {
    // Test: `TsArray<Element>` spells `Element[]`, and an array of a type with no spelling spells nothing.
    // Justification: an annotation is derived from here; an array of an unspelled element must stay unannotatable,
    // never print a guess.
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
      std::option::Option::None
    );
  }
}
