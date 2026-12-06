//! `EventName`: an event's name, as `addEventListener` takes it, apart from which event it delivers.
//!
//! One generated unit struct per event name lib.dom.d.ts declares (`crate::rust::dom::events::KeyDown` is
//! `"keydown"`), named by the checked ledger `dom-gen/keys.toml`; the five hand keys (`Click`, `Ended`, `Play`,
//! `TransitionEnd`, `TransitionCancel`) are reused, with their `EventKey::NAME`. Which event a name delivers depends
//! on the target (a `click` is a `PointerEvent` on an element and an `Event` on a `Notification`), so that is
//! `EventIn`'s, per map. Sealed through `KeySeal`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An event name.
pub trait EventName: crate::rust::key_seal::KeySeal {
  /// The event name as `addEventListener` takes it.
  const NAME: &'static str;
}
