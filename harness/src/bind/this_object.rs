//! `this_object`: the receiver of a native method as an object, or a `TypeError`.
//!
//! Revision History
//! - 2026-10-23T15:36:36Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): moved here from `dom/` unchanged, into `crate::bind`: the DOM and the host state both bind with it, so the host binds into a world with no DOM without naming the DOM's module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `this` as an object; `method` names the caller in the error.
pub fn this_object(
  this: &boa_engine::JsValue,
  method: &str,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  this.as_object().ok_or_else(|| {
    boa_engine::JsError::from(
      boa_engine::JsNativeError::typ()
        .with_message(std::format!("{method}: the receiver is not an object")),
    )
  })
}
