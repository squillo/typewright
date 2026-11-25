//! `ListenTarget`: a type whose `addEventListener` lib.dom.d.ts keys by an event map, and which map that is.
//!
//! dom-gen implements it for each marker, generated or hand, whose nearest `addEventListener` is keyed
//! (`addEventListener<K extends keyof HTMLElementEventMap>`), in the marker's own file or, for a hand marker, its
//! members file: 231 targets today. It is not inherited through `Extends`: a subtype that redeclares its listener
//! (`HTMLVideoElement`, keyed by `HTMLVideoElementEventMap`) has its own map, and every keyed target declares one.
//! `Block::listen` takes any `ListenTarget`. Sealed through `NonNull`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

/// A target whose `addEventListener` is keyed by `Map`.
pub trait ListenTarget: crate::rust::non_null::NonNull {
  /// The event map its `addEventListener` is keyed by.
  type Map: crate::rust::event_map::EventMap;
}
