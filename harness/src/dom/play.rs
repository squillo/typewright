//! `video.play()`: marks the video not paused and returns a resolved promise.
//!
//! LIMITATION, stated: a browser may reject (an autoplay policy) and fires a `play` event
//! asynchronously. This host always resolves and fires NO event of its own: an event reaches a listener
//! only through an explicit `Kickoff::Dispatch`, so a vector says exactly which events happen.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `JsPromise::resolve` returns a `JsResult`.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `play`.
pub fn play(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let video = crate::bind::this_object::this_object(this, "play")?;
  video.set(
    boa_engine::JsString::from("paused"),
    boa_engine::JsValue::from(false),
    true,
    context,
  )?;
  let resolved =
    boa_engine::object::builtins::JsPromise::resolve(boa_engine::JsValue::undefined(), context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(resolved))
}
