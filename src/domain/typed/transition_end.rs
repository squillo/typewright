//! `TransitionEnd`: the `transitionend` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-11-08T20:45:32Z @AI(PRD-875-EXT W6 landing lane BC): NEW.

/// The `transitionend` event.
#[derive(Debug, Clone, Copy)]
pub struct TransitionEnd;

impl crate::domain::typed::seal::Seal for TransitionEnd {}

impl crate::domain::typed::event_key::EventKey for TransitionEnd {
  type Event = crate::domain::typed::event::Event;

  const NAME: &'static str = "transitionend";
}

#[cfg(test)]
mod tests {
  #[test]
  fn transition_end_is_named_transitionend() {
    // Test: the event name is `transitionend`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::TransitionEnd as crate::domain::typed::event_key::EventKey>::NAME,
      "transitionend"
    );
  }
}
