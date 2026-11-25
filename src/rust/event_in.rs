//! `EventIn<M>`: the event name `Self` is a key of the event map `M`, and delivers `Event` on the targets `M` keys.
//!
//! The plan's §2 row for `<K extends keyof XMap>`: one impl per flattened (map, name) pair, generated in the map's
//! file, each gated on the area of its event beyond the map's own. A name a map does not declare has no impl, so
//! `Block::listen` refuses it at compile time (`VisibilityChange` is no event of an `HTMLDivElement`), and the
//! handler's parameter is `Event`, so a handler of another event has no way to be written. The impls are concrete,
//! never blanket over the maps' `extends`, so they cannot overlap. Sealed through `EventName`. Compiled with
//! `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

/// The event name `Self` is a key of `M` and delivers `Event`.
pub trait EventIn<M: crate::rust::event_map::EventMap>: crate::rust::event_name::EventName {
  /// The type of the event a listener keyed by `M` receives.
  type Event: crate::rust::non_null::NonNull;
}
