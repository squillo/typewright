//! `parse_selector`: the selector argument of a native call, or the `SyntaxError` a browser would throw.
//!
//! A selector outside the implemented grammar is REFUSED as a `SyntaxError` naming the construct, never
//! matched loosely (see `selector`).
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.

/// Argument 0 parsed as a selector.
pub fn parse_selector(
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<crate::selector::Selector> {
  let text = crate::dom::arg_string::arg_string(arguments, 0, context)?;
  crate::selector::parse(&text).map_err(|error| {
    boa_engine::JsError::from(boa_engine::JsNativeError::syntax().with_message(error.to_string()))
  })
}
