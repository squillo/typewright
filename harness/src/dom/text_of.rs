//! `text_of`: the text of `node` as `textContent` reads it: the data of every text node at or below it, in tree
//! order, concatenated.
//!
//! A text node's text is its data. An element's or fragment's is the text of its descendants only (an
//! element's own attributes are not text). The document has no text content (`null`), which the getter handles
//! before calling this.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The concatenated text of `node` and everything below it.
pub fn text_of(
  node: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::string::String> {
  let mut text = std::string::String::new();
  let mut stack = std::vec![node.clone()];
  while let std::option::Option::Some(current) = stack.pop() {
    if let std::option::Option::Some(data) =
      crate::bind::hidden::get_string(&current, "__text", context)
    {
      text.push_str(&data);
      continue;
    }
    for child in crate::dom::children_of::children_of(&current, context)?
      .into_iter()
      .rev()
    {
      stack.push(child);
    }
  }
  std::result::Result::Ok(text)
}
