//! `node_argument`: argument `index` as a node of this host, or the browser's `TypeError`.
//!
//! The message is the one a browser gives for a value that is not a `Node` ("parameter N is not of type
//! 'Node'"), with the method named; `undefined` and a missing argument are refused the same way.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Argument `index` of `arguments` as a node; `method` names the caller in the error.
pub fn node_argument(
  arguments: &[boa_engine::JsValue],
  index: usize,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  arguments
    .get(index)
    .and_then(|value| value.as_object())
    .filter(|object| crate::dom::node_kind::node_kind(object, context).is_some())
    .ok_or_else(|| {
      crate::host::type_error::type_error(&std::format!(
        "{method}: parameter {} is not of type 'Node'",
        index + 1
      ))
    })
}
