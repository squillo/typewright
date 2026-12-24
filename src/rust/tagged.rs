//! `Tagged<K>`: an `HTMLElement` whose `localName` was checked, when the script ran, to be the tag `K`
//! (`Block::guard_tag`).
//!
//! lib.dom.d.ts types a found `section` as a plain `HTMLElement`, which has no content model: the same type covers
//! `noscript`. A `Tagged<K>` of a `FlowTag` has the flow model (`ParentModel`), so the node doors take it as a
//! parent. It is spelled `HTMLElement`, and `element` gives the same value as an `HtmlElement` for its typed
//! members. Made only by `guard_tag`.
//!
//! Revision History
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`: `HtmlElement`'s.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `DomOnly` for every tag, since it is spelled `HTMLElement`, which lib.webworker.d.ts does not declare.

/// An `HTMLElement` checked to be of the tag `K`.
pub struct Tagged<K>(std::marker::PhantomData<fn() -> K>);

impl<K: crate::rust::tag_name::TagName + 'static> crate::rust::seal::Seal for Tagged<K> {}

impl<K: crate::rust::tag_name::TagName + 'static> crate::rust::ty::Ty for Tagged<K> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    <crate::rust::html_element::HtmlElement as crate::rust::ty::Ty>::spelling()
  }
}

impl<K: crate::rust::tag_name::TagName + 'static> crate::rust::non_null::NonNull for Tagged<K> {}

impl<'s, K: crate::rust::tag_name::TagName + 'static> crate::rust::ex::Ex<'s, Tagged<K>> {
  /// The same element as an `HtmlElement`. Nothing is printed: the two are spelled alike.
  pub fn element(&self) -> crate::rust::ex::Ex<'s, crate::rust::html_element::HtmlElement> {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}

#[diagnostic::do_not_recommend]
impl<K: crate::rust::tag_name::TagName + 'static> crate::rust::ambient::Ambient for Tagged<K> {
  type Reach = crate::rust::dom_only::DomOnly;
}
