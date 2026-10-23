//! `Ended`: the `ended` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.

/// The `ended` event.
#[derive(Debug, Clone, Copy)]
pub struct Ended;

impl crate::domain::typed::seal::Seal for Ended {}

impl crate::domain::typed::event_key::EventKey for Ended {
  type Event = crate::domain::typed::event::Event;

  const NAME: &'static str = "ended";
}

#[cfg(test)]
mod tests {
  #[test]
  fn ended_is_named_ended() {
    // Test: the event name is `ended`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::Ended as crate::domain::typed::event_key::EventKey>::NAME,
      "ended"
    );
  }
}
