//! `root.querySelectorAll(selectors)`: a static `NodeList` of every element below `root` that matches.
//!
//! `root` is an element or the document. The elements are tested in DOCUMENT ORDER against the selector list
//! (`parse_selector`: tags, attributes, classes, ids, descendant chains and commas), the whole tree being
//! consulted for ancestors as for `querySelector`; the matches are returned as a snapshot (`make_node_list`),
//! so a change to the tree afterwards does not change the list. A selector outside the grammar is a
//! `SyntaxError` naming where, never an empty list. No match is an empty list, not `null`.
//!
//! Revision History
//! - 2026-10-24T21:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `querySelectorAll`.
pub fn query_selector_all(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let root = crate::bind::this_object::this_object(this, "querySelectorAll")?;
  let selector = crate::dom::parse_selector::parse_selector(arguments, context)?;
  let mut found = std::vec::Vec::new();
  for candidate in crate::dom::descendants::descendants(&root, context)? {
    if crate::selector_matches::matches_list(
      &selector,
      &crate::dom::boa_node::BoaNode(candidate.clone()),
      context,
    ) {
      found.push(candidate);
    }
  }
  std::result::Result::Ok(boa_engine::JsValue::from(
    crate::dom::make_node_list::make_node_list(&found, context)?,
  ))
}
