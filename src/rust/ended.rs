//! `Ended`: the `ended` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).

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
