//! `protos`: the prototypes the host builds elements and events from, and the document.
//!
//! Kept on a hidden global (`__typewright_dom`) so a native method, which is a plain function with no
//! captured state, can reach them. A script that overwrote the public constructors (`Element`, ...)
//! cannot redirect what `createElement` returns.
//!
//! Revision History
//! - 2026-10-23T15:36:36Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The hidden global that holds the prototypes.
pub const REGISTRY: &str = "__typewright_dom";

/// The registry entry `name`: a prototype (`HTMLElement`, `HTMLVideoElement`, `Event`, `MouseEvent`, ...) or `document`.
pub fn entry(
  name: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let registry = context
    .global_object()
    .get(boa_engine::JsString::from(REGISTRY), context)?
    .as_object();
  let found = match registry {
    std::option::Option::Some(registry) => registry
      .get(boa_engine::JsString::from(name), context)?
      .as_object(),
    std::option::Option::None => std::option::Option::None,
  };
  found.ok_or_else(|| {
    boa_engine::JsError::from(
      boa_engine::JsNativeError::error().with_message(std::format!(
        "the DOM host has no entry `{name}` (is the DOM installed?)"
      )),
    )
  })
}
