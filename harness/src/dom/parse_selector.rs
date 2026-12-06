//! `parse_selector`: the selector argument of a native call, or the `SyntaxError` a browser would throw.
//!
//! A selector outside the implemented grammar is REFUSED as a `SyntaxError` naming the construct, never
//! matched loosely (see `selector`).
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T20:30:00Z @AI(typewright-v1 P1): the selector is a comma list (`parse_list`, `matches_list`); a single selector is a list of one.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Argument 0 parsed as a selector list (a single selector is a list of one).
pub fn parse_selector(
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<crate::selector::SelectorList> {
  let text = crate::bind::arg_string::arg_string(arguments, 0, context)?;
  crate::selector::parse_list(&text).map_err(|error| {
    boa_engine::JsError::from(boa_engine::JsNativeError::syntax().with_message(error.to_string()))
  })
}
