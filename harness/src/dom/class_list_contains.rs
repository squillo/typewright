//! `classList.contains(token)`: whether the token is in the list.
//!
//! The one method that does not validate its argument: an empty or whitespace token is simply not there. A
//! missing argument is a `TypeError`, as WebIDL has it.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `DOMTokenList.prototype.contains`.
pub fn class_list_contains(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::dom::class_list_element::class_list_element(this, context)?;
  let token = crate::host::required_string::required_string(
    arguments,
    0,
    1,
    "DOMTokenList",
    "contains",
    context,
  )?;
  let tokens =
    crate::dom::read_class_tokens::read_class_tokens(&element, "classList.contains", context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(tokens.contains(&token)))
}
