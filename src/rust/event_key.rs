//! `EventKey`: an event name paired with the type of the event it delivers.
//!
//! A listener is registered by key (`Block::add_event_listener`), so the handler's parameter type is
//! DERIVED from the event name and never typed by hand: `Click` delivers a `MouseEvent`, and a handler
//! that expected anything else has no way to be written. Sealed, so the pairs are exactly the ones
//! this crate defines.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An event name and the type of the event it delivers.
pub trait EventKey: crate::rust::seal::Seal {
  /// The type of the event the listener receives.
  type Event: crate::rust::non_null::NonNull;

  /// The event name as `addEventListener` takes it.
  const NAME: &'static str;
}
