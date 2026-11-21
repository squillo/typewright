//! `InterfaceClass`: what kind of interface a declaration is, as `classify_interface` decides it.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// The kind of an interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InterfaceClass {
  /// A WebIDL dictionary: an options or init bag (`AddEventListenerOptions`).
  Dictionary,
  /// A callback: every member is a call signature (`EventListener`).
  Callback,
  /// An event map: event name to event type (`DocumentEventMap`).
  EventMap,
  /// A tag map: tag name to element type (`HTMLElementTagNameMap`).
  TagMap,
  /// Any other interface: a class's instance type, or a mixin.
  Other,
}
