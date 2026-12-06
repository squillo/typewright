//! `checked_tokens`: every argument of a variadic `classList` method as a token, ALL validated first.
//!
//! The DOM checks every token before it changes anything, so a call that is refused leaves the element
//! exactly as it was; checking each token as it is applied would leave it half updated.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The tokens `arguments` name, or the first refusal.
pub fn checked_tokens(
  method: &str,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<std::string::String>> {
  let mut tokens = std::vec::Vec::with_capacity(arguments.len());
  for index in 0..arguments.len() {
    tokens.push(crate::bind::arg_string::arg_string(
      arguments, index, context,
    )?);
  }
  for token in &tokens {
    crate::dom::check_token::check_token(method, token)?;
  }
  std::result::Result::Ok(tokens)
}
