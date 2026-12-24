//! `Made<E>`: an element of marker `E` this script made with `document.createElement` (`Block::build_element`).
//!
//! An element's subtree is not in its type: one found in the page, or cloned from a template, may hold a script that
//! has not run, and that script runs once the element is connected. An element the script built starts empty, and
//! every writer that can give it children is a typed door, so its subtree holds only what those doors admit. That is
//! why the insertion doors admit a `Made<E>`, never a bare `E` (`AdmitsChild`). It is spelled as `E`, and `element`
//! gives the same value as an `E` for `E`'s typed members.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling` and `LOCAL`, the made value's, appended last.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.

/// An element this script built, of marker `E`.
pub struct Made<E>(std::marker::PhantomData<fn() -> E>);

impl<E: crate::rust::ty::Ty> crate::rust::seal::Seal for Made<E> {}

impl<E: crate::rust::ty::Ty> crate::rust::ty::Ty for Made<E> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    E::spelling()
  }

  const LOCAL: bool = E::LOCAL;
}

impl<E: crate::rust::ty::Ty> crate::rust::non_null::NonNull for Made<E> {}

impl<'s, E: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, Made<E>> {
  /// The same element as an `E`, for `E`'s typed members. Nothing is printed: the two are spelled alike.
  pub fn element(&self) -> crate::rust::ex::Ex<'s, E> {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}

#[diagnostic::do_not_recommend]
impl<E: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for Made<E> {
  type Reach = <E as crate::rust::ambient::Ambient>::Reach;
}
