//! `TransitionCancel`: the `transitioncancel` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-11-08T20:45:32Z @AI(PRD-875-EXT W6 landing lane BC): NEW.

/// The `transitioncancel` event.
#[derive(Debug, Clone, Copy)]
pub struct TransitionCancel;

impl crate::domain::typed::seal::Seal for TransitionCancel {}

impl crate::domain::typed::event_key::EventKey for TransitionCancel {
  type Event = crate::domain::typed::event::Event;

  const NAME: &'static str = "transitioncancel";
}

#[cfg(test)]
mod tests {
  #[test]
  fn transition_cancel_is_named_transitioncancel() {
    // Test: the event name is `transitioncancel`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::TransitionCancel as crate::domain::typed::event_key::EventKey>::NAME,
      "transitioncancel"
    );
  }
}
