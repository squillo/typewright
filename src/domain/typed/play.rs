//! `Play`: the `play` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.

/// The `play` event.
#[derive(Debug, Clone, Copy)]
pub struct Play;

impl crate::domain::typed::seal::Seal for Play {}

impl crate::domain::typed::event_key::EventKey for Play {
  type Event = crate::domain::typed::event::Event;

  const NAME: &'static str = "play";
}

#[cfg(test)]
mod tests {
  #[test]
  fn play_is_named_play() {
    // Test: the event name is `play`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::Play as crate::domain::typed::event_key::EventKey>::NAME,
      "play"
    );
  }
}
