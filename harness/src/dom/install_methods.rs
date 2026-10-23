//! `install_methods`: which native method lives on which prototype.
//!
//! The placement is the browser's: `addEventListener` on `EventTarget`; `appendChild` and `contains` on
//! `Node`; attributes, `closest`, `querySelector` and `requestFullscreen` on `Element`; `focus` on
//! `HTMLElement`; `play`, `pause` and `requestPictureInPicture` on `HTMLVideoElement`; `createElement`
//! and the two exits on `Document`.
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(PRD-875-EXT P1): NEW.

/// One row: the prototype, the method name, its length, its native body.
type Row = (
  &'static str,
  &'static str,
  usize,
  boa_engine::native_function::NativeFunctionPointer,
);

/// Every method the host provides.
const METHODS: [Row; 16] = [
  (
    "EventTarget",
    "addEventListener",
    2,
    crate::dom::add_event_listener::add_event_listener,
  ),
  (
    "Node",
    "appendChild",
    1,
    crate::dom::append_child::append_child,
  ),
  ("Node", "contains", 1, crate::dom::contains::contains),
  (
    "Element",
    "setAttribute",
    2,
    crate::dom::set_attribute::set_attribute,
  ),
  (
    "Element",
    "getAttribute",
    1,
    crate::dom::get_attribute::get_attribute,
  ),
  ("Element", "closest", 1, crate::dom::closest::closest),
  (
    "Element",
    "querySelector",
    1,
    crate::dom::query_selector::query_selector,
  ),
  (
    "Element",
    "requestFullscreen",
    0,
    crate::dom::request_fullscreen::request_fullscreen,
  ),
  ("HTMLElement", "focus", 0, crate::dom::focus::focus),
  ("HTMLVideoElement", "play", 0, crate::dom::play::play),
  ("HTMLVideoElement", "pause", 0, crate::dom::pause::pause),
  (
    "HTMLVideoElement",
    "requestPictureInPicture",
    0,
    crate::dom::request_picture_in_picture::request_picture_in_picture,
  ),
  (
    "Document",
    "createElement",
    1,
    crate::dom::create_element::create_element,
  ),
  (
    "Document",
    "querySelector",
    1,
    crate::dom::query_selector::query_selector,
  ),
  (
    "Document",
    "exitFullscreen",
    0,
    crate::dom::exit_fullscreen::exit_fullscreen,
  ),
  (
    "Document",
    "exitPictureInPicture",
    0,
    crate::dom::exit_picture_in_picture::exit_picture_in_picture,
  ),
];

/// Installs every method on its prototype from `registry`.
pub fn install_methods(
  registry: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  for (interface, name, length, function) in METHODS {
    let prototype = registry
      .get(boa_engine::JsString::from(interface), context)?
      .as_object()
      .ok_or_else(|| {
        boa_engine::JsError::from(
          boa_engine::JsNativeError::error()
            .with_message(std::format!("no prototype for {interface}")),
        )
      })?;
    crate::dom::define_method::define_method(&prototype, name, function, length, context)?;
  }
  std::result::Result::Ok(())
}
