//! `INTERFACES`: the DOM interfaces the host provides, each with the interface it extends.
//!
//! This table IS the `instanceof` hierarchy: `x instanceof HTMLElement` is true for a video because
//! `HTMLVideoElement` lists `HTMLElement` as its parent, and so on up. A parent is always listed before
//! its children.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): Model the keyboard event delivered to a checkbox.
//! - 2026-10-23T15:38:18Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T15:40:00Z @AI(PRD-875-EXT P1): `Window` (an `EventTarget`), the interface of the global object.
//! - 2026-10-24T17:10:00Z @AI(PRD-875-EXT P1): `DOMTokenList` (extends nothing: it is not a node or an event target).
//! - 2026-10-24T21:30:00Z @AI(PRD-875-EXT P1): `NodeList` (extends nothing), the result of `querySelectorAll`.
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): `Text` and `DocumentFragment` (both extend `Node`).
//! - 2026-12-01T20:39:22Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Type Range now"): `Range` (extends nothing), the result of `createRange`, appended LAST.
//! - 2026-12-03T20:58:46Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Exercise the typed programs against the existing tour pages.
//! - 2026-12-03T21:24:35Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-05T04:10:10Z @AI(PRD-875-EXT 15-r3-elements, on Scott's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): `HTMLDivElement`, appended last: the class of a `div`, which the popup's site rows narrow their holder to.

/// `(interface, the interface it extends)`, parents first.
pub const INTERFACES: [(&str, std::option::Option<&str>); 19] = [
  ("EventTarget", std::option::Option::None),
  ("Node", std::option::Option::Some("EventTarget")),
  ("Element", std::option::Option::Some("Node")),
  ("HTMLElement", std::option::Option::Some("Element")),
  ("HTMLVideoElement", std::option::Option::Some("HTMLElement")),
  ("Document", std::option::Option::Some("Node")),
  ("Text", std::option::Option::Some("Node")),
  ("DocumentFragment", std::option::Option::Some("Node")),
  ("Window", std::option::Option::Some("EventTarget")),
  ("DOMTokenList", std::option::Option::None),
  ("NodeList", std::option::Option::None),
  ("Event", std::option::Option::None),
  ("MouseEvent", std::option::Option::Some("Event")),
  ("Range", std::option::Option::None),
  ("HTMLParagraphElement", Some("HTMLElement")),
  ("HTMLSpanElement", Some("HTMLElement")),
  ("HTMLUListElement", Some("HTMLElement")),
  ("KeyboardEvent", Some("Event")),
  ("HTMLDivElement", Some("HTMLElement")),
];
