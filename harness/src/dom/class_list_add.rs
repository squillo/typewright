//! `classList.add(...tokens)`: appends the tokens that are not already present, in argument order.
//!
//! Every token is validated first (see `checked_tokens`). The update steps run even if nothing was added,
//! so a messy attribute is rewritten in its normal form.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `DOMTokenList.prototype.add`.
pub fn class_list_add(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::dom::class_list_element::class_list_element(this, context)?;
  let added = crate::dom::checked_tokens::checked_tokens("add", arguments, context)?;
  let mut tokens =
    crate::dom::read_class_tokens::read_class_tokens(&element, "classList.add", context)?;
  for token in added {
    if !tokens.contains(&token) {
      tokens.push(token);
    }
  }
  crate::dom::write_class_tokens::write_class_tokens(&element, &tokens, "classList.add", context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
