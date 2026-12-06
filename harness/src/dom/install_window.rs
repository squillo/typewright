//! `install_window`: the global object becomes the window.
//!
//! In a browser the global object IS the window: `window`, `self` and `globalThis` name one object, and it is
//! an `EventTarget` (its prototype chain is `Window.prototype`, then `EventTarget.prototype`). So nothing is
//! copied here: the global object's prototype is set to `Window.prototype` and it gets the hidden listener
//! list every event target has, and `window` and `self` are two more names for it. Every host global
//! (`location`, `localStorage`, `setTimeout`, `document`, ...) is already a property of the global object, so
//! `window.location` is the same object as `location` by construction, which is the property a seam relies on.
//!
//! `window` is non-writable and non-configurable (the browser's `[LegacyUnforgeable]`: a script that
//! overwrote it would lose the host); `self` is writable and configurable (`[Replaceable]`: a page may assign
//! it). Neither is enumerable.
//!
//! Revision History
//! - 2026-10-24T15:40:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Makes the global object the window: an event target named `window` and `self`.
pub fn install_window(
  registry: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let prototype = registry
    .get(boa_engine::JsString::from("Window"), context)?
    .as_object()
    .ok_or_else(|| {
      boa_engine::JsError::from(
        boa_engine::JsNativeError::error().with_message("no Window prototype"),
      )
    })?;
  let global = context.global_object();
  if !global.set_prototype(std::option::Option::Some(prototype)) {
    return std::result::Result::Err(boa_engine::JsError::from(
      boa_engine::JsNativeError::error()
        .with_message("the global object's prototype could not be set to Window.prototype"),
    ));
  }
  let listeners = boa_engine::object::builtins::JsArray::new(context)?;
  crate::bind::hidden::set(
    &global,
    "__listeners",
    boa_engine::JsValue::from(listeners),
    context,
  )?;
  context.register_global_property(
    boa_engine::JsString::from("window"),
    global.clone(),
    boa_engine::property::Attribute::empty(),
  )?;
  context.register_global_property(
    boa_engine::JsString::from("self"),
    global,
    boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
  )?;
  std::result::Result::Ok(())
}
