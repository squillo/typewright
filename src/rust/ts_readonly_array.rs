//! `TsReadonlyArray<T>`: TypeScript's `readonly T[]` (lib.dom's `ReadonlyArray<T>`), an array the program reads but
//! does not change.
//!
//! the owner's ruling "New `TsReadonlyArray<T>`": lib.dom gives and takes readonly arrays (`ariaControlsElements`,
//! `navigator.languages`, a `Cache`'s `keys()`), and a readonly array is its own type, printed `readonly T[]`. It has
//! the index read and nothing that writes: no `push`, no checked slot, and no builder. A value of it comes from a DOM
//! read; a `TsArray<T>` extends it (`ts_array`), so a mutable array of exactly `T` passes where a readonly one is
//! wanted, and never the other way.
//!
//! An element is read by a run-time index, `a[i]`, and the read is `T | undefined` (`OrUndefined<T>`), as
//! `TsArray`'s is; using the element needs `Block::guard_defined` first. The index reads only when `T` is never null
//! (`NonNull`).
//!
//! It never widens: no literal of it can be built, so `Block::constant` never annotates one.
//!
//! Revision History
//! - 2026-11-26T13:38:59Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): NEW.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `readonly T[]` of the element's spelling with the declarations it names, and `LOCAL`, the element's, appended last; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins the readonly array of `EventTarget` in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.

/// `readonly T[]`.
#[derive(Debug)]
pub struct TsReadonlyArray<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for TsReadonlyArray<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for TsReadonlyArray<T> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(
      <T as crate::rust::ty::Ty>::spelling()?
        .map(crate::domain::ts_module::types::TsType::readonly_array),
    )
  }

  const LOCAL: bool = <T as crate::rust::ty::Ty>::LOCAL;
}

impl<T: crate::rust::ty::Ty> crate::rust::non_null::NonNull for TsReadonlyArray<T> {}

impl<'s, T: crate::rust::non_null::NonNull> crate::rust::ex::Ex<'s, TsReadonlyArray<T>> {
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

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for TsReadonlyArray<T> {
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_readonly_array_spells_readonly_and_its_element_type_with_brackets() {
    // Test: `TsReadonlyArray<Element>` spells `readonly Element[]`, never `Element[]`, and
    // `TsReadonlyArray<EventTarget>` `readonly EventTarget[]`.
    // Justification: an annotation is derived from here; `Element[]` would let a script push to an array lib.dom
    // gives as readonly, and every element is spelled (the owner's ruling "Spell all (Recommended)"), never guessed.
    let element = <crate::rust::element::Element as crate::rust::ty::Ty>::ts_type()
      .expect("an element has a spelling");
    std::assert_eq!(
      <super::TsReadonlyArray<crate::rust::element::Element> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::readonly_array(
        element
      ))
    );
    std::assert_eq!(
      <super::TsReadonlyArray<crate::rust::event_target::EventTarget> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::readonly_array(
        crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Lib(
          crate::domain::ts_module::lib_class::LibClass::EventTarget,
        ),
      )
      ))
    );
  }
}
