//! `sibling_of`: the node `delta` places after `node` among its parent's children (`-1` is the one before).
//!
//! `None` when the node has no parent or runs off either end. Siblings are ALL child nodes, text included, as
//! `nextSibling` and `previousSibling` are in a browser: that is the whole reason the host has text nodes.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T22:40:00Z @AI(typewright-v1 P1): the "before the start" case is `usize::try_from` failing, not a separate comparison (the old `if wanted < 0` was dead: `-1 as usize` is out of range and `get` answers `None` anyway, so no test could tell the branch apart from its absence: found by review while writing the tree mutants, as an equivalent mutant).
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The sibling `delta` away from `node`, or `None`.
pub fn sibling_of(
  node: &boa_engine::JsObject,
  delta: isize,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::option::Option<boa_engine::JsObject>> {
  let parent = match crate::bind::hidden::get_object(node, "__parent", context) {
    std::option::Option::Some(parent) => parent,
    std::option::Option::None => return std::result::Result::Ok(std::option::Option::None),
  };
  let siblings = crate::dom::children_of::children_of(&parent, context)?;
  let here = match siblings.iter().position(|child| child == node) {
    std::option::Option::Some(here) => here as isize,
    std::option::Option::None => return std::result::Result::Ok(std::option::Option::None),
  };
  std::result::Result::Ok(
    usize::try_from(here + delta)
      .ok()
      .and_then(|at| siblings.get(at))
      .cloned(),
  )
}
