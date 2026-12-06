//! `live_list_items`: what a live `NodeList` of `getElementsByName` holds at the moment it is read.
//!
//! The list keeps the name it was made for in a hidden slot of its proxy's target (`__name`), and every read
//! recomputes its items from the document: each element of the document's tree, in tree order, whose `name`
//! attribute is exactly that name. So an element given the name after the call is in the list, and one renamed or
//! removed after it is gone, as in a browser; a detached element is never in it. The empty name matches an element
//! whose `name` attribute is empty, and never one without the attribute.
//!
//! Revision History
//! - 2026-12-01T18:25:29Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The items of the live list whose proxy target is `target`, in tree order; a target with no name is an "Illegal
/// invocation" `TypeError`.
pub fn live_list_items(
  target: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<boa_engine::JsObject>> {
  let name = crate::bind::hidden::get_string(target, "__name", context)
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let document = crate::dom::protos::entry("document", context)?;
  let mut found = std::vec::Vec::new();
  for candidate in crate::dom::descendants::descendants(&document, context)? {
    let named =
      crate::dom::read_attribute::read_attribute(&candidate, "name", "getElementsByName", context)?;
    if named.as_deref() == std::option::Option::Some(name.as_str()) {
      found.push(candidate);
    }
  }
  std::result::Result::Ok(found)
}
