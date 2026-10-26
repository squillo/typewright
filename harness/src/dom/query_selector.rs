//! `querySelector(selector)`: the first descendant, in document order, that matches; else `null`.
//!
//! Shared by `document` and elements: both keep their children the same way.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T20:30:00Z @AI(PRD-875-EXT P1): the selector is a comma list (`parse_list`, `matches_list`); a single selector is a list of one.

/// The native `querySelector`.
pub fn query_selector(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let root = crate::dom::this_object::this_object(this, "querySelector")?;
  let selector = crate::dom::parse_selector::parse_selector(arguments, context)?;
  for candidate in crate::dom::descendants::descendants(&root, context)? {
    if crate::selector_matches::matches_list(
      &selector,
      &crate::dom::boa_node::BoaNode(candidate.clone()),
      context,
    ) {
      return std::result::Result::Ok(boa_engine::JsValue::from(candidate));
    }
  }
  std::result::Result::Ok(boa_engine::JsValue::null())
}
