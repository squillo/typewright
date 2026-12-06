//! `Ended`: the `ended` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `ended` event.
#[derive(Debug, Clone, Copy)]
pub struct Ended;

impl crate::rust::seal::Seal for Ended {}

impl crate::rust::event_key::EventKey for Ended {
  type Event = crate::rust::event::Event;

  const NAME: &'static str = "ended";
}

#[cfg(test)]
mod tests {
  #[test]
  fn ended_is_named_ended() {
    // Test: the event name is `ended`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::Ended as crate::rust::event_key::EventKey>::NAME,
      "ended"
    );
  }
}
