//! `InterfaceClass`: what kind of interface a declaration is, as `classify_interface` decides it.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
