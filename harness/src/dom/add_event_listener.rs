//! `target.addEventListener(type, listener, capture)`: registers a function listener.
//!
//! Implemented exactly where the seams need it: a FUNCTION listener and a boolean `capture` (or none).
//! An options object (`{ once, passive, signal }`) and an object listener (`handleEvent`) are REFUSED with
//! a `TypeError`, never ignored: a silently ignored `once` would run a listener a second time and pass.
//! Registering the same (type, function, capture) twice is a no-op, as in a browser. A `null`/`undefined`
//! listener is a no-op, as in a browser.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-06T02:51:51Z @AI(typewright-v1 D0): data contracts. The host member names this file installs or reports are the library's `host_member` consts, not string literals.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `addEventListener`.
pub fn add_event_listener(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let target = crate::bind::this_object::this_object(
    this,
    typewright::domain::ts_module::host_member::ADD_EVENT_LISTENER,
  )?;
  let event_type = crate::bind::arg_string::arg_string(arguments, 0, context)?;
  let listener = arguments
    .get(1)
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined);
  if listener.is_null() || listener.is_undefined() {
    return std::result::Result::Ok(boa_engine::JsValue::undefined());
  }
  let function = listener
    .as_object()
    .filter(|object| object.is_callable())
    .ok_or_else(|| {
      boa_engine::JsError::from(boa_engine::JsNativeError::typ().with_message(
        "addEventListener: only function listeners are implemented (no handleEvent objects)",
      ))
    })?;
  let capture = match arguments.get(2) {
    std::option::Option::None => false,
    std::option::Option::Some(option) if option.is_object() => {
      return std::result::Result::Err(boa_engine::JsError::from(
        boa_engine::JsNativeError::typ().with_message(
          "addEventListener: an options object is not implemented (pass a boolean capture flag)",
        ),
      ));
    }
    std::option::Option::Some(flag) => flag.to_boolean(),
  };
  let already = crate::dom::listeners_of::listeners_of(&target, context)?
    .iter()
    .any(|known| {
      known.event_type == event_type && known.function == function && known.capture == capture
    });
  if already {
    return std::result::Result::Ok(boa_engine::JsValue::undefined());
  }
  let stored =
    crate::bind::hidden::get_object(&target, "__listeners", context).ok_or_else(|| {
      boa_engine::JsError::from(
        boa_engine::JsNativeError::typ()
          .with_message("addEventListener: the receiver is not an event target"),
      )
    })?;
  let triple = boa_engine::object::builtins::JsArray::from_iter(
    [
      boa_engine::JsValue::from(boa_engine::JsString::from(event_type.as_str())),
      boa_engine::JsValue::from(function),
      boa_engine::JsValue::from(capture),
    ],
    context,
  );
  boa_engine::object::builtins::JsArray::from_object(stored)?
    .push(boa_engine::JsValue::from(triple), context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
