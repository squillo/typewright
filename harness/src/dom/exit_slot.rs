//! `exit_slot`: the shared body of `document.exitFullscreen()` and `document.exitPictureInPicture()`.
//!
//! Like a browser, it REJECTS (with a `TypeError`) when nothing is in that state, which is exactly why a
//! script calls `.catch(() => {})` on it; otherwise it clears the slot and resolves.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `JsPromise::resolve` and `reject` return a `JsResult`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Clears `property` of the document and returns the promise a browser returns.
pub fn exit_slot(
  property: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let document = crate::dom::protos::entry("document", context)?;
  let held = document.get(boa_engine::JsString::from(property), context)?;
  if held.is_null() || held.is_undefined() {
    let error =
      boa_engine::JsNativeError::typ().with_message(std::format!("{property} is not set"));
    let rejected = boa_engine::object::builtins::JsPromise::reject(error, context)?;
    return std::result::Result::Ok(boa_engine::JsValue::from(rejected));
  }
  document.set(
    boa_engine::JsString::from(property),
    boa_engine::JsValue::null(),
    true,
    context,
  )?;
  let resolved =
    boa_engine::object::builtins::JsPromise::resolve(boa_engine::JsValue::undefined(), context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(resolved))
}

/// Makes `element` the value of `property` of the document and resolves.
pub fn enter_slot(
  property: &str,
  element: boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let document = crate::dom::protos::entry("document", context)?;
  document.set(
    boa_engine::JsString::from(property),
    boa_engine::JsValue::from(element),
    true,
    context,
  )?;
  let resolved =
    boa_engine::object::builtins::JsPromise::resolve(boa_engine::JsValue::undefined(), context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(resolved))
}
