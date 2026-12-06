//! `install_methods`: which native method lives on which prototype.
//!
//! The placement is the browser's: `addEventListener` on `EventTarget`; `appendChild` and `contains` on
//! `Node`; attributes, `closest`, `querySelector` and `requestFullscreen` on `Element`; `focus` on
//! `HTMLElement`; `play`, `pause` and `requestPictureInPicture` on `HTMLVideoElement`; `createElement`
//! and the two exits on `Document`. `removeAttribute` and `hasAttribute` sit with the other attribute methods
//! on `Element`, `getElementById` and `getElementsByName` on `Document` ONLY, and `add`, `remove`, `contains` and
//! `toggle` on `DOMTokenList`.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Install keyboard default cancellation.
//! - 2026-10-23T15:38:18Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T17:10:00Z @AI(typewright-v1 P1): the attribute methods, `getElementById` and the four
//!   `DOMTokenList` methods (7 rows).
//! - 2026-10-24T21:10:00Z @AI(typewright-v1 P1): `insertAdjacentHTML` on `Element` (1 row): the second bound
//!   HTML sink.
//! - 2026-10-24T20:30:00Z @AI(typewright-v1 P1): `matches` on `Element` (1 row).
//! - 2026-10-24T21:30:00Z @AI(typewright-v1 P1): `querySelectorAll` on `Element` and `Document`, and `NodeList.item` (3 rows).
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): `insertBefore`, `removeChild`, `cloneNode` on `Node`; `createTextNode`, `createDocumentFragment` on `Document` (5 rows).
//! - 2026-11-06T02:51:51Z @AI(typewright-v1 D0): data contracts. The host member names this file installs or reports are the library's `host_member` consts, not string literals.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-01T18:44:11Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): `getElementsByName` on `Document`, appended LAST (1 row): a live `NodeList`.
//! - 2026-12-03T20:31:42Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Install the three range operations.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One row: the prototype, the method name, its length, its native body.
type Row = (
  &'static str,
  &'static str,
  usize,
  boa_engine::native_function::NativeFunctionPointer,
);

/// Every method the host provides.
const METHODS: [Row; 38] = [
  (
    "EventTarget",
    typewright::domain::ts_module::host_member::ADD_EVENT_LISTENER,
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
    "Node",
    "insertBefore",
    2,
    crate::dom::insert_before::insert_before,
  ),
  (
    "Node",
    "removeChild",
    1,
    crate::dom::remove_child::remove_child,
  ),
  ("Node", "cloneNode", 0, crate::dom::clone_node::clone_node),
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
  (
    "Element",
    "removeAttribute",
    1,
    crate::dom::remove_attribute::remove_attribute,
  ),
  (
    "Element",
    "hasAttribute",
    1,
    crate::dom::has_attribute::has_attribute,
  ),
  (
    "Element",
    "insertAdjacentHTML",
    2,
    crate::dom::insert_adjacent_html::insert_adjacent_html,
  ),
  ("Element", "closest", 1, crate::dom::closest::closest),
  (
    "Element",
    "querySelectorAll",
    1,
    crate::dom::query_selector_all::query_selector_all,
  ),
  (
    "Document",
    "querySelectorAll",
    1,
    crate::dom::query_selector_all::query_selector_all,
  ),
  (
    "NodeList",
    "item",
    1,
    crate::dom::node_list_item::node_list_item,
  ),
  (
    "Element",
    "matches",
    1,
    crate::dom::element_matches::element_matches,
  ),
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
    "createTextNode",
    1,
    crate::dom::create_text_node::create_text_node,
  ),
  (
    "Document",
    "createDocumentFragment",
    0,
    crate::dom::create_document_fragment::create_document_fragment,
  ),
  (
    "Document",
    "querySelector",
    1,
    crate::dom::query_selector::query_selector,
  ),
  (
    "Document",
    typewright::domain::ts_module::host_member::GET_ELEMENT_BY_ID,
    1,
    crate::dom::get_element_by_id::get_element_by_id,
  ),
  (
    "DOMTokenList",
    "add",
    0,
    crate::dom::class_list_add::class_list_add,
  ),
  (
    "DOMTokenList",
    "remove",
    0,
    crate::dom::class_list_remove::class_list_remove,
  ),
  (
    "DOMTokenList",
    "contains",
    1,
    crate::dom::class_list_contains::class_list_contains,
  ),
  (
    "DOMTokenList",
    "toggle",
    1,
    crate::dom::class_list_toggle::class_list_toggle,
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
  (
    "Document",
    "getElementsByName",
    1,
    crate::dom::get_elements_by_name::get_elements_by_name,
  ),
  (
    "Document",
    "createRange",
    0,
    crate::dom::create_range::create_range,
  ),
  (
    "Range",
    "selectNodeContents",
    1,
    crate::dom::select_node_contents::select_node_contents,
  ),
  (
    "Range",
    "insertNode",
    1,
    crate::dom::range_insert_node::range_insert_node,
  ),
  (
    "KeyboardEvent",
    "preventDefault",
    0,
    crate::dom::prevent_default::prevent_default,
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
    crate::bind::define_method::define_method(&prototype, name, function, length, context)?;
  }
  std::result::Result::Ok(())
}
