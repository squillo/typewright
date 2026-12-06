//! `ListenTarget`: a type whose `addEventListener` lib.dom.d.ts keys by an event map, and which map that is.
//!
//! dom-gen implements it for each marker, generated or hand, whose nearest `addEventListener` is keyed
//! (`addEventListener<K extends keyof HTMLElementEventMap>`), in the marker's own file or, for a hand marker, its
//! members file: 231 targets today. It is not inherited through `Extends`: a subtype that redeclares its listener
//! (`HTMLVideoElement`, keyed by `HTMLVideoElementEventMap`) has its own map, and every keyed target declares one.
//! `Block::listen` takes any `ListenTarget`. Sealed through `NonNull`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A target whose `addEventListener` is keyed by `Map`.
pub trait ListenTarget: crate::rust::non_null::NonNull {
  /// The event map its `addEventListener` is keyed by.
  type Map: crate::rust::event_map::EventMap;
}
