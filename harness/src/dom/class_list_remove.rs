//! `classList.remove(...tokens)`: removes the tokens, keeping the order of the rest.
//!
//! Every token is validated first (see `checked_tokens`). A token that is not present is not an error. The
//! update steps run even if nothing was removed.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `DOMTokenList.prototype.remove`.
pub fn class_list_remove(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::dom::class_list_element::class_list_element(this, context)?;
  let removed = crate::dom::checked_tokens::checked_tokens("remove", arguments, context)?;
  let tokens: std::vec::Vec<std::string::String> =
    crate::dom::read_class_tokens::read_class_tokens(&element, "classList.remove", context)?
      .into_iter()
      .filter(|token| !removed.contains(token))
      .collect();
  crate::dom::write_class_tokens::write_class_tokens(
    &element,
    &tokens,
    "classList.remove",
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
