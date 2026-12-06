//! `element.classList`: the element's one token list.
//!
//! `classList` is \[SameObject\]: the first read makes the list and keeps it in a hidden `__classList` slot, and
//! every later read returns that object, so a seam may cache it. A receiver that is not an element is a
//! `TypeError`.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-15T08:10:00Z @AI(typewright-v1 TW-12): the brackets around SameObject are escaped; rustdoc read them as a link to an item that does not exist. Found by building the harness's docs with warnings denied, which `verify.sh` did only for the core.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native getter of `Element.prototype.classList`.
pub fn get_class_list(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "classList")?;
  crate::dom::attributes_of::attributes_of(&element, "classList", context)?;
  if let std::option::Option::Some(list) =
    crate::bind::hidden::get_object(&element, "__classList", context)
  {
    return std::result::Result::Ok(boa_engine::JsValue::from(list));
  }
  let list = crate::dom::make_class_list::make_class_list(&element, context)?;
  crate::bind::hidden::set(
    &element,
    "__classList",
    boa_engine::JsValue::from(list.clone()),
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::from(list))
}
