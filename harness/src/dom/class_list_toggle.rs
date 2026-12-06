//! `classList.toggle(token, force?)`: flips the token, or sets it to `force`, and returns whether it is now present.
//!
//! The update steps run ONLY when the set changes: a `force` that already holds returns early and leaves the
//! attribute exactly as it was (unlike `add` and `remove`, which always run them). An `undefined` `force`
//! counts as one that was not passed, as WebIDL has it for an optional argument.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `DOMTokenList.prototype.toggle`.
pub fn class_list_toggle(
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
    "toggle",
    context,
  )?;
  let force = match arguments.get(1) {
    std::option::Option::Some(value) if !value.is_undefined() => {
      std::option::Option::Some(value.to_boolean())
    }
    _ => std::option::Option::None,
  };
  crate::dom::check_token::check_token("toggle", &token)?;
  let mut tokens =
    crate::dom::read_class_tokens::read_class_tokens(&element, "classList.toggle", context)?;
  if let std::option::Option::Some(at) = tokens.iter().position(|known| *known == token) {
    if force == std::option::Option::Some(true) {
      return std::result::Result::Ok(boa_engine::JsValue::from(true));
    }
    tokens.remove(at);
    crate::dom::write_class_tokens::write_class_tokens(
      &element,
      &tokens,
      "classList.toggle",
      context,
    )?;
    return std::result::Result::Ok(boa_engine::JsValue::from(false));
  }
  if force == std::option::Option::Some(false) {
    return std::result::Result::Ok(boa_engine::JsValue::from(false));
  }
  tokens.push(token);
  crate::dom::write_class_tokens::write_class_tokens(
    &element,
    &tokens,
    "classList.toggle",
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::from(true))
}
