//! `Made<E>`: an element of marker `E` this script made with `document.createElement` (`Block::build_element`).
//!
//! An element's subtree is not in its type: one found in the page, or cloned from a template, may hold a script that
//! has not run, and that script runs once the element is connected. An element the script built starts empty, and
//! every writer that can give it children is a typed door, so its subtree holds only what those doors admit. That is
//! why the insertion doors admit a `Made<E>`, never a bare `E` (`AdmitsChild`). It is spelled as `E`, and `element`
//! gives the same value as an `E` for `E`'s typed members.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(PRD-875-EXT 15-r3-elements, on Scott's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.

/// An element this script built, of marker `E`.
pub struct Made<E>(std::marker::PhantomData<fn() -> E>);

impl<E: crate::rust::ty::Ty> crate::rust::seal::Seal for Made<E> {}

impl<E: crate::rust::ty::Ty> crate::rust::ty::Ty for Made<E> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    E::ts_type()
  }
}

impl<E: crate::rust::ty::Ty> crate::rust::non_null::NonNull for Made<E> {}

impl<'s, E: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, Made<E>> {
  /// The same element as an `E`, for `E`'s typed members. Nothing is printed: the two are spelled alike.
  pub fn element(&self) -> crate::rust::ex::Ex<'s, E> {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}
