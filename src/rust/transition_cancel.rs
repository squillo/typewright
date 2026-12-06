//! `TransitionCancel`: the `transitioncancel` event, delivering an `Event`.
//!
//! Revision History
//! - 2026-11-08T20:45:32Z @AI(typewright-v1 W6 landing lane BC): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `transitioncancel` event.
#[derive(Debug, Clone, Copy)]
pub struct TransitionCancel;

impl crate::rust::seal::Seal for TransitionCancel {}

impl crate::rust::event_key::EventKey for TransitionCancel {
  type Event = crate::rust::event::Event;

  const NAME: &'static str = "transitioncancel";
}

#[cfg(test)]
mod tests {
  #[test]
  fn transition_cancel_is_named_transitioncancel() {
    // Test: the event name is `transitioncancel`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::TransitionCancel as crate::rust::event_key::EventKey>::NAME,
      "transitioncancel"
    );
  }
}
