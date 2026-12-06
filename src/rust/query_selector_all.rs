//! A tag-keyed query on the document.
//!
//! Revision History
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:22:23Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Keep tag-keyed queries off the hand Document marker.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// Select all elements matching a known tag.
  ///
  /// # Errors
  /// Returns the member-name validation error if the library declaration changes.
  pub fn query_selector_all<K: crate::rust::tag_key::TagKey>(
    &self,
    document: &crate::rust::ex::Ex<'s, crate::rust::document::Document>,
    _tag: K,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::node_list_of::NodeListOf<K::Element>>,
    crate::error::build_error::BuildError,
  >
  where
    K::Element: crate::rust::extends::Extends<crate::rust::dom::core::node::Node>,
  {
    document.call_method(
      "querySelectorAll",
      vec![crate::domain::ts_module::expr::Expr::string(K::NAME)],
      &[],
    )
  }
}
