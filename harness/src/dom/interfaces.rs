//! `INTERFACES`: the DOM interfaces the host provides, each with the interface it extends.
//!
//! This table IS the `instanceof` hierarchy: `x instanceof HTMLElement` is true for a video because
//! `HTMLVideoElement` lists `HTMLElement` as its parent, and so on up. A parent is always listed before
//! its children.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Model the keyboard event delivered to a checkbox.
//! - 2026-10-23T15:38:18Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T15:40:00Z @AI(typewright-v1 P1): `Window` (an `EventTarget`), the interface of the global object.
//! - 2026-10-24T17:10:00Z @AI(typewright-v1 P1): `DOMTokenList` (extends nothing: it is not a node or an event target).
//! - 2026-10-24T21:30:00Z @AI(typewright-v1 P1): `NodeList` (extends nothing), the result of `querySelectorAll`.
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): `Text` and `DocumentFragment` (both extend `Node`).
//! - 2026-12-01T20:39:22Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): `Range` (extends nothing), the result of `createRange`, appended LAST.
//! - 2026-12-03T20:58:46Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Exercise the typed programs against the existing tour pages.
//! - 2026-12-03T21:24:35Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): `HTMLDivElement`, appended last: the class of a `div`, which the popup's site rows narrow their holder to.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
