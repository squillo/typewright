//! `INTERFACES`: the DOM interfaces the host provides, each with the interface it extends.
//!
//! This table IS the `instanceof` hierarchy: `x instanceof HTMLElement` is true for a video because
//! `HTMLVideoElement` lists `HTMLElement` as its parent, and so on up. A parent is always listed before
//! its children.
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(PRD-875-EXT P1): NEW.

/// `(interface, the interface it extends)`, parents first.
pub const INTERFACES: [(&str, std::option::Option<&str>); 8] = [
  ("EventTarget", std::option::Option::None),
  ("Node", std::option::Option::Some("EventTarget")),
  ("Element", std::option::Option::Some("Node")),
  ("HTMLElement", std::option::Option::Some("Element")),
  ("HTMLVideoElement", std::option::Option::Some("HTMLElement")),
  ("Document", std::option::Option::Some("Node")),
  ("Event", std::option::Option::None),
  ("MouseEvent", std::option::Option::Some("Event")),
];
