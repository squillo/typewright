//! `document.getElementById(id)`: the first element in the document, in tree order, whose `id` is `id`.
//!
//! Only the document's own tree is searched, so a detached element is never found. The empty id matches
//! nothing (an element with `id=""` has no id), and no match is `null`. The method lives on the document
//! alone: an element has `querySelector` but no `getElementById`, and a receiver that is not the document is
//! a `TypeError`.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-06T02:51:51Z @AI(typewright-v1 D0): data contracts. The host member names this file installs or reports are the library's `host_member` consts, not string literals.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `getElementById`.
pub fn get_element_by_id(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let receiver = crate::bind::this_object::this_object(
    this,
    typewright::domain::ts_module::host_member::GET_ELEMENT_BY_ID,
  )?;
  let document = crate::dom::protos::entry("document", context)?;
  if receiver != document {
    return std::result::Result::Err(crate::host::type_error::type_error("Illegal invocation"));
  }
  let id = crate::host::required_string::required_string(
    arguments,
    0,
    1,
    "Document",
    typewright::domain::ts_module::host_member::GET_ELEMENT_BY_ID,
    context,
  )?;
  if id.is_empty() {
    return std::result::Result::Ok(boa_engine::JsValue::null());
  }
  for candidate in crate::dom::descendants::descendants(&document, context)? {
    let found = crate::dom::read_attribute::read_attribute(
      &candidate,
      "id",
      typewright::domain::ts_module::host_member::GET_ELEMENT_BY_ID,
      context,
    )?;
    if found.as_deref() == std::option::Option::Some(id.as_str()) {
      return std::result::Result::Ok(boa_engine::JsValue::from(candidate));
    }
  }
  std::result::Result::Ok(boa_engine::JsValue::null())
}
