//! `ShadowHost`: a `div` this script built with a closed shadow root attached (`Block::shadow_host`).
//!
//! An element found in the page, or one built and then given a root by some other call, may already hold a shadow
//! root, and `attachShadow` throws on a second one. A shadow host is made in one call, with its root, from a fresh
//! `div`, so the attach cannot throw, and the page cannot reach into the root, which is closed. It is the one
//! element `Block::mount_on_root` puts under `document.documentElement`, where the HTML content model admits only
//! `head` and `body`: what it shows lives in its root, which the page's own markup and selectors cannot touch. It
//! is spelled `HTMLDivElement`, and `element` gives the same value as one for the div's typed members. Each impl is
//! `do_not_recommend`, so a refusal elsewhere never lists it among the types that would do.
//!
//! Revision History
//! - 2026-12-27T23:10:26Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): NEW.

/// A `div` this script built, with a closed shadow root attached.
pub enum ShadowHost {}

#[diagnostic::do_not_recommend]
impl crate::rust::seal::Seal for ShadowHost {}

#[diagnostic::do_not_recommend]
impl crate::rust::ty::Ty for ShadowHost {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    <crate::rust::dom::html::html_div_element::HtmlDivElement as crate::rust::ty::Ty>::spelling()
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::non_null::NonNull for ShadowHost {}

impl<'s> crate::rust::ex::Ex<'s, ShadowHost> {
  /// The same element as an `HtmlDivElement`, for the div's typed members. Nothing is printed: the two are spelled
  /// alike.
  pub fn element(
    &self,
  ) -> crate::rust::ex::Ex<'s, crate::rust::dom::html::html_div_element::HtmlDivElement> {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for ShadowHost {
  type Reach =
    <crate::rust::dom::html::html_div_element::HtmlDivElement as crate::rust::ambient::Ambient>::Reach;
}
