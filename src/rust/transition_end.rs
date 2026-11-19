//! `TransitionEnd`: the `transitionend` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-11-08T20:45:32Z @AI(PRD-875-EXT W6 landing lane BC): NEW.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).

/// The `transitionend` event.
#[derive(Debug, Clone, Copy)]
pub struct TransitionEnd;

impl crate::rust::seal::Seal for TransitionEnd {}

impl crate::rust::event_key::EventKey for TransitionEnd {
  type Event = crate::rust::event::Event;

  const NAME: &'static str = "transitionend";
}

#[cfg(test)]
mod tests {
  #[test]
  fn transition_end_is_named_transitionend() {
    // Test: the event name is `transitionend`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::TransitionEnd as crate::rust::event_key::EventKey>::NAME,
      "transitionend"
    );
  }
}
